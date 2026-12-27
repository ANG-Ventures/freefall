# Agent log for #1668: Windows Background: type into classic edit controls without taking the foreground

Every prompt and message sent to the coding agent for this change, in order (Pacific time). "Message" is
what I typed in chat. "Task" is the written brief an agent run started from; I use an assistant agent that
turns my messages into these briefs, so most of the long text was written by it, not by me. "Note" is a
message added to a task while it ran.

The text is copied as it was sent. Names of my machines, accounts, private paths and message ids are
replaced by [brackets]. The same runs also worked on other Freefall changes (#1666, a Wayland fix), so some
briefs cover more than this PR.

## 2026-12-16 12:18 Message

```text
Well does freefall work on linux?
```

## 2026-12-16 12:19 Message

```text
Yes do it
```

## 2026-12-16 13:27 Message

```text
Anyway to fix it so it works or should we use deskdive for linux?
```

## 2026-12-16 13:48 Message

```text
"Okay, as far as fixing free fall in Linux goes, let's go ahead and do that. I think that's a good idea. I think we should upstream the fixes that we make and then I'm fine, you know, maintaining our own fork. It's fine."
```

## 2026-12-16 14:12 Task C: Freefall Windows client: baseline and fix background mode on the [Windows VM] VM (no bare-metal boots)

```text
origin: [chat link]

Repo: ANG-Ventures/freefall

Owner ask (the owner, (chat), 2026-12-16 14:11 PT): make Freefall work on Windows too, using the Windows
VMs only. NO bare-metal Windows boot of [Linux desktop] or [Windows VM host], ever, for this card.

## Goal
Measure, then fix, Freefall's Windows client (Rust, `clients/windows`, upstream preview) in background mode on the
Windows VM, through the real path, graded by reading the app. Same shape as sibling card [task B] (Linux): fixes on
our fork, one upstream-ready branch per fix, review files attached, NOTHING opened upstream.

## Where
- Fork github.com/ANG-Ventures/freefall; base on upstream main (re-read it; 4ddb9ab5ba at carding). Coordinate with
  [task B]: shared brain-side fixes (planner told what the platform's background mode can do; a refused command fed
  back instead of stopping the task) belong to ONE branch; read that card's comments before writing brain code.
- VM: use **[Windows VM] on [Windows VM host]** (`ssh [host]`). Do NOT use [Windows VM]: [Linux desktop]'s Windows has Smart App Control
  on and blocks unsigned executables (a local build or their unsigned MSI). Everything about starting, reaching and
  stopping the VM is [my own guide], section "Deploying software to the Windows drives WITHOUT
  rebooting": `sudo -n [vm tool] start --card <this card> --ttl 3h`, read the VM address from the guest agent, PowerShell
  via scp + `-File`, things that need the desktop run in the console session through a one-shot `/IT` scheduled task,
  screenshots with `virsh screenshot`. The VM is the same install as bare metal: anything installed persists to it.
  Keep installs to a folder under `[path]` and list them in the handback.
- **This card owns stopping the VM.** `[vm tool] stop` (clean shutoff), `[vm tool] status` clean, description cleared, is the
  last step of every work session, and before handback.
- The VM has one virtual screen and no GPU; that is fine for this test. Real monitors are out of scope.
- Model: Claude Sonnet through the [my Mac] relay. The brain may run on the [my Mac] or in the VM; the client must reach
  it (the Ubuntu host cannot reach its own VM over the network; other LAN hosts can). Say which you chose and why.
- Mac baseline for comparison and the grading approach: [my own guide];
  scripts in `[path]` on the [my Mac] (read with `ssh [my Mac]`).

## Tasks (3 runs each, graded by a UI Automation read of the app, never by Freefall's own "done")
1. Calculator: 12 times 34. 2. Notepad, a new empty file: type a sentence. 3. Notepad: type, then change one word.
4. Settings: go to the Display page. Record pass count and seconds, and whether the foreground window changed.
Notepad writes to a file under the install folder only; close everything you opened.

## Order
1. Baseline: build or install the pinned client, run the 4 tasks, report the table and every failure cause.
2. Fix what is fixable in background mode (element list gaps, refusals, capture start, whatever the baseline shows),
   with their offline tests (`make test-windows`, `make check-windows`, `make test-brain`) green.
3. Re-run the 4 tasks from our `fleet` branch. Then prepare upstream branches + review files per skill
   `upstream-attribution-and-contribution-etiquette` §2/§3b/§3d (their PR template, AI-assistance line, `[CONFIRM: ...]`
   for facts about our setup). Check open upstream PRs/issues touching the Windows client before each fix.

## Handback
Baseline and after tables, branch names + head SHAs, gate output, review file paths, what was installed in Windows
and where, VM stopped (paste `[vm tool] status`).
```

## 2026-12-16 14:19 Message

```text
Spec it all out

Card windows too
```

## 2026-12-16 14:20 Note on task C

```text
Spec now governs this card (the owner [message id]): [my spec document]. Read it before your next step; where it and the card body disagree, the spec wins. Key additions: invariants (background only, foreground unchanged per run, fork is public so no fleet internals on upstream branches, VM stopped by this card), the shared brain fix is owned by [task B], acceptance targets in its Acceptance section.
```

## 2026-12-16 14:51 Note on task C

```text
the operator 14:51 PT (the operator's call). Please confirm whether [Windows VM host] loopback 8765 belongs to your VM run and note cleanup disposition for temporary listeners including 8799 and VM console on [another task] when finished. No interruption requested.
```

## 2026-12-16 18:14 Task E: Freefall phase 4: one fleet branch for all OSes, shared brain fix, Windows re-run

```text
origin: [chat link]

Repo: ANG-Ventures/freefall

Phase 4 of the spec [my spec document] (the spec
wins over this body). the owner accepted the Windows Store-app foreground limit (chat)); see the
spec's Resolved decisions. Read the handbacks of [task B], [task C], [task D] first.

## Do
1. One brain branch: fold `prop/windows-background-planner-and-recovery` ([task C]) into the shared brain fix with
   [task D]'s edit-text wording, so every OS is told one consistent thing. Add: a firmer Windows hint that Calculator
   takes typed keys (not Invoke), and handling for a planner reply that carries a code fence or a repeated plan
   (the Windows "planner returned no text" stop). Offline tests red without the change.
2. Merge the two Windows client fix branches into `fleet`, so `fleet` is the single branch for all three OSes.
   Gates on `fleet` via the CI host ([my own guide]): test-linux, check-linux, test-windows, check-windows,
   test-brain; name failures that also fail on upstream main.
3. Windows re-run on [Windows VM] VM ([my own guide]; `[vm tool] start --card <this card> --ttl 2h`, this card
   stops it, paste `[vm tool] status`): 4 tasks x 3. Target: 12/12 pass; foreground unchanged for Notepad; Calculator
   foreground unchanged in most runs; Settings foreground change is the accepted limit.
4. Linux rig re-run ([task B]'s `rig.sh`/`rig-trial.py`, headless, never [Linux desktop]'s real desktop) to show no regression.
5. Update the review files for upstream (one per fix, format as [task B]'s) to the final branch SHAs, privacy grep
   0 hits. Open nothing upstream.

## Not yours
The Mac 12/12 re-run, moving the three installs' pins, the skill/notes updates and [Linux desktop] real-desktop proof: the
operator does those after this hands back.

## Handback
`fleet` head SHA, branch list + SHAs, gate output, Windows and Linux-rig tables, review file paths, VM stopped.
```

## 2026-12-16 20:35 Task F: Freefall upstream send branches: re-author to the owner, drop reply-cut from brain PR, final texts

```text
origin: [chat link]

Repo: ANG-Ventures/freefall

Phase 5 prep of the spec [my spec document] (spec wins).
the owner's rulings, (chat): AI line option C, post set option A, reply-cut part out of upstream (B).
Read [task E]'s handback and review files first. Open NOTHING upstream; the owner reads the diffs before anything posts.

## Do
1. Re-check upstream main (was 4ddb9ab5ba59). For each upstream-bound fix make a send branch `send/<topic>` on the
   current upstream main, every commit authored AND committed as `Kyzcreig <9063726+Kyzcreig@users.noreply.github.com>`,
   one commit per PR (squash), message in their style with no fleet internals:
   - send/linux-portal-app-id (from fix/linux-portal-app-id a5c7dcc)
   - send/background-planner-and-recovery (from fix/background-planner-and-recovery 4bb2613) WITHOUT the reply-cut part:
     drop the LineParser "reply that starts over" change, its `reply_cut` loop/log/feedback, and its two tests
     (`test_a_reply_that_starts_over_runs_once`, `test_a_reply_that_starts_over_after_a_code_fence_runs_once`). Keep
     everything else (per-OS hints, refusal feedback, ctrl+a then type #N replace, calculator hint).
   - send/windows-background-type-keeps-foreground (from 327048e)
   - send/linux-wayland-window-extents (from 65c1c8f): prepare only; it posts after upstream #400 merges.
   `fleet` is NOT changed (it keeps the reply-cut part).
2. Gates per send branch on the CI host [my own guide]: the make targets that apply (test-linux,
   check-linux, test-windows, check-windows, test-brain), failures compared with upstream main. Privacy grep of each
   send branch (diff + messages) = 0 hits.
3. Rewrite the review files to final form, one per post: title, body exactly as it would post, with the AI line
   "AI assistance: written with an AI coding agent; I read the diff and the test results before sending." and no
   [CONFIRM]/[OWNER] markers left; the #432 comment text (from fix/linux-screencast-restore) likewise. Update the
   brain PR body to drop the reply-cut item and the #1504/#1608 paragraph. Each file names its send branch, head SHA
   and a GitHub compare link `https://github.com/ANG-Ventures/freefall/compare/<upstream-main-sha>...send/<topic>`.

## Handback
Send branches + SHAs, gate output, privacy grep, the five final review files (4 PRs incl. the held one, 1 comment).
```

## 2026-12-16 21:03 Note on task F

```text
AI line change (the owner (chat): the operator reads the code for him, they go over it, then post). Use exactly: 'AI assistance: written with an AI coding agent I run, which also reviewed the diff and the test results; I went over the change and the results with it before sending.' in every final review file instead of the line in the body.
```

## 2026-12-21 18:03 Task L: Freefall Windows VM: re-run the Background front-window check with [another app] quit (measurement only)

```text
origin: [chat link]

Repo: ANG-Ventures/freefall

Measurement only: no code changes, push nothing, post nothing upstream. Re-run the Windows Background-mode check that
card [task K] could not read cleanly.

## Background
Freefall runs in the Windows VM `[Windows VM]` on [Windows VM host] (install [path], pinned to fork
ANG-Ventures/freefall `fleet` 762feb5f5515; the client binary is the 07eb285 build, no client code changed since). Start
and stop the VM the way cards [another task] and [task K] did [my own guide]. VM ONLY: never boot bare-metal Windows, never use the VM `[Windows VM]`. Shut the VM off when done
and confirm it is off.

On [task K]'s smoke (Calculator 12x34 in Background mode) the answer was right and Calculator never came to the front,
but a [another app] window (screen-capture app in the VM) held the foreground and the foreground moved inside the [another app] process
at 2.3 s, before Freefall's first input at 3.4 s. So "the front window did not change" was not readable.

## Do
1. Before any Freefall run: list what holds the foreground and whether [another app] is running; find how [another app] starts (Run key,
   Startup folder, scheduled task, service) and when it was installed (do NOT uninstall it and do NOT change its
   autostart; report it). Quit the [another app] process for this session only, and put a plain idle window in front (File
   Explorer or an empty Notepad that is NOT the task's target) so there is a known foreground to watch.
2. Sample the foreground window (hwnd, pid, process name, title) at 100 ms or faster for the whole of each run, with
   timestamps on the same clock as the client's input log.
3. Runs, all in Background mode with the installed client and the brain where the previous cards ran it:
   Calculator 12x34 x3; Notepad "type a sentence" x1; Notepad "type then replace the text" x1.
   Grade each by reading the app (UIA), not by the client's own word.
4. For each run report: result, seconds, every foreground change with its time and owning process, and whether any
   change falls after Freefall's first input. PASS = right result and no foreground change after the first input that
   belongs to the target app or to Freefall.
5. If [another app] (or anything else) takes the foreground again on its own, say what and when, and still give the per-run
   attribution.

## Handback
The per-run table, the [another app] findings (how it starts, since when), VM state at the end (off), anything not done.
```

## 2026-12-21 21:27 Note on task L

```text
Operator (home session), 21:28 PST 12-21: ended the void harness run on the [my Mac] (46221; VM killed by the 20:49-approved [Windows VM host] reboot, [another task]), VM was off and clean, stray brain killed, original Notepad backup intact in the VM. Relaunched orch.sh from the [my Mac] directly (no ssh-door dependency); its trap restores Notepad via final.ps1 and stops the VM. Do not start a second run.
```

## 2026-12-21 21:44 Note on task L

```text
PASS 5/5, run by the operator from the [my Mac] 21:36-21:43 PST 12-21 on [Windows VM] (fleet 762feb5, client binary 07eb285 build). Calculator 12x34: 3.5/3.3/3.7 s; Notepad type 6.7 s; Notepad type-then-replace 9.4 s; each graded by UIA read. Foreground sampled every ~10 ms (max gap 57 ms; 336 ms once in the type run): the idle File Explorer window held the front from start to end in every run, 0 changes. [another app]: HKCU Run key '[another app].exe /popup', enabled, installed 2026-01-07; quit for the session before the type run, not running in the others; autostart untouched. Earlier no-result runs: Windows was finishing an update and sat at the login screen with nobody signed in (21:28 boot), restarted itself 21:32, auto-logon worked 21:33; the 21:13 run was killed by the approved host reboot. End state: Notepad state restored (29 files, 0 differences), FF-Trial task and scratch dirs gone, VM off, clean, desc cleared, brain stopped.
```

## 2026-12-25 10:22 Task M: freefall #1667 and #1668: add the agent log, demo video and test before they are closed on 2027-01-01

```text
origin: [chat link]

Repo: Kyzcreig/freefall

the owner wants these saved (chat), 12-25): our two open PRs on walidboulanouar/freefall, #1667 (Background mode on Linux and Windows: tell the planner what reaches the app) and #1668 (Windows Background: type into classic edit controls without taking the foreground), will be closed by that project on 2027-01-01 unless each carries what the project's contribution rules ask for: an agent log and a demo video; #1668 also a before/after test. #1667 conflicts in 4 files (README.md, session_fake.rs, input.rs and one more); #1668 conflicts in README.md only. #1666 is replaced (its issue #820 was closed by upstream commit 29eb69b with another design): close it with one short note.

First read the project's CONTRIBUTING and PR template and quote exactly what 'agent log' and 'demo video' must be (format, length, where attached), then deliver exactly that:
1. Rebase both branches on upstream main, resolve the conflicts, build, run the tests.
2. Agent log: the real log of an agent run exercising the change, in the form the project asks for. Not a made-up transcript.
3. Demo video: a real screen recording of the feature working. #1667 covers Linux and Windows; #1668 is Windows only. The fleet has a Linux desktop host ([Linux desktop], GNOME) and Windows via the dual-boot/VM lane [my own guide]; pick what works and say which host you used. Keep each video short (under 60 s), show before and after, no narration needed. If a platform cannot be recorded by an agent, say exactly why and what is missing; do not fake it.
4. #1668: add the before/after test the rules ask for.
5. Push, update each PR description with the log and the video, and take the PRs out of draft if the rules require it.
Also answer for the owner: does our fork (Kyzcreig/freefall or ANG-Ventures/freefall, check which exists) already carry these two changes on its main branch, so they survive even if upstream closes the PRs? If not, say what it takes.

Write to maintainers in plain English [my own guide]. Hand back the two heads, links to the log and the video on each PR, and the deadline margin.
```

## 2026-12-25 12:25 Note on task M

```text
the operator's call 12:25 PT 12-25, ruling A: pinned to [Windows VM host]. Use the existing workspace [path]. The [Windows VM]'s lease runs out about 12:46 PT: FIRST extend or re-take it the supported way [my own guide], then record the two Windows videos (real runs, no faking), restore Notepad's state, and hand back with the video files' paths and the two finished PR descriptions. Publishing under my GitHub login (video links, descriptions, mark #1667 and #1668 ready, close #1666) is mine on your handback: put the exact text and files in one folder for me.
```

## 2026-12-25 13:00 Note on task M

```text
This card runs ON pool host [Windows VM host] as login [user], in the existing workspace [path] (the operator, ruling A). If [Windows VM host] is short of memory, wait for it; do not run elsewhere.
```

## 2026-12-26 23:10 Message

```text
A yes
```

This answers my agent's question: "Do we make the changes the Freefall maintainer asked for on our two open PRs,
#1667 and #1668?" Option A was "Fix both".

## 2026-12-26 21:08 Task R: Freefall #1668: maintainer's two changes (Return/Tab as characters, read-back), VM proof, rebase, draft reply

````text
origin: [chat link]

host: [Windows VM host]

Repo: ANG-Ventures/freefall

Runs on [Windows VM host] because the proof needs the Windows VM [Windows VM], which only that host can start and stop.

Maintainer review on upstream PR walidboulanouar/freefall#1668 (ours, from Kyzcreig). The owner said fix it (chat). POST NOTHING upstream and DO NOT push to any `send/*` branch or `fleet`: that would change the live PR or our installed build. The operator reads, shows the owner the reply, and posts after his yes.

State (2026-12-26 21:08 PT): PR head = fork branch `send/windows-background-type-keeps-foreground` = 819487278341 (1 commit on upstream a85dec96a). Upstream main = 58036f2a533b; the PR conflicts. Re-read both before starting.

## The review (dahani9091, 2026-12-26T05:41Z), verbatim
"At 81948727, two things before it can land:
1. Return and Tab are sent as WM_KEYDOWN, so classic Edit controls (Notepad included) will likely drop line breaks and tabs. Could you send them as WM_CHAR 0x0D / 0x09 instead, and add a test that types two lines and reads both back?
2. There is no read-back after typing, so a control that ignores WM_CHAR still reports success. Could you read the value back and fail with `type_not_delivered` when it is unchanged, with a test for that case?"

## Do
1. First check what upstream main now does for Windows background typing: commit c89fa5c71 names it. If upstream already covers this PR, stop and hand back that finding with the evidence.
2. Measure his first point on the real VM before changing anything: type two lines and a tab into Windows 11 Notepad and into a plain `Edit` control at 819487278341, read back through UIA, report what arrived. He says "likely"; say what is true.
3. Rebase onto current upstream main on a new branch `reply/1668-r2`. Label each conflict mechanical or semantic; report a semantic one, do not guess.
4. Fix: Return and Tab as WM_CHAR 0x0D / 0x09. Read the value back after typing and fail with `type_not_delivered` when it is unchanged. Handle honestly: typing an empty string, a control that normalises line endings, a slow control (bounded wait), a read-back that itself fails. Never read a password field. Check whether `type_not_delivered` already exists in the protocol file; add it there if not. The front window must still never change.
5. Tests: the two he asked for in clients/windows/tests/e2e_windows.rs (two lines read back; a control that ignores WM_CHAR), plus offline tests where the logic allows. Each red with its part reverted.
6. Commits authored and committed as Kyzcreig [email]. Push `reply/1668-r2` to the fork only.
7. Gates, new head vs upstream main on the same host [my own guide]: test-windows, check-windows, client-core tests, make test-brain if Python or protocol changed (compare failing ids), fmt, clippy -D warnings (msvc), ruff. Then the e2e tests on the VM at main and at the new head.
8. Privacy grep of diff, messages and drafts: no hostnames, card ids, local paths, account or fleet names.

## VM rules [my own guide]
VM [Windows VM] only: never boot bare-metal Windows, never [another VM]. `[vm tool] start --card <this card> --ttl 2h`. SSH answering does not mean anyone is signed in: wait for `quser` to show `console ... Active` before any `/IT` task. Back up Notepad's saved state first and restore it after. [another app] autostarts and can take the front: close it for the session, leave its autostart alone. At the end remove your files and task, stop the VM, confirm it is off.

## Drafts, as card comments
- `REPLY DRAFT #1668 r2`: plain English, quote each request, say what was measured, what changed, commit SHA, tests, what was not run. [my own guides].
- `PR BODY r2`: exact edits needed to the description. Upstream CONTRIBUTING.md ("What a PR needs") wants the before/after proof and commands to match the new head. Say whether the existing demo video still shows true behaviour.
- `AGENT LOG r2`: the prompts for this round, redacted, to append to agent-log-1668.md on branch `pr-evidence`. Do not push it.
- `FLEET NOTE`: the smallest patch that carries both fixes to `fleet` (762feb5f5515, older upstream base), and whether it applies cleanly.

Handback: upstream overlap, the VM measurement, conflict list, branch and SHA, gate numbers, VM end state, the four comments.
````
