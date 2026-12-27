//! Background mode for raw lines (click X Y, type, press): window messages
//! posted to the bound target only, pure. The user's pointer never moves and
//! nothing goes to the foreground app: each message is posted to a window
//! the real backend has checked belongs to the target instance (the window
//! under the point for mouse messages, the target's focused window for keys).
//!
//! Element lines (press #N, type #N, focus #N) do not come here: they go
//! through UI Automation patterns ([`crate::uia`]), which is the preferred
//! path. Posted messages do not change the keyboard state, so shortcuts with
//! modifiers (ctrl+s) are refused here: they need drive mode.

use freefall_client_core::lines::Button;
use freefall_client_core::plan::PlannedEvent;

use crate::keys::{self, Vk};

pub const WM_KEYDOWN: u32 = 0x0100;
pub const WM_KEYUP: u32 = 0x0101;
pub const WM_CHAR: u32 = 0x0102;
pub const WM_LBUTTONDOWN: u32 = 0x0201;
pub const WM_LBUTTONUP: u32 = 0x0202;
pub const WM_RBUTTONDOWN: u32 = 0x0204;
pub const WM_RBUTTONUP: u32 = 0x0205;
pub const WM_MBUTTONDOWN: u32 = 0x0207;
pub const WM_MBUTTONUP: u32 = 0x0208;
pub const WM_MOUSEWHEEL: u32 = 0x020A;
pub const WM_MOUSEHWHEEL: u32 = 0x020E;
pub const MK_LBUTTON: usize = 0x0001;
pub const MK_RBUTTON: usize = 0x0002;
pub const MK_MBUTTON: usize = 0x0010;

/// One message to post. Mouse messages carry the global point; the backend
/// finds the window under it, checks its owner and converts to client
/// coordinates (wheel messages keep screen coordinates, as Windows does).
#[derive(Debug, Clone, PartialEq)]
pub enum Msg {
    Mouse { msg: u32, x: f64, y: f64, wparam: usize },
    Wheel { msg: u32, x: f64, y: f64, delta: i16 },
    Key { msg: u32, vk: u16 },
    Char { unit: u16 },
    Sleep { ms: u64 },
}

fn button_msgs(b: Button) -> (u32, u32, usize) {
    match b {
        Button::Left => (WM_LBUTTONDOWN, WM_LBUTTONUP, MK_LBUTTON),
        Button::Right => (WM_RBUTTONDOWN, WM_RBUTTONUP, MK_RBUTTON),
        Button::Middle => (WM_MBUTTONDOWN, WM_MBUTTONUP, MK_MBUTTON),
    }
}

const MODIFIER_NAMES: [&str; 12] = [
    "cmd",
    "win",
    "rightcmd",
    "shift",
    "rightshift",
    "control",
    "ctrl",
    "rightcontrol",
    "option",
    "alt",
    "rightoption",
    "fn",
];

/// The messages for planned events. Mouse events need a point first (every
/// planned click starts with a move); modifier keys are refused.
pub fn messages(events: &[PlannedEvent]) -> Result<Vec<Msg>, String> {
    let mut out = Vec::new();
    let mut at: Option<(f64, f64)> = None;
    let mut buttons = 0usize;
    for e in events {
        match e {
            PlannedEvent::MouseMove { x, y } => at = Some((*x, *y)),
            PlannedEvent::MouseDown { button } | PlannedEvent::MouseUp { button } => {
                let (x, y) = at.ok_or("bad_command: no point for the click")?;
                let (down, up, mk) = button_msgs(*button);
                let msg = if matches!(e, PlannedEvent::MouseDown { .. }) {
                    buttons |= mk;
                    down
                } else {
                    buttons &= !mk;
                    up
                };
                out.push(Msg::Mouse {
                    msg,
                    x,
                    y,
                    wparam: buttons,
                });
            }
            PlannedEvent::Scroll { dx, dy } => {
                let (x, y) = at.ok_or("bad_command: no point for the scroll")?;
                // Same signs as drive mode's SendInput records (keys::records).
                for (msg, lines) in [(WM_MOUSEWHEEL, *dy), (WM_MOUSEHWHEEL, -*dx)] {
                    if lines == 0 {
                        continue;
                    }
                    let delta = lines * keys::WHEEL_DELTA;
                    let delta = i16::try_from(delta).map_err(|_| "scroll distance exceeds the Windows wheel range")?;
                    out.push(Msg::Wheel { msg, x, y, delta });
                }
            }
            PlannedEvent::KeyDown { key } | PlannedEvent::KeyUp { key } => {
                if MODIFIER_NAMES.contains(&key.to_ascii_lowercase().as_str()) {
                    return Err("background_modifiers: shortcuts with modifiers need drive mode on Windows".into());
                }
                let vk = match keys::virtual_key(key)? {
                    Vk::Code(vk) => vk,
                    Vk::NeedsLayout(c) => {
                        // A punctuation key in background: its character, typed.
                        if matches!(e, PlannedEvent::KeyDown { .. }) {
                            out.extend(
                                keys::utf16_units(&c.to_string())
                                    .into_iter()
                                    .map(|unit| Msg::Char { unit }),
                            );
                        }
                        continue;
                    }
                };
                let msg = if matches!(e, PlannedEvent::KeyDown { .. }) {
                    WM_KEYDOWN
                } else {
                    WM_KEYUP
                };
                out.push(Msg::Key { msg, vk });
            }
            PlannedEvent::Unicode { text } => {
                for piece in keys::typed(text) {
                    match piece {
                        keys::Typed::Key(vk) => {
                            out.push(Msg::Key { msg: WM_KEYDOWN, vk });
                            out.push(Msg::Key { msg: WM_KEYUP, vk });
                        }
                        keys::Typed::Unit(unit) => out.push(Msg::Char { unit }),
                    }
                }
            }
            PlannedEvent::Sleep { ms } => out.push(Msg::Sleep { ms: *ms }),
        }
    }
    Ok(out)
}

