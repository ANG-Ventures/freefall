//! xdg-desktop-portal rules for Wayland, pure so they are tested on any OS.
//! The D-Bus calls are in `portal_dbus` (Linux only).
//!
//! - ScreenCast: full screen is a monitor source; Private mode a window
//!   source, so the compositor streams that one window and nothing else.
//!   The user picks the source in the compositor's dialog.
//! - RemoteDesktop (drive mode): keyboard and pointer, in the same session
//!   as the screencast so absolute pointer positions map to the stream.
//! - GlobalShortcuts: the stop shortcut (see `monitor`).

use std::sync::{Mutex, mpsc};
use std::time::Duration;

use freefall_client_core::privacy::{TargetBinding, WindowInfo};

pub const DESTINATION: &str = "org.freedesktop.portal.Desktop";
pub const OBJECT: &str = "/org/freedesktop/portal/desktop";

/// ScreenCast source types.
pub const SOURCE_MONITOR: u32 = 1;
pub const SOURCE_WINDOW: u32 = 2;
/// RemoteDesktop device types.
pub const DEVICE_KEYBOARD: u32 = 1;
pub const DEVICE_POINTER: u32 = 2;
/// ScreenCast cursor mode: drawn into the frames (so the model sees it).
pub const CURSOR_EMBEDDED: u32 = 2;
/// How long a started stream may take to deliver its first frame.
pub const FIRST_FRAME_TIMEOUT: Duration = Duration::from_secs(5);

/// ScreenCast persist mode: keep the user's choice until they revoke it, so a
/// later run restores the same window or screen without the picker.
pub const PERSIST_UNTIL_REVOKED: u32 = 2;

/// Where the restore token for one target is kept:
/// `$XDG_STATE_HOME/freefall/screencast/<key>.token` (else
/// `~/.local/state/...`). One token per Private-mode app name, and one for
/// full screen, so a share picked for one app is never reused for another.
/// Delete the file (or the folder) to be asked again.
pub fn restore_token_path(
    state_home: Option<String>,
    home: Option<String>,
    private: Option<&str>,
) -> Option<std::path::PathBuf> {
    let abs = |s: String| {
        std::path::Path::new(&s)
            .is_absolute()
            .then(|| std::path::PathBuf::from(s))
    };
    let base = match state_home.and_then(abs) {
        Some(d) => d,
        None => home.and_then(abs)?.join(".local/state"),
    };
    let key = match private {
        Some(name) => {
            let safe: String = name
                .trim()
                .chars()
                .map(|c| {
                    if c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.' {
                        c
                    } else {
                        '_'
                    }
                })
                .collect();
            let safe = safe.trim_start_matches('.').to_lowercase();
            if safe.is_empty() {
                return None;
            }
            format!("app-{safe}")
        }
        None => "screen".into(),
    };
    Some(base.join("freefall").join("screencast").join(format!("{key}.token")))
}

/// A token read back from disk: one printable line, or nothing.
pub fn parse_restore_token(raw: &str) -> Option<String> {
    let t = raw.trim();
    (!t.is_empty() && t.len() <= 512 && t.chars().all(|c| c.is_ascii_graphic())).then(|| t.to_string())
}

/// `FREEFALL_SCREENCAST_RESTORE=0` turns restoring off (the picker every run).
pub fn restore_enabled(env: Option<String>) -> bool {
    !matches!(env.as_deref().map(str::trim), Some("0" | "false" | "no" | "off"))
}

pub fn source_type(private: bool) -> u32 {
    if private { SOURCE_WINDOW } else { SOURCE_MONITOR }
}

/// The Request object a portal call will answer on: the sender's unique
/// name without ':' and with '.' as '_', then the handle token.
pub fn request_path(unique_name: &str, token: &str) -> String {
    let sender = unique_name.trim_start_matches(':').replace('.', "_");
    format!("{OBJECT}/request/{sender}/{token}")
}

/// Request.Response codes.
pub fn response(code: u32) -> Result<(), String> {
    match code {
        0 => Ok(()),
        1 => Err("the user cancelled the portal dialog".into()),
        _ => Err("the portal request failed".into()),
    }
}

/// One PipeWire stream the portal started.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Stream {
    pub node: u32,
    /// Position in the compositor's logical space (monitor sources).
    pub position: Option<[i32; 2]>,
    pub size: Option<[i32; 2]>,
    pub source_type: Option<u32>,
}

