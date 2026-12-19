# Notes for the PdfCraft chat

Kept by Claude for the user's PdfCraft work, so any new chat can pick up where the last left off. This branch
(`claude/notes` on addition-official/pdfcraft) is notes only: never part of a PR. Update it whenever something
changes. Last updated: 2026-12-19 (later).

Also read: the shadow handoff note,
https://github.com/addition-official/craft-libs/blob/claude/shadow-handoff/SHADOW-HANDOFF.md (window shadow and
rounded corners, the personal build plan, environment tips). This file doesn't repeat it.

## The user

- Vibe coding: not a programmer. Explain in **plain, short words**. No jargon, no made-up nicknames for things,
  no info dumps. Don't ask them technical questions they can't answer; decide and tell them.
- **American English, never em dashes.**
- Ubuntu 26.04, KDE Plasma 6, Wayland, Ryzen 7 7730U laptop, Central Time. Uses PdfCraft (ArtCraft) 0.23.2 with
  PdfCraft's own title bar.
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

## Open work (as of 2026-12-19)

| What | Where | Waiting on |
|---|---|---|
| Titled dock header drags the group from its empty space | storytold/craft-libs#9729 (addition-official/craft-libs `claude/titled-header-drag`) | a human reviewer |
| A squeezed titled header drops the host's items before they cover Close | addition-official/craft-libs `claude/header-expand-gives-way` (commit "a narrow titled header drops the host's items...", the earlier port commit of #4528 is NOT needed) | storytold/craft-libs#4528 (mocenigo's) merging; then rebase on main, drop the port commit, open PR |
| Bookmark goes to the page the page counter shows (also ignores a selection left on another page) | addition-official/pdfcraft `claude/bookmark-current-page` (95866648e + 0aa2e3501); PR text in `pr-bookmark.md` here | user tested v4: passes. PR link given to the user on 2026-12-19; they open it |
| Tools panel least width = the All tools list's own width (names and pin never cut) | addition-official/pdfcraft `claude/tools-min-width` | user testing v3 |
| Tools panel snap to close: dragging the edge 49pt past the least width fades it with "Let go to close the panel"; letting go closes, dragging back cancels; a plain click on the edge closes; a cancelled drag (Alt+Tab) clears the fade | test-build code: addition-official/craft-libs `claude/panel-snap-close-test` (on craft-libs 3d597d2, not PR quality) | user testing v3; then redo cleanly as a craft-libs PR + a PdfCraft PR |
| Window shadow + rounded corners, per window | see shadow handoff note; craft-libs `claude/frame-corners` (per-window done in d7ec90e: plugin per viewport, `attach_window_shadow`, example with a second window; checked under weston nested in Xvfb) | user testing the example on KDE; then rebase on main, squash, drop TEMP commits, open PR (after winit#74 and egui#129 merge, or ask) |
| Comment drag leaves a duplicate | storytold/pdfcraft#9534 (unclaimed); storytold/pdfcraft#8182 fixes Fill & Sign only | the user's decision |
| Chrome-style dragging of dock tabs | not started | after everything else; user asked in Discord #craft-apps |

Done or dropped: ghost X in Organize pages and the open-hand cursor (fixed upstream); page.organize tooltip
(fixed upstream #8103); Esc not leaving a draw tool (focus, not pursued).

## Test builds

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

A scheduled task fires into the PdfCraft chat at 9:42 AM Central (`CRON_TZ=America/Chicago 42 9 * * *`): checks all
open PRs (above, the shadow ones, #4528, #9776, anything new from addition-official) and reports only changes.
Never pushes or posts.