/// The messages that type `text` into an edit control when each is sent to its
/// window (`type #N`) instead of posted. A sent key never passes the app's
/// TranslateMessage, so no character follows it and the character is sent
/// here. A classic Edit takes a line break only as the character; RichEdit
/// (Windows 11 Notepad) ignores that character and takes the key. A line break
/// is therefore all that a Return press gives a control: key down, character,
/// key up. Both take a tab as the character.
pub fn sent_text(text: &str) -> Vec<Msg> {
    let mut out = Vec::new();
    for piece in keys::typed(text) {
        match piece {
            keys::Typed::Key(vk @ keys::VK_RETURN) => out.extend([
                Msg::Key { msg: WM_KEYDOWN, vk },
                Msg::Char { unit: 0x0D },
                Msg::Key { msg: WM_KEYUP, vk },
            ]),
            // Only VK_TAB is left, and it is the tab character's own code.
            keys::Typed::Key(unit) | keys::Typed::Unit(unit) => out.push(Msg::Char { unit }),
        }
    }
    out
}

/// `text` up to where `type #N` reads the field back, and the rest: the end of
/// the first plain characters, before any line break or tab after them. An app
/// may submit and clear its field on Return or Tab, and an empty field read
/// after that would look like nothing arrived. `None` when there is no plain
/// character to look for.
pub fn split_for_readback(text: &str) -> Option<(&str, &str)> {
    let start = text.find(|c: char| !c.is_control())?;
    let end = text[start..].find(char::is_control).map_or(text.len(), |i| start + i);
    Some(text.split_at(end))
}

/// Whether typing `typed` over the whole text `before` can leave the field as
/// it was, so that an unchanged field says nothing. Control characters do not
/// count: a control has its own line ends ("\n" is read back as "\r\n"), and a
/// single-line field drops them.
pub fn same_when_typed_over(before: &str, typed: &str) -> bool {
    let plain = |c: &char| !c.is_control();
    before.chars().filter(plain).eq(typed.chars().filter(plain))
}

/// lParam of a WM_KEYDOWN or WM_KEYUP: repeat count 1, the scan code, and
/// for key up the previous-state and transition bits.
pub fn key_lparam(msg: u32, scan: u32, extended: bool) -> isize {
    let mut l = 1u32 | ((scan & 0xFF) << 16);
    if extended {
        l |= 1 << 24;
    }
    if msg == WM_KEYUP {
        l |= (1 << 30) | (1 << 31);
    }
    l as i32 as isize
}

