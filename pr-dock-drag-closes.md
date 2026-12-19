A dock column dragged well past its least width closes when it is let go, for apps that opt their panels in. Nothing changes for panels that don't.

No issue: asked for by a PdfCraft user on Ubuntu (KDE Plasma), who tried the behavior in test builds.

**What the user saw.** Dragging the Tools column's edge in PdfCraft toward the window edge stops at the column's least width; to get the room back the panel has to be closed with its X or a menu command. They wanted the edge itself to close it, as many apps' sidebars do, without closing it by accident while narrowing it.

**What changed.**
- New `Permissions::drag_closes` in craft-behavior (off by default, `Permissions::ALL` included), so no app changes unless it opts a panel in.
- `DockColumn::edge_snap` (`EdgeSnap::Off` by default, `Close`, `Collapse`) and `DockColumnOutput::closed_by_edge` in ui-panels. `DockArea` turns snapping on for a docked column whose panels all have `drag_closes` and all close (or all collapse to icons), and acts on the output: one `Action::close` per panel, or the column goes iconic.
- With snapping on, the column's inner edge:
  - dragged 49 points past the column's least width, keeps the column at its least width under the theme's scrim, with "Let go to close the panel" on a status card in the middle ("Let go to collapse the column to icons" for a collapsing column). The hint is announced politely and set as the edge splitter's description;
  - let go there, closes (or collapses) the column; a click on the edge does the same (pointer or assistive technology, not the keys);
  - dragged back out (8 points past the snap point, so it can't flicker), is open as before;
  - a press that ends without a release (Escape, the window losing focus, e.g. Alt+Tab while holding) clears the fade and keeps the column open. An early test build left the fade stuck here;
  - the divider keys move it as before and never close it.
- New words `dockColumn.letGoToClose` and `dockColumn.letGoToCollapse` (English only). Fade and card come from theme surfaces (`SurfaceKind::Scrim`, `StatusCard`); no colors in code.

**Tests** (`crates/ui-patterns/tests/it/docking/edge_close.rs`):
- `a_column_dragged_well_past_its_least_width_closes_on_release` (close and collapse; the hint shows and is announced; the column rests at its least width) fails with the feature off.
- `a_column_dragged_past_and_back_out_stays_open` fails with the feature off.
- `a_small_overshoot_keeps_the_column_open` (20 points) guards the snap distance: fails with it set to 10.
- `a_cancelled_press_leaves_the_column_open_and_unfaded` (focus loss and Escape) fails with the feature off, and with the stuck-fade bug put back.
- `a_click_on_the_edge_closes_an_opted_in_column` fails with the feature off.
- `a_column_not_opted_in_keeps_its_edge_as_before` guards apps that don't opt in.

**Verification.**
- `cargo fmt --check`: clean.
- `cargo clippy -p craft-behavior -p craft-ui-panels -p craft-ui-patterns --all-targets -- -D warnings`: clean (also with `--all-features`), apart from `clippy::manual_option_zip` in craft-ui-contract, which fails the same on main with clippy 1.97.
- `cargo test`: craft-ui-patterns 1180 passed, craft-ui-panels 624 + 1, craft-behavior 297 + 2.
- Design lint: the same 99 findings as main; none new.
- In the app: the change ported onto PdfCraft's pinned craft-libs, with PdfCraft's Tools panel opted in, checked on Linux (X11) and by the user on Ubuntu KDE: the fade and hint, release closes, back out cancels, Alt+Tab while holding, click on the edge, small overshoot, reopening.
- Not run: workspace-wide clippy and tests; macOS, Windows and wasm.

PdfCraft's opt-in for its Tools panel follows in its own PR after a craft-libs rev bump.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01CQbN3QTe5Zvpz2KvTRWw37
