# PdfCraft personal build

This branch (`personal/pdfcraft` on addition-official/pdfcraft) is a personal build of PdfCraft: the newest
PdfCraft release plus fixes that were tested and approved but are not in a release yet. It is not meant for
storytold/pdfcraft. Every push to it builds a Linux AppImage and tarball on GitHub Actions (Actions, "Personal
build", the run's Artifacts). About shows the version with "(personal)".

## What is in it

Base: PdfCraft release **v0.23.2** (tag `v0.23.2`, commit `1955e56`).

| Fix | From branch | Commits there | Notes |
|---|---|---|---|
| A new bookmark goes to the page the page box shows | pdfcraft `claude/bookmark-current-page` | `95866648e`, `0aa2e3501`, `720cb0ef5` | applied cleanly |
| The Tools panel never gets narrower than its tool list | pdfcraft `claude/tools-min-width` | `7f1c8586b` | one conflict: v0.23.2 builds the panel's command once (`command`), kept that; its test file left out a test for a newer feature |
| Drawing tools hand back to Select after one shape (unless pinned) | pdfcraft `claude/tool-back-to-select` | `a49001d50`, `c0f410a2a`, `b5fe0c338` | conflicts only where newer code sits next to it (a form refresh, newer tests, a note about Add text); those newer parts are left out |
| A dock column dragged far past its least width closes | craft-libs `claude/dock-drag-closes` | `fc0604f1e4` .. `4580772176` (7 commits) | hand-ported, see below |
| A titled dock header drags its group from its empty room | craft-libs `claude/titled-header-drag` (craft-libs#9729) | `b229ceeb08` | small conflicts, resolved |
| Window shadow and rounded corners (Wayland, PdfCraft's own title bar) | craft-libs `claude/frame-corners-pr`, egui `claude/window-corner-radius`, winit `claude/wayland-client-inset` | craft-libs `d9c1c3a668`, `2696185098`; egui `d28d61b`, `c75beb3`; winit `08cb1e5`, `294de74` | ported onto the egui and winit v0.23.2 uses |

PdfCraft's own switches for them (commits on this branch):

- Tools panel: `Permissions::ALL.collapses(false).shares_column(false).drag_closes(true)`; the toolbar keeps
  its old permissions (`crates/ui-egui/src/panels/side_panels.rs`).
- Shadow: only on Wayland with PdfCraft's own title bar, the window is made transparent
  (`apps/pdfcraft/src/main.rs`, `native_options`), `craft::ui::shell::embed::attach_frame_shadow` is called once
  the window exists, and the clear colour is fully transparent while a shadow is attached
  (`crates/ui-egui/src/app.rs`). In this craft-libs version the band's input and the painting run from an egui
  plugin, so `raw_input_hook` needs nothing. `PDFCRAFT_FRAME_SHADOW=0` turns the shadow off.

## The branches it uses

| Repo (addition-official fork) | Branch | Made of |
|---|---|---|
| craft-libs | `personal/pdfcraft` | storytold/craft-libs `9888a58` (the commit v0.23.2 pins) + titled header drag + dock drag closes (hand port) + the shadow (2 commits) + a commit pointing egui and winit at the forks + test fixes |
| egui | `personal/pdfcraft` | storytold/egui `f502528` (v0.23.2's egui) + `WindowFrame` (egui#129, 2 commits) |
| winit | `personal/pdfcraft` | storytold/winit `0dfcec0` (v0.23.2's winit) + client inset (winit#74, 2 commits) |
| pdfcraft | `personal/pdfcraft` | `v0.23.2` + the 3 PdfCraft fixes + the 2 switches above + the pins + the workflow + this file |

PdfCraft pins craft-libs at `e1ae1bb` (the last commit with code changes; the tested build). The two commits after
it on `personal/pdfcraft` only fix the ported tests and formatting, so pinning the branch's newest commit changes
nothing in the app.

Every `rev` in `Cargo.toml` (and in the few crate `Cargo.toml` files that name craft-libs) points at those
branches' commits. `craft-nightly` keeps its own storytold pin, as in v0.23.2.

### How the hand ports differ from the original branches

- **Dock drag closes** (craft-libs): v0.23.2's craft-libs is older than the branch. The hint over a column about to
  close is a popup surface with text (the newer `StatusCard` doesn't exist there); `parts` can't read component
  memory there, so the "about to close" state is mirrored in egui's temp data; the edge has no widened hit area
  there, so the click sense is set on the plain edge. Behavior is the same.
- **Shadow** (egui): the egui v0.23.2 uses predates newer frame-skipping code, so the review fix "frame in
  `LastPaint`" has nothing to attach to there; the repaint request when the frame changes is kept.
- CHANGELOG entries were not carried over (personal build only).

## Known gaps in this build

- **Pinned drawing tool, hover cursor**: with the comment bar's pin on, pressing a shape's outline still grabs and
  moves it, but the pointer keeps the crosshair over it instead of the move cursor. This craft-libs version gives the
  tool no pointer position between presses. A fix is ready on branch `claude/personal-pinned-cursor` (not in this
  build; its test passes).
- **Screen-reader announcement of the hand-back** ("Back to the Select tool..."): the tool does go back to Select,
  but in this version the announcement doesn't reach the screen reader's live region. Not fixed yet.
- Ported tests that fail on this base, and why: `shape_hand_back::a_pinned_drawing_tool_grabs_the_comment_under_the_press`
  (the cursor above), `shape_hand_back::one_shape_hands_back_to_select_with_the_shape_selected` (the announcement
  above), `side_panels::the_tools_pane_never_goes_narrower_than_its_tool_list` (it drags the Tools edge far past its
  list; with "drag far to close" also in this build the panel then closes, as intended, so the test can't find it).

## Not in it yet (not approved)

Add these the same way when they're approved (see the next section). Each gets a row in the table above.

- Live panel dragging
- The comment-drag fix (storytold/pdfcraft#9534; once its v4 passes)
- Sharper text

## How to update for a new PdfCraft release

You can ask a Claude session to do this; the steps are here so it's repeatable.

1. Find the new release tag on storytold/pdfcraft (for example `v0.24.0`), and in its `Cargo.toml` the craft-libs
   `rev`, the egui `rev` and the winit `rev` it pins (in `[patch.crates-io]`).
2. **winit**: on addition-official/winit, make a new `personal/pdfcraft` from the new winit rev and cherry-pick the
   two client-inset commits (`08cb1e5`, `294de74`). If storytold/winit#74 was merged into that rev, skip this.
3. **egui**: the same on addition-official/egui with `d28d61b` and `c75beb3` (skip if storytold/egui#129 is in).
4. **craft-libs**: on addition-official/craft-libs, make `personal/pdfcraft` from the new craft-libs rev and
   cherry-pick, in order: the titled header drag, the dock drag closes commits, the two shadow commits, the test
   fixes; then point the egui/winit patches in craft-libs' `Cargo.toml` at the commits from steps 2 and 3. Skip
   any change that is already in the new rev. If a newer release has the newer craft-libs code, the original
   branches (`claude/dock-drag-closes`, `claude/frame-corners-pr`) may apply directly, without the hand port.
5. **pdfcraft**: make a new `personal/pdfcraft` from the new tag, cherry-pick the three PdfCraft fixes (or skip
   those already in the release), the two switch commits, the workflow commit and this file. Then point every
   craft-libs `rev` (all `Cargo.toml` files), the egui `rev`s and the winit `rev` at the commits from steps 2-4,
   run `cargo metadata` once to refresh `Cargo.lock`, and commit.
6. Build and check: `cargo check -p pdfcraft`, then push `personal/pdfcraft`. GitHub Actions builds it; the
   AppImage and tarball are under the run's Artifacts.
7. Update the tables in this file with the new base and commits.

Old personal branches can be kept under another name (for example `personal/pdfcraft-0.23.2`) before they are
replaced, so the last working build is easy to get back.