impl Stream {
    /// `[x, y, w, h]` in logical points, from the stream properties (or the
    /// frame size when the compositor omits the size or reports an empty one).
    pub fn bounds(&self, frame: Option<[u32; 2]>) -> Option<[f64; 4]> {
        let [x, y] = self.position.unwrap_or([0, 0]);
        let [w, h] = match self.size {
            Some([w, h]) if w > 0 && h > 0 => [f64::from(w), f64::from(h)],
            _ => frame?.map(f64::from),
        };
        (w > 0.0 && h > 0.0).then_some([x as f64, y as f64, w, h])
    }
}

/// The window list a Wayland session can offer: in Private mode the one
/// window the user picked for the target, filling the stream. Wayland does
/// not say which process owns that window; the binding is the user's pick.
pub fn private_window(stream: &Stream, target: TargetBinding, frame: Option<[u32; 2]>) -> Vec<WindowInfo> {
    match (stream.source_type, stream.bounds(frame)) {
        (Some(SOURCE_WINDOW), Some(b)) => vec![WindowInfo {
            owner: target,
            rect: [0.0, 0.0, b[2], b[3]],
            on_screen: true,
        }],
        _ => Vec::new(),
    }
}

/// Stores the newest frame; the first one also says the stream is ready.
/// The portal starts the stream before the compositor has drawn into it,
/// and until then there is nothing to send and (KDE window streams) no
/// size, so readiness waits for a frame (public #801, #398).
pub fn publish_frame<T>(latest: &Mutex<Option<T>>, frame: T, ready: &mpsc::Sender<Result<(), String>>) {
    let Ok(mut slot) = latest.lock() else { return };
    if slot.replace(frame).is_none() {
        let _ = ready.send(Ok(()));
    }
}

