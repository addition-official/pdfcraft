# PdfCraft personal build

This branch (`personal/pdfcraft-2` on addition-official/pdfcraft) is personal build 2 of PdfCraft: a recent upstream
main plus features and fixes that are not in a release yet. It is not meant for storytold/pdfcraft. Personal build 1
stays as it was on `personal/pdfcraft`. Every push to a `personal/*` branch also builds a Linux AppImage and tarball
on GitHub Actions (Actions, "Personal build", the run's Artifacts). The tested package is `pdfcraft-personal-2.tar.xz`
on `claude/test-build-personal-2`. About shows the version with "(personal.2)".

## What is in it

Base: storytold/pdfcraft main at **`49dcfc2a199c`**, the commit of the 2026-12-23 nightly. Its version number still says
0.23.1, but it is newer than release 0.23.2: main took the release's fixes in its "Port release fixes to main" merges.

### From build 1

None of these was in the base yet.

| Feature | From branch | How it got here |
|---|---|---|
| A new bookmark goes to the page the page box shows | pdfcraft `claude/bookmark-current-page` (`720cb0ef5`) | merged, no conflict |
| The Tools panel never gets narrower than its tool list | pdfcraft `claude/tools-min-width` (`7f1c8586b`) | merged; main now has its own rule that narrows panels in a small window, so the two are combined (below) |
| The Tools panel closes when its edge is dragged far past that | craft-libs `claude/dock-drag-closes` (`458077217`) and `claude/dock-drag-closes-on-pdfcraft-pin` (`af6d3ec83`); the switch is build 1's `1728c2f72` | the ready-made port of the first commit, then the six review fixes |
| A titled panel header drags its panel from its empty room | craft-libs `claude/titled-header-drag` (`b229ceeb0`) | picked, small conflicts |
| Window shadow and rounded corners (Wayland, PdfCraft's own title bar) | craft-libs `claude/frame-corners-pr` (3 commits up to `7d895f3da`), egui `claude/window-corner-radius` (`99adc1ff`), winit `claude/wayland-client-inset` (`7f976c6a`); the switch is build 1's `8c043ef00` | picked onto the revisions the base pins. Newer than build 1: no shadow band on a window tiled to a half or a quarter of the screen, and a click without moving the mouse lands right after the band comes or goes |

### The six fixes

Merged in this order, each at the newest commit of its branch.

| Fix | Branch | Commit |
|---|---|---|
| 1. A dragged comment shows once | `claude/comment-drag-one-copy` | `87491c077` |
| 2. Drawing tools go back to Select after one shape unless pinned | `claude/tool-back-to-select` | `b5fe0c338` |
| 3. A press where the resize cursor shows resizes | `claude/comment-handle-press` (does not contain fix 1) | `4af9ffae3` |
| 4. Settings survive a kill or a logout | `claude/settings-saved` | `6c217f6c3` |
| 5. Typed note and text box text is kept | `claude/note-text-kept` | `900c22ff9` |
| 6. The window is laid out once a frame | `claude/no-double-layout` | `8296b31cd` |

### Only in this branch

Things that only come up with all of it together:

- **Merge of fixes 1 to 3** in `tools/comments/tool.rs`: as in `claude/test-combined-3`. The press gets fix 3's offset
  first, then fix 2 decides whether a drawing tool takes hold of a comment. The cursor of a drag in flight comes first,
  then that of a comment about to be taken hold of, then the one within the reach.
- **Fix 1 with fix 5** (`canvas/comment_cover.rs`, `only_adds`): letting go of a dragged comment also posts a note or text
  box card that was left open. That posted card ended the drag's preview, so the comment jumped back to its old place
  until the page was drawn again. An edit that only adds a comment now leaves the previews alone. The same happened when
  a shape was drawn right after another one was moved. Tests: `a_comment_dropped_while_a_typed_card_is_open_stays_where_it_went`,
  `a_moved_comment_stays_where_it_went_when_another_is_added`.
- **Fix 1 with fix 2** (`tools/comments/state.rs` `drawings_after`, `overlay.rs`, `CommentCover::shows`): a shape just drawn
  is painted from its points until its page is drawn with it. Since the tool hands back to Select, it can be dragged at
  once, and on a heavy page it then showed twice. Its drag preview now takes over. Moving another comment meanwhile also
  no longer takes the new shape off the screen. Tests: `a_shape_dragged_right_after_it_is_drawn_shows_once`,
  `a_shape_just_drawn_stays_while_another_comment_is_moved`.
- **Least width with main's small-window rule** (`panels/side_panels.rs`, `panel_limits`): Tools keeps the width of its
  list, unless the window is too narrow for the open panels and the page; then main's rule narrows it.
  Main's new test `a_wide_window_keeps_the_saved_narrow_tools_width` asked for the opposite (a saved 53 pt panel stays 53 pt),
  so here it is `a_wide_window_shows_the_tool_list_whole_over_a_narrower_saved_width`. This is the one upstream test whose
  expectation was changed.
- The test of the least width also checks that the panel closes when its edge is let go far past it. In build 1 it was a
  known failure.

PdfCraft's own switches: the Tools panel has `Permissions::ALL.collapses(false).shares_column(false).drag_closes(true)`.
The shadow is only on Wayland with PdfCraft's own title bar; `PDFCRAFT_FRAME_SHADOW=0` turns it off.

## Updates

The build is compiled with `PDFCRAFT_BUILD_LABEL=personal.2`, as build 1 was with `personal`. PdfCraft's updater can't
read the version "0.23.1 (personal.2)" as a release number (test: `a_labelled_build_is_never_offered_a_release`), so it
never offers an update, neither at start nor from
Help, Check for updates, and so never replaces this build with an official release. A build **without** the label would
offer the official release, and one click would replace it. Always set the label.

## The branches it uses

| Repo (addition-official fork) | Branch | Made of |
|---|---|---|
| craft-libs | `personal/pdfcraft-2` | storytold/craft-libs `3d597d241` (the base's pin) + titled header drag + dock drag closes (7 commits) + the shadow (3 commits) + the egui and winit pins + one commit with what the ports need at this older base |
| egui | `personal/pdfcraft-2` | storytold/egui `c4550042` (the base's pin) + `WindowFrame` (egui#129, 3 commits) |
| winit | `personal/pdfcraft-2` | storytold/winit `3fd7ae64` (the base's pin) + client inset (winit#74, 5 commits) |
| pdfcraft | `personal/pdfcraft-2` | the base + the merges above + the switches + the pins + the workflow + this file |

Every craft-libs, egui and winit `rev` in `Cargo.toml` (and in the few crate `Cargo.toml` files that name craft-libs)
points at the newest commit of those branches. `craft-nightly` keeps its own storytold pin, as in the base.

How the ports differ from the original branches: this craft-libs has no widened hit area on a dock column's edge and no
scrolling dock columns, so the edge's click sense and the snap are set on the plain ones. This egui has no frame skipping
for extra windows, so the review fix "frame in `LastPaint`" has nothing to attach to; the repaint when the frame changes
is kept. CHANGELOG entries were not carried over.

## Known limits

- Text in a note card that is still open is lost when the program is killed or crashes; every other way out keeps it.
- On labwc 0.7.1, a window whose size plus the shadow is exactly the screen's size comes back 52 px bigger after it is
  maximized and restored twice: labwc sends the wrong size then. Any other size is fine, and weston is fine at all sizes.
- The package needs glibc 2.39 or newer, as build 1's did.

## Not in it (not decided)

`claude/sharp-ui-text`, `claude/personal-pinned-cursor`, `claude/live-panel-drag`.

## How to update for a newer PdfCraft

You can ask a Claude session to do this; the steps are here so it's repeatable.

1. Pick the new base (a release tag or a main commit). In its `Cargo.toml`, read the craft-libs, egui and winit `rev`s.
2. For each row above, check whether the base already has it (the PR was merged). Skip those.
3. **winit**, **egui**, **craft-libs**, in that order: make a new `personal/<name>` branch from the base's `rev` and
   cherry-pick the commits of this branch (`git log <old pin>..personal/pdfcraft-2`). In craft-libs, point the egui and
   winit patches in `Cargo.toml` and the constants in `crates/craft/src/egui_fork.rs` at the new commits.
4. **pdfcraft**: make a new branch from the base, merge the fix branches that aren't in it yet, then pick the switch
   commits, the "Only in this branch" fixes, the workflow and this file. Point every `rev` at step 3's commits and run
   `cargo metadata` once to refresh `Cargo.lock`.
5. Run the tests of craft-libs' `craft-ui-panels`, `craft-ui-patterns`, `craft-window` (`--features shadow`) and
   `craft-ui-shell` (`--features frame-shadow`), and of `pdfcraft-ui-egui`, `pdfcraft-engine`, `pdfcraft-render` and
   `pdfcraft-annot`.
6. Build with `PDFCRAFT_BUILD_LABEL=personal.<n>` and `CRAFT_FONTS_DIR` set, package it, and use the packaged copy like
   a person before handing it over.
7. Update the tables in this file.
