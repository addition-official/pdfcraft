# PdfCraft personal build

This branch (`personal/pdfcraft-3` on addition-official/pdfcraft) is personal build 3 of PdfCraft: a recent upstream
main plus features and fixes that are not in a release yet. It is not meant for storytold/pdfcraft. Builds 1 and 2 stay
as they were on `personal/pdfcraft` and `personal/pdfcraft-2`. Every push to a `personal/*` branch also builds a Linux
AppImage and tarball on GitHub Actions (Actions, "Personal build", the run's Artifacts). The tested package is
`pdfcraft-personal-3.tar.xz` on `claude/test-build-personal-3`. About shows the version with "(personal.3)".

## What is in it

Base: storytold/pdfcraft main at **`f38a5d825`** (2026-12-24). Its version number still says 0.23.1, but it is newer than
release 0.23.2.

### The six fixes

The final code of the six pull requests, merged in this order. Build 2 had earlier versions of them.

| Fix | Pull request | Branch | Commit |
|---|---|---|---|
| A dragged comment shows once | storytold/pdfcraft#10967 | `claude/comment-drag-one-copy` | `6eb0e3809` |
| A press where the resize cursor shows resizes | storytold/pdfcraft#10966 | `claude/comment-handle-press` | `e3715b892` |
| Drawing tools go back to Select after one shape unless pinned | storytold/pdfcraft#10950 | `claude/tool-hand-back` | `d1bd83680` |
| Settings survive a kill or a logout | storytold/pdfcraft#10951 | `claude/settings-saved` | `ae43a3291` |
| Typed note and text box text is kept | storytold/pdfcraft#10952 | `claude/note-text-cards` | `385c458c7` |
| The window is laid out once a frame | storytold/pdfcraft#10949 | `claude/no-double-layout` | `5bc5d3ef2` |

### From builds 1 and 2

None of these is in the base yet.

| Feature | From branch | How it got here |
|---|---|---|
| A new bookmark goes to the page the page box shows | pdfcraft `claude/bookmark-current-page` (`720cb0ef5`) | merged, no conflict |
| The Tools panel never gets narrower than its tool list | pdfcraft `claude/tools-min-width` (`7f1c8586b`) | merged; combined with main's rule that narrows panels in a small window, as in build 2 |
| The Tools panel closes when its edge is dragged far past that | craft-libs `claude/dock-drag-closes` (`458077217`), its port `af6d3ec83`, and the switch here | picked from build 2, no conflict |
| A titled panel header drags its panel from its empty room | craft-libs `claude/titled-header-drag` (`b229ceeb0`) | picked from build 2, no conflict |
| Window shadow and rounded corners (Wayland, PdfCraft's own title bar) | craft-libs `claude/frame-corners-pr` (3 commits up to `7d895f3da`), egui `claude/window-corner-radius` (storytold/egui#129, `20cb1ec3`), winit `claude/wayland-client-inset` (storytold/winit#74, `4c946113`), and the switch here | see below |

### Merged by hand

- `canvas/page_tools.rs`, `CommentsTool::new`: main dropped its `tool_done` argument; the calls keep main's arguments and
  both additions, the held cursor (#10967) and the reach (#10966).
- `tools/comments/tool.rs`: a press first gets #10966's offset; the cursor #10967 keeps for the drag is that of the handle
  the press takes after it. The cursor of a drag in flight comes first, then the one within the reach.
- `tools/comments/state.rs`, `drawings_after`: #10967 and #10950 each keep a just-drawn shape on screen in their own way.
  Here a drawing is only matched with a comment its tool could have made, it goes along with a move of that comment
  (#10950), a resize or reshape of it leaves it to the drag preview, and a change of another comment, a reply or a
  comment's text leaves it (#10967).
- `tools/comments/overlay.rs`: a just-drawn shape is hidden while either the drag preview (#10967) or a drag layer
  (#10950) shows it, and painted where the move takes it until then. A released change is shown from #10967's record of
  it, or from the edit that still waits, as when a card is posted first.
- `panels/side_panels.rs`: Tools keeps the width of its list, unless the window is too narrow for the open panels and the
  page; then main's rule narrows it. Main's test `a_wide_window_keeps_the_saved_narrow_tools_width` asked for the opposite
  (a saved 53 pt panel stays 53 pt), so here it is
  `a_wide_window_shows_the_tool_list_whole_over_a_narrower_saved_width`. This is the one upstream test whose expectation
  was changed.
- egui: the third round of storytold/egui#129 is picked onto the egui the base pins, which has no frame skipping for extra
  windows, so the parts about it have nothing to attach to. A window frame is taken from the pass before it is painted in
  both renderers and for every kind of window, as in the pull request.

### Only in this branch

- **Pinned shape tools and freehand drawings** (`tools/comments/tool.rs` `grab_at`, the strokes in the comment list): the
  final #10950 leaves out the early branch's rule, so it is kept here as its own commit. With a pinned shape tool, a press
  on a comment's outline moves it, or resizes it from a handle, and the pointer says so; a smaller shape can still be drawn
  inside one. A freehand drawing is pressed on by its strokes. New since build 2, from #10950: the pen and the freehand
  highlighter stay for the next stroke and do not go back to Select.
- **The two bugs of build 2 that only showed with the fixes together** (a shape thrown back when a typed card or a new
  shape is added while it settles; a shape shown twice when taken right after it is drawn) are handled by the final #10967
  and #10950 themselves; build 2's own fixes for them are gone. Their tests are kept, in `tests/it/together.rs`, with new
  ones for a change made while a typed card is open and undone twice, a shape drawn while a card is open, a shape resized
  right after it is drawn, and a redaction with a typed card open.
- The test of the Tools panel's least width also checks that the panel closes when its edge is let go far past it.
- The tests of the updater label and of the shadow setting.

PdfCraft's own switches: the Tools panel has `Permissions::ALL.collapses(false).shares_column(false).drag_closes(true)`.
The shadow is only on Wayland with PdfCraft's own title bar; `PDFCRAFT_FRAME_SHADOW=0` turns it off.

## Updates

The build is compiled with `PDFCRAFT_BUILD_LABEL=personal.3`. PdfCraft's updater can't read the version
"0.23.1 (personal.3)" as a release number (test: `a_labelled_build_is_never_offered_a_release`), so it never offers an
update, neither at start nor from Help, Check for updates, and so never replaces this build with an official release. A
build **without** the label would offer the official release, and one click would replace it. Always set the label.

## The branches it uses

| Repo (addition-official fork) | Branch | Made of |
|---|---|---|
| craft-libs | `personal/pdfcraft-3` | storytold/craft-libs `7c33613bb` (the base's pin) + build 2's commits: titled header drag, dock drag closes (7 commits), the shadow (3 commits), what the ports need at this older base, and the egui and winit pins |
| egui | `personal/pdfcraft-3` | storytold/egui `c4550042` (the base's pin) + `WindowFrame` (egui#129, 6 commits) |
| winit | `personal/pdfcraft-3` | the same commit as `personal/pdfcraft-2`, `44ceac93`: storytold/winit `3fd7ae64` (the base's pin) + client inset (winit#74) |
| pdfcraft | `personal/pdfcraft-3` | the base + the merges above + the switches + the pins + the tests below + the workflow + this file |

Every craft-libs, egui and winit `rev` in `Cargo.toml` (and in the few crate `Cargo.toml` files that name craft-libs)
points at the newest commit of those branches. `craft-nightly` keeps its own storytold pin, as in the base.
CHANGELOG entries of craft-libs were not carried over.

## Known limits

- Text in a card that is still open is lost when the program is killed or crashes; every other way out keeps it or asks.
- On labwc 0.7.1, a window whose size plus the shadow is exactly the screen's size comes back 52 px bigger after it is
  maximized and restored twice: labwc sends the wrong size then. Any other size is fine, and weston is fine at all sizes.
- A desktop that insists on its own window frame, also for an app that draws its own, turns the shadow off.
- The package needs glibc 2.39 or newer, as builds 1 and 2 did.

## Not in it (not decided)

`claude/sharp-ui-text`, `claude/personal-pinned-cursor`, `claude/live-panel-drag`.

## How to update for a newer PdfCraft

You can ask a Claude session to do this; the steps are here so it's repeatable.

1. Pick the new base (a release tag or a main commit). In its `Cargo.toml`, read the craft-libs, egui and winit `rev`s.
2. For each row above, check whether the base already has it (the PR was merged). Skip those.
3. **winit**, **egui**, **craft-libs**, in that order: make a new `personal/<name>` branch from the base's `rev` and
   cherry-pick the commits of this branch (`git log <old pin>..personal/pdfcraft-3`). In craft-libs, point the egui and
   winit patches in `Cargo.toml` and the constants in `crates/craft/src/egui_fork.rs` at the new commits.
4. **pdfcraft**: make a new branch from the base, merge the fix branches that aren't in it yet, then pick the switch
   commits, `tests/it/together.rs`, the workflow and this file. Point every `rev` at step 3's commits and run
   `cargo metadata` once to refresh `Cargo.lock`.
5. Run the tests of craft-libs' `craft-ui-panels`, `craft-ui-patterns`, `craft-window` (`--features shadow`) and
   `craft-ui-shell` (`--features frame-shadow`), and of `pdfcraft-ui-egui`, `pdfcraft-engine`, `pdfcraft-render` and
   `pdfcraft-annot`.
6. Build with `PDFCRAFT_BUILD_LABEL=personal.<n>` and `CRAFT_FONTS_DIR` set, package it, and use the packaged copy like
   a person before handing it over.
7. Update the tables in this file.