/// Waits for `publish_frame`'s first signal, a setup error from the
/// PipeWire thread, or `timeout`.
pub fn wait_for_first_frame(ready: &mpsc::Receiver<Result<(), String>>, timeout: Duration) -> Result<(), String> {
    match ready.recv_timeout(timeout) {
        Ok(result) => result,
        Err(mpsc::RecvTimeoutError::Timeout) => Err(format!(
            "pipewire: timed out waiting for the first frame: no frame from the compositor in {} s",
            timeout.as_secs()
        )),
        Err(mpsc::RecvTimeoutError::Disconnected) => Err("pipewire thread ended".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_use_frame_dimensions_when_portal_size_is_unavailable() {
        let mut stream = Stream {
            position: Some([-800, 10]),
            ..Stream::default()
        };
        let frame = Some([1600, 1200]);
        for size in [None, Some([0, 0]), Some([800, 0]), Some([-1, 600])] {
            stream.size = size;
            assert_eq!(stream.bounds(None), None);
            assert_eq!(stream.bounds(Some([0, 600])), None);
            assert_eq!(stream.bounds(frame), Some([-800.0, 10.0, 1600.0, 1200.0]));
        }

        // Keep logical dimensions on a scaled display.
        stream.size = Some([800, 600]);
        assert_eq!(stream.bounds(frame), Some([-800.0, 10.0, 800.0, 600.0]));
    }

    #[test]
    fn first_frame_supplies_missing_portal_bounds_before_ready() {
        let stream = Stream::default();
        let latest: Mutex<Option<[u32; 2]>> = Mutex::new(None);
        let (tx, rx) = mpsc::channel();
        let bounds = || stream.bounds(*latest.lock().unwrap());
        assert_eq!(bounds(), None);
        assert!(
            wait_for_first_frame(&rx, Duration::ZERO)
                .unwrap_err()
                .contains("timed out")
        );

        publish_frame(&latest, [2, 1], &tx);
        wait_for_first_frame(&rx, Duration::ZERO).unwrap();
        assert_eq!(bounds(), Some([0.0, 0.0, 2.0, 1.0]));

        // Later frames replace the newest one and never signal again.
        publish_frame(&latest, [3, 1], &tx);
        assert_eq!(bounds(), Some([0.0, 0.0, 3.0, 1.0]));
        assert_eq!(rx.try_recv(), Err(mpsc::TryRecvError::Empty));
    }

    #[test]
    fn startup_preserves_setup_errors_and_detects_worker_exit() {
        let (tx, rx) = mpsc::channel();
        tx.send(Err("pipewire: setup failed".into())).unwrap();
        drop(tx);
        assert_eq!(
            wait_for_first_frame(&rx, Duration::ZERO).unwrap_err(),
            "pipewire: setup failed"
        );
        assert_eq!(
            wait_for_first_frame(&rx, Duration::ZERO).unwrap_err(),
            "pipewire thread ended"
        );
    }

    #[test]
    fn first_frame_wait_times_out_with_a_clear_error() {
        let (_tx, rx) = mpsc::channel::<Result<(), String>>();
        let start = std::time::Instant::now();
        let err = wait_for_first_frame(&rx, Duration::from_millis(50)).unwrap_err();
        assert!(start.elapsed() >= Duration::from_millis(50));
        assert!(err.contains("no frame from the compositor"), "{err}");
    }

    /// KDE Plasma on Wayland: a window stream's portal properties carry no
    /// size (or 0 x 0). Private mode has no window until the first frame,
    /// and then the window fills the frame. A frame that arrives on the
    /// PipeWire thread reaches the capture side through the shared slot.
    #[test]
    fn kde_window_stream_without_a_size_gets_its_window_from_the_first_frame() {
        let t = TargetBinding { pid: 7, start_time: 8 };
        for size in [None, Some([0, 0])] {
            let kde = Stream {
                node: 52,
                position: None,
                size,
                source_type: Some(SOURCE_WINDOW),
            };
            let latest = std::sync::Arc::new(Mutex::new(None::<[u32; 2]>));
            let (tx, rx) = mpsc::channel();
            assert!(private_window(&kde, t, *latest.lock().unwrap()).is_empty());

            let shared = latest.clone();
            let worker = std::thread::spawn(move || {
                std::thread::sleep(Duration::from_millis(20));
                publish_frame(&shared, [750, 444], &tx);
            });
            wait_for_first_frame(&rx, FIRST_FRAME_TIMEOUT).unwrap();
            worker.join().unwrap();
            assert_eq!(
                private_window(&kde, t, *latest.lock().unwrap()),
                vec![WindowInfo {
                    owner: t,
                    rect: [0.0, 0.0, 750.0, 444.0],
                    on_screen: true
                }]
            );
        }
    }

    #[test]
    fn restore_tokens_are_kept_per_target_in_the_state_folder() {
        let p = |s: Option<&str>, h: Option<&str>, app: Option<&str>| {
            restore_token_path(s.map(Into::into), h.map(Into::into), app).map(|p| p.display().to_string())
        };
        assert_eq!(
            p(Some("/s"), Some("/home/u"), Some("gnome-calculator")).as_deref(),
            Some("/s/freefall/screencast/app-gnome-calculator.token")
        );
        assert_eq!(
            p(None, Some("/home/u"), None).as_deref(),
            Some("/home/u/.local/state/freefall/screencast/screen.token")
        );
        // A name can not leave the folder or hide as a dotfile.
        assert_eq!(
            p(Some("/s"), None, Some("../Text Editor")).as_deref(),
            Some("/s/freefall/screencast/app-_text_editor.token")
        );
        assert_ne!(p(Some("/s"), None, Some("A")), p(Some("/s"), None, Some("B")));
        assert_eq!(p(Some("rel"), None, None), None, "a relative state dir is ignored");
        assert_eq!(p(Some("/s"), None, Some("  ")), None);
        assert_eq!(parse_restore_token(" 3f2a-b9\n").as_deref(), Some("3f2a-b9"));
        assert_eq!(parse_restore_token(""), None);
        assert_eq!(parse_restore_token("a b"), None);
        assert!(restore_enabled(None) && restore_enabled(Some("1".into())));
        assert!(!restore_enabled(Some("0".into())) && !restore_enabled(Some("off".into())));
    }

    #[test]
    fn paths_codes_and_streams() {
        assert_eq!(
            request_path(":1.42", "ff_1"),
            "/org/freedesktop/portal/desktop/request/1_42/ff_1"
        );
        assert!(response(0).is_ok());
        assert!(response(1).unwrap_err().contains("cancelled"));
        assert!(response(2).is_err());
        assert_eq!(source_type(true), SOURCE_WINDOW);
        let monitor = Stream {
            node: 40,
            position: Some([1920, 0]),
            size: Some([2560, 1440]),
            source_type: Some(SOURCE_MONITOR),
        };
        assert_eq!(monitor.bounds(None), Some([1920.0, 0.0, 2560.0, 1440.0]));
        let t = TargetBinding { pid: 5, start_time: 6 };
        assert!(
            private_window(&monitor, t, None).is_empty(),
            "a monitor stream is never a Private-mode window"
        );
        let window = Stream {
            node: 41,
            position: None,
            size: None,
            source_type: Some(SOURCE_WINDOW),
        };
        assert_eq!(window.bounds(None), None);
        let empty = Stream {
            size: Some([0, 0]),
            ..window.clone()
        };
        assert_eq!(empty.bounds(None), None, "a 0 x 0 size is no size");
        assert_eq!(empty.bounds(Some([800, 600])), Some([0.0, 0.0, 800.0, 600.0]));
        let w = private_window(&window, t, Some([800, 600]));
        assert_eq!(
            w,
            vec![WindowInfo {
                owner: t,
                rect: [0.0, 0.0, 800.0, 600.0],
                on_screen: true
            }]
        );
    }
}
