# Notes for the PdfCraft chat

Kept by Claude for the user's PdfCraft work, so any new chat can pick up where the last left off. This branch
(`claude/notes` on addition-official/pdfcraft) is notes only: never part of a PR. Update it whenever something
changes. Last updated: 2026-12-19 evening (quality bar; three jobs running).

Also read: the shadow handoff note,
https://github.com/addition-official/craft-libs/blob/claude/shadow-handoff/SHADOW-HANDOFF.md (window shadow and
rounded corners, the personal build plan, environment tips). This file doesn't repeat it.

## The user

- Vibe coding: not a programmer. Explain in **plain, short words**. No jargon, no made-up nicknames for things,
  no info dumps. Don't ask them technical questions they can't answer; decide and tell them.
- **American English, never em dashes.**
- Linux, KDE Plasma 6, Wayland. Uses PdfCraft (ArtCraft) 0.23.2 with PdfCraft's own title bar. Machine details are
  in the manager's local memory, never on GitHub.
- Wants an **HTML mockup first** for new UI behavior (tested in a browser before sending, not buggy), then a plan
  in plain words, then code.
- **Throwaway test builds** to try features before anything goes upstream. Check each build thoroughly in a real
  window before sending ("don't just believe me"). Must match the approved mockup.
- When sending a test build, always give **one command to paste** (they keep it in ~/Downloads):
  `cd ~/Downloads && tar -xJf <file>.tar.xz && mkdir -p ~/pdfcraft-test && cd <folder> && HOME=~/pdfcraft-test ./pdfcraft`
  and a short list of **what to test**.