/// lParam with a point: x in the low word, y in the high word, both signed.
pub fn point_lparam(x: i32, y: i32) -> isize {
    (((y as u16 as u32) << 16) | (x as u16 as u32)) as i32 as isize
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_click_is_down_and_up_at_the_planned_point() {
        let ev = [
            PlannedEvent::MouseMove { x: 120.5, y: 40.5 },
            PlannedEvent::MouseDown { button: Button::Left },
            PlannedEvent::MouseUp { button: Button::Left },
        ];
        assert_eq!(
            messages(&ev).unwrap(),
            vec![
                Msg::Mouse {
                    msg: WM_LBUTTONDOWN,
                    x: 120.5,
                    y: 40.5,
                    wparam: MK_LBUTTON
                },
                Msg::Mouse {
                    msg: WM_LBUTTONUP,
                    x: 120.5,
                    y: 40.5,
                    wparam: 0
                },
            ]
        );
        assert!(
            messages(&[PlannedEvent::MouseDown { button: Button::Left }]).is_err(),
            "no point"
        );
    }

    #[test]
    fn text_is_chars_and_named_keys_are_key_messages() {
        let ev = [
            PlannedEvent::Unicode { text: "é😀".into() },
            PlannedEvent::KeyDown { key: "return".into() },
            PlannedEvent::KeyUp { key: "return".into() },
            PlannedEvent::KeyDown { key: ";".into() },
            PlannedEvent::KeyUp { key: ";".into() },
        ];
        let m = messages(&ev).unwrap();
        assert_eq!(m.len(), 3 + 2 + 1);
        assert_eq!(
            m[3],
            Msg::Key {
                msg: WM_KEYDOWN,
                vk: 0x0D
            }
        );
        assert_eq!(m[5], Msg::Char { unit: ';' as u16 });
    }

    #[test]
    fn modifier_shortcuts_are_refused_in_background() {
        let ev = [
            PlannedEvent::KeyDown { key: "control".into() },
            PlannedEvent::KeyDown { key: "s".into() },
        ];
        let e = messages(&ev).unwrap_err();
        assert!(
            e.starts_with("background_modifiers:") && e.contains("drive mode"),
            "{e}"
        );
    }

    #[test]
    fn wheel_deltas_match_drive_mode() {
        let ev = [
            PlannedEvent::MouseMove { x: 1.0, y: 2.0 },
            PlannedEvent::Scroll { dx: 1, dy: -2 },
        ];
        assert_eq!(
            messages(&ev).unwrap(),
            vec![
                Msg::Wheel {
                    msg: WM_MOUSEWHEEL,
                    x: 1.0,
                    y: 2.0,
                    delta: -240
                },
                Msg::Wheel {
                    msg: WM_MOUSEHWHEEL,
                    x: 1.0,
                    y: 2.0,
                    delta: -120
                },
            ]
        );
        // The same numbers drive mode sends through SendInput.
        let drive = keys::records(&ev, [0, 0, 100, 100]).unwrap();
        assert_eq!(
            drive[1],
            keys::Record::Mouse {
                dx: 0,
                dy: 0,
                data: -240,
                flags: keys::MOUSEEVENTF_WHEEL
            }
        );
        assert_eq!(
            drive[2],
            keys::Record::Mouse {
                dx: 0,
                dy: 0,
                data: -120,
                flags: keys::MOUSEEVENTF_HWHEEL
            }
        );
    }

    #[test]
    fn lparams_pack_like_win32() {
        assert_eq!(point_lparam(10, 20), 0x0014_000A);
        assert_eq!(point_lparam(-1, 0), 0x0000_FFFF);
        assert_eq!(key_lparam(WM_KEYDOWN, 0x1C, false), 0x001C_0001);
        assert_eq!(key_lparam(WM_KEYUP, 0x1C, false) as u32, 0xC01C_0001);
    }

    #[test]
    fn sent_line_breaks_and_tabs_carry_their_characters() {
        let c = |c: char| Msg::Char { unit: c as u16 };
        let key = |msg| Msg::Key {
            msg,
            vk: keys::VK_RETURN,
        };
        let line_break = [key(WM_KEYDOWN), Msg::Char { unit: 0x0D }, key(WM_KEYUP)];
        for text in ["a\nb\tc", "a\r\nb\tc", "a\rb\tc"] {
            let mut want = vec![c('a')];
            want.extend(line_break.clone());
            want.extend([c('b'), Msg::Char { unit: 0x09 }, c('c')]);
            assert_eq!(sent_text(text), want, "{text:?}");
        }
        assert_eq!(sent_text(""), vec![]);
        // A character outside the BMP is its two surrogates.
        assert_eq!(
            sent_text("\u{1F600}"),
            vec![Msg::Char { unit: 0xD83D }, Msg::Char { unit: 0xDE00 }]
        );
    }

    #[test]
    fn the_field_is_read_back_before_a_line_break_could_clear_it() {
        assert_eq!(split_for_readback("hello"), Some(("hello", "")));
        assert_eq!(split_for_readback("hello\n"), Some(("hello", "\n")));
        assert_eq!(split_for_readback("one\r\ntwo"), Some(("one", "\r\ntwo")));
        assert_eq!(split_for_readback("tag\tnext"), Some(("tag", "\tnext")));
        assert_eq!(split_for_readback("\n\u{e9}t\u{e9}\n"), Some(("\n\u{e9}t\u{e9}", "\n")));
        // Nothing to look for.
        assert_eq!(split_for_readback(""), None);
        assert_eq!(split_for_readback("\n\t"), None);
    }

    #[test]
    fn the_same_text_typed_over_a_field_may_leave_it_unchanged() {
        for (before, typed) in [
            ("same", "same"),
            ("\r\nafter", "\nafter"),
            ("\rafter", "\r\nafter"),
            ("one line", "\none line"),
        ] {
            assert!(same_when_typed_over(before, typed), "{before:?} {typed:?}");
        }
        // Here the first plain characters alone must change the field.
        for (before, typed) in [("one\r\ntwo", "one"), ("", "new"), ("old", "new")] {
            assert!(!same_when_typed_over(before, typed), "{before:?} {typed:?}");
        }
    }

    #[test]
    fn unicode_newlines_and_tabs_emit_key_messages() {
        let got = messages(&[PlannedEvent::Unicode {
            text: "a\r\nb\tc".into(),
        }])
        .unwrap();
        let key = |msg, vk| Msg::Key { msg, vk };
        assert_eq!(
            got,
            vec![
                Msg::Char { unit: b'a' as u16 },
                key(WM_KEYDOWN, keys::VK_RETURN),
                key(WM_KEYUP, keys::VK_RETURN),
                Msg::Char { unit: b'b' as u16 },
                key(WM_KEYDOWN, keys::VK_TAB),
                key(WM_KEYUP, keys::VK_TAB),
                Msg::Char { unit: b'c' as u16 },
            ]
        );
    }
}
