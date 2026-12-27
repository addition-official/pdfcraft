# Notes for the PdfCraft chat

Kept by Claude for the user's PdfCraft work, so any new chat can pick up where the last left off. This branch
(`claude/notes` on addition-official/pdfcraft) is notes only: never part of a PR. Update it whenever something
changes. Last updated: 2026-12-27.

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

## Next steps for the manager (2026-12-27)

Builds are tested in a private headless KWin session on a real GPU before the user sees them. A check only counts if it
first catches the bug on a build known to have it. Before a PR opens: a strict review with fresh eyes, the KWin tests, and
a duplicate search. One complete reply per review round. If a bot comes back a third time on the same helper code, cut
that code instead of patching it.

1. The six fixes are PRs on storytold/pdfcraft (user's OK 2026-12-24), each on its own branch:

   | PR | What | Branch |
   |---|---|---|
   | #10949 | no double layout | `claude/no-double-layout` |
   | #10950 | shape tools go back to Select; the pen stays | `claude/tool-hand-back` |
   | #10951 | settings saved while the window is idle | `claude/settings-saved` |
   | #10952 | typed note text kept (cards on the page only) | `claude/note-text-cards` |
   | #10966 | resize handles do what the pointer shows | `claude/comment-handle-press` |
   | #10967 | a dragged comment shows once (#9534) | `claude/comment-drag-one-copy` |

   All six are settled on 2026-12-24 (tested on KWin, bot reviews answered, descriptions updated) and wait for a human
   reviewer. Change them only for a loss, a leak, a crash, a step back from `main`, or when a reviewer asks.
   #10950, #10966 and #10967 touch the same comment files, and #10967 has a small conflict with `main` in `page_tools.rs`:
   merge when a reviewer asks. #10952 covers part of issue #3918.
2. Window shadow: storytold/winit#74 (4c946113) and storytold/egui#129 (20cb1ec) are APPROVED, waiting for a maintainer to
   merge. Push nothing more. Once both merge, follow status/shadow-pr-prep-finish.md.
3. Personal build 3 (`personal/pdfcraft-3` 60023251f, package on `claude/test-build-personal-3`) is done and passed the
   KWin tests on 2026-12-27. The user has it and tries it next. Not run by the manager: redaction with a typed card open
   (the job tested it, in the saved file too). CodeRabbit's last point on #10967 (two very quick moves could show the
   comment twice until the redraw) is answered: a known limit, a fix needs craft-libs to expose the stand-in's revision.
4. Live panel drag v3: Esc works. No PR before maintainers answer: live previews were dropped in craft-libs#110.
5. `claude/sharp-ui-text` v1 is done but not rechecked on a real GPU, and not in build 2.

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

## Open work (as of 2026-12-24)

| What | Where | Waiting on |
|---|---|---|
| Titled dock header drags the group from its empty space | storytold/craft-libs#9729 (addition-official/craft-libs `claude/titled-header-drag`) | a human reviewer |
| A squeezed titled header drops the host's items before they cover Close | addition-official/craft-libs `claude/header-expand-gives-way` (commit "a narrow titled header drops the host's items...", the earlier port commit of #4528 is NOT needed) | storytold/craft-libs#4528 (mocenigo's) merging; then rebase on main, drop the port commit, open PR |
| Bookmark goes to the page the page counter shows (also ignores a selection left on another page) | storytold/pdfcraft#10515 from addition-official/pdfcraft `claude/bookmark-current-page` (now 720cb0ef5: added CodeRabbit's on-screen check) | reply to CodeRabbit posted 2026-12-19; 2 workflows wait for a maintainer's approval; a human reviewer |
| Tools panel least width = the All tools list's own width (names and pin never cut) | addition-official/pdfcraft `claude/tools-min-width` | user testing v3 |
| Tools panel snap to close (fade + "Let go to close the panel" 49pt past least width, release/click closes, back out 8pt cancels, cancelled press clears) | addition-official/craft-libs `claude/dock-drag-closes` (fc0604f1e, rebased on upstream main 5229d7074 on 2026-12-19; 392 docking tests, clippy, fmt pass). PR text: `pr-dock-drag-closes.md`; prefilled link: `pr-dock-drag-closes-link.txt` | storytold/craft-libs#9981 opened 2026-12-19; a human reviewer. Later: PdfCraft rev bump PR, then PdfCraft PR: Tools `.drag_closes(true)` + min width (claude/tools-min-width; its test must stop short of the snap distance or assert the close) |
| Window shadow + rounded corners, per window | craft-libs `claude/frame-corners-pr` | storytold/winit#74 and storytold/egui#129 being merged (both approved) |
| Comment drag shows only one copy | storytold/pdfcraft#10967 (fixes #9534) | review |
| Settings survive a forced close | storytold/pdfcraft#10951 | review |
| Typed note text is never lost | storytold/pdfcraft#10952 | review |
| Resize handles do what the pointer shows | storytold/pdfcraft#10966 | review |
| No double layout work | storytold/pdfcraft#10949 | review |
| Dragged dock panel follows the mouse (live layout preview while held; off by default) | job `live-panel-drag`, craft-libs `claude/live-panel-drag`; mockup ~/Downloads/pdfcraft-mockups/panel-drag-v2.html | the job |
| Blurry/soft UI text (lost #76 settings) | `claude/sharp-ui-text` v1 done | a PR |
| Drawing tools hand back to Select after one shape | storytold/pdfcraft#10950 | review |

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