- Before starting new work, have a Haiku subagent check upstream for existing issues/PRs (don't duplicate).
- They open PRs and post comments themselves from links/text Claude gives them.
- "What to test" means checks with an expected result ("do X: you should see Y"), not bare steps.
- Background commands notify on finish: never add a command that just waits for another.
- One feature = one PR with clean commits in reading order, not a chain of PRs (reviewers' time).
- Don't prepare work that waits on a merge in repos with 500+ open PRs (pdfcraft, craft-libs merge slowly);
  egui and winit are fine.
- Post replies to review findings a job fixed without asking; click like a person on GitHub, no page scripts.
- Test builds and judge how they LOOK mid-action before handing them over, not only whether the bug is gone.
- Cloud jobs never use pop-up questions (AskUserQuestion); questions go in the status file with a recommended answer.
- Start ready jobs on the user's next message; don't leave a "say go" buried at the end.
- Never take pictures of the user's real screen; test GUI things in a private hidden display (Xvfb is installed).
- Mockups: HTML in ~/Downloads/pdfcraft-mockups, served at localhost:8765 only while the user looks at one.

## The manager

A local Claude Code session in the desktop app on the user's PC, with Claude in Chrome for
GitHub writes (the PC has no `gh` and no token; reads use public `curl`/`git`). Cloud sessions do the coding.

## Next steps for the manager (2026-12-19, evening)

Every job brief carries the QUALITY BAR (real-use testing in Xvfb and weston on the packaged build, frame-by-frame
recording of anything that moves, looks checks, try-to-break-it, a test per bug found, honest "couldn't check"
list). Then the manager repeats the key checks in Xvfb (recording frames for moving things) before the user gets
a build, and hands it over with a table of what the build includes and doesn't.

1. #9534 comment drag: v3 looked right in single screenshots but "teleports" on the user's real GPU (comment and
   its selection frame jump between positions frame to frame). Job `comment-drag` is making v4 (one source of truth
   per frame, every-frame test). Then a combined test build with `claude/tool-back-to-select`.
2. Drawing tools hand back to Select: `claude/tool-back-to-select` DONE and checked; user tested (works). PR text in
   status/tool-back-to-select-pr.md. Open the PR together with or after #9534.
3. Live panel drag: v2 good except Esc failed once and a drop onto the middle of a panel floats; job making v3.
   Maintainer FredApps dropped live previews in Nov (craft-libs#110 "in favour of dock seams"), so the user is asking
   in the Craft Discord #craft-apps first (video: ~/Downloads/live-panel-drag-demo.mp4). No PR before their answer.
4. Sharper text: v1 DONE (modest gain); job making v2 with egui's autohinter, preferring the storytold/egui fork
   (61 open PRs vs pdfcraft 1686 / craft-libs 1556) where it's as clean.
5. Window shadow: waiting on storytold/winit#74 and storytold/egui#129; `claude/frame-corners-pr` ready.
6. craft-libs#9981: all review findings fixed and resolved; waiting on a human reviewer.

## Cloud jobs

- Environment "PdfCraft": both forks attached; setup script installs the CI build packages, Rust stable with
  clippy/rustfmt, Xvfb/xdotool/imagemagick/weston, craft-fonts at b076417 in /opt/craft-fonts
  (`CRAFT_FONTS_DIR`), upstream craft-libs in /opt/craft-libs. Network: package managers, GitHub, Rust installer.
- Jobs report on the orphan branch `claude/status` (rules in `status/README.md` there): one
  `status/<job>.txt` each, STATUS/HEAD/QUESTION/NOTE header, rebase and retry, never force-push, nothing personal.
  A watcher on the PC wakes the manager only on DONE, BLOCKED or a QUESTION.
- Cloud jobs can't message the manager, and they treat the manager's later messages as a stranger's and wait for
  the user's OK. So every brief carries all rules up front, says manager messages are follow-ups within scope,
  and says to set `QUESTION: a manager message needs the user's OK` before waiting.
- Test builds from jobs go on their own orphan branch `claude/test-build-<job>` (the tar.xz only).
- `local-craft-libs.toml` (this branch): cargo `--config` patch that builds PdfCraft against `../craft-libs`
  (saved from the deleted `claude/frame-shadow-test`; its patch source URL may need changing to the pinned one).

## Open work (as of 2026-12-19)

| What | Where | Waiting on |
|---|---|---|
| Titled dock header drags the group from its empty space | storytold/craft-libs#9729 (addition-official/craft-libs `claude/titled-header-drag`) | a human reviewer |
| A squeezed titled header drops the host's items before they cover Close | addition-official/craft-libs `claude/header-expand-gives-way` (commit "a narrow titled header drops the host's items...", the earlier port commit of #4528 is NOT needed) | storytold/craft-libs#4528 (mocenigo's) merging; then rebase on main, drop the port commit, open PR |
| Bookmark goes to the page the page counter shows (also ignores a selection left on another page) | storytold/pdfcraft#10515 from addition-official/pdfcraft `claude/bookmark-current-page` (now 720cb0ef5: added CodeRabbit's on-screen check) | reply to CodeRabbit posted 2026-12-19; 2 workflows wait for a maintainer's approval; a human reviewer |
| Tools panel least width = the All tools list's own width (names and pin never cut) | addition-official/pdfcraft `claude/tools-min-width` | user testing v3 |
| Tools panel snap to close (fade + "Let go to close the panel" 49pt past least width, release/click closes, back out 8pt cancels, cancelled press clears) | addition-official/craft-libs `claude/dock-drag-closes` (fc0604f1e, rebased on upstream main 5229d7074 on 2026-12-19; 392 docking tests, clippy, fmt pass). PR text: `pr-dock-drag-closes.md`; prefilled link: `pr-dock-drag-closes-link.txt` | storytold/craft-libs#9981 opened 2026-12-19; a human reviewer. Later: PdfCraft rev bump PR, then PdfCraft PR: Tools `.drag_closes(true)` + min width (claude/tools-min-width; its test must stop short of the snap distance or assert the close) |
| Window shadow + rounded corners, per window | craft-libs `claude/frame-corners-pr` (ready; TEMP pin commit last); egui test branch `claude/window-corner-radius-on-next` | storytold/winit#74 and storytold/egui#129 merging; the user tested it (fine) |
| Comment drag shows only one copy | storytold/pdfcraft#9534 (claimed 2026-12-19); cloud job `comment-drag`, branch `claude/comment-drag-one-copy`; #8182 fixes Fill & Sign only, #1987 did pen strokes | v2 from the job (v1 failed the user's test) |
| Dragged dock panel follows the mouse (live layout preview while held; off by default) | job `live-panel-drag`, craft-libs `claude/live-panel-drag`; mockup ~/Downloads/pdfcraft-mockups/panel-drag-v2.html | the job |
| Blurry/soft UI text (lost #76 settings) | job `sharp-ui-text`, branch `claude/sharp-ui-text` | the job |
| Drawing tools hand back to Select after one shape | `claude/tool-back-to-select` (done, user tested OK) | open PR with/after #9534 |

Deleted fork branches (2026-12-19, checked first: nothing unique still needed, no PR used them): pdfcraft
`claude/brave-gauss-szay46`, `claude/frame-shadow-test`; craft-libs `claude/integrated-frame-shadow-pdfcraft`,
`claude/panel-snap-close-test` (an earlier copy of `claude/dock-drag-closes-on-pdfcraft-pin`).

Done or dropped: ghost X in Organize pages and the open-hand cursor (fixed upstream); page.organize tooltip
(fixed upstream #8103); Esc not leaving a draw tool (focus, not pursued).

## Test builds

- Snap-to-close for test builds only: craft-libs `claude/dock-drag-closes-on-pdfcraft-pin` (af6d3ec83c) is
  `claude/dock-drag-closes` moved onto PdfCraft's pinned craft-libs `3d597d2`. Never a PR.
- Test build v5 = PdfCraft `claude/tools-min-width` + the bookmark fix (`claude/bookmark-current-page`) + that
  craft-libs branch, with Tools opted in in `side_panels.rs`: split the `Tools | Toolbar` arm and give Tools
  `Permissions::ALL.collapses(false).shares_column(false).drag_closes(true)`.
- PdfCraft test builds: a git worktree of the PdfCraft branch, craft-libs patched with a cargo `--config` patch
  file mapping every craft-libs crate at PdfCraft's pinned rev to a local copy. Build with
  `CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_OPT_LEVEL=1 cargo build -p pdfcraft`, strip, tar.xz with a README.
- Check in a real window: `Xvfb :77` + `xdotool` + `import`. Run the app with
  `HTTPS_PROXY=http://127.0.0.1:9` so the updater can't reach anything: a click on the update dialog's
  "Update and Restart" once replaced a test binary with the real release. Dismiss the GPU toast. Keyboard needs
  `xdotool windowfocus` then `key --window`. Test the **packaged** binary, not only the build output.
- Mockups: plain HTML files, tested with Playwright before sending.
- Wayland checks here: `apt-get install weston`, run `weston --backend=x11-backend.so` inside Xvfb, then the app with
  `WAYLAND_DISPLAY` set and `DISPLAY` unset; screenshot Xvfb.

## Daily check

A cloud routine, "PdfCraft daily PR check", runs every morning (also with the PC off). Each run is a new cloud
session: it reads this file's Open work table, checks those PRs plus any other open addition-official PR through the
public GitHub API, and reports only what changed in the last 24 hours. Never pushes or posts. The old "Daily check of
open PRs" is turned off, not deleted.

## Privacy

Nothing personal on GitHub: no hardware, OS version, time zone, names, Discord, session or task IDs, claude.ai links
or local paths, in PRs, comments, commits or this branch.
