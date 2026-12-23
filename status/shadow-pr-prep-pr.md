Title: craft-window, craft-ui: a shadow and rounded corners around app-drawn windows on Wayland

On Linux Wayland, a Craft app that draws its own title bar now gets the theme's window shadow, rounded corners and outline, like the windows around it.

Depends on storytold/winit#74 and storytold/egui#129 (the TEMP commit pins their review heads until they merge).

### What users saw

On KDE Plasma, Cinnamon and other Wayland desktops, a Craft app with its own title bar (`Frame::Integrated`, PdfCraft's default) was a flat rectangle with square corners and a hard edge, with no shadow, next to windows the compositor decorates. On a dark desktop the window's edge was hard to see.

### Cause

A Wayland compositor draws a shadow only around windows it decorates. A window without decorations gets none, and nothing rounded its corners: winit had no way to keep a strip around the window for a shadow, and egui's renderers always fill the whole surface.

### What changed

- `craft_window::shadow` (feature `shadow`): `FrameShadow` asks winit for a band around the window that the compositor treats as shadow, not window (`WindowExtWayland::set_client_inset`, storytold/winit#74), so snapping, tiling and maximizing still go by the visible edge. The UI is laid out inside the band, and the renderer is handed the window's frame (`ViewportCommand::WindowFrame`, storytold/egui#129): it rounds the corners and draws the shadow behind the window. egui paints the app's background under the UI and the outline over it. A press in the band resizes the window. A maximized, fullscreen or tiled window has no band: square, no shadow. `band_for` sizes the band to hold a shadow.
- Each window keeps its own: the frame last handed over is kept per attach, so one window's frame never hides another's change, and a window closed and opened again gets its frame again.
- `craft_ui::embed::attach_frame_shadow` (root window) and `attach_window_shadow` (any other window, from eframe's `ViewportHooks::window_attached`), feature `frame-shadow` (`craft`: `ui-frame-shadow`, `window-shadow`). They use the theme's floating-window shadow, corner radius and edge (new `style::app_window_surface`, theme tokens only). An egui plugin lays each window out and draws its frame in that window's own passes, follows a theme change, and forgets a closed window's shadow.
- A `frame_shadow` example in craft-window with two windows.
- CHANGELOG "Unreleased" entry.

Why this wide: the band needs winit, the corners and the shadow behind them need the renderer (painting the shadow in egui and clipping the corners afterwards wiped the shadow under the corners), and the theme lives in craft-ui. Nothing changes for an app that doesn't call the new functions, and nothing changes on X11, Windows, macOS or the web.

### How an app turns it on

Only on Wayland with its own title bar:

1. Make the window transparent: `craft_window::shadow::transparent(viewport_builder)`.
2. Once the window exists: `embed::attach_frame_shadow(ctx, cc.winit_window())` for the root window, or `embed::attach_window_shadow(ctx, viewport, window)` from `ViewportHooks::window_attached` for each other window.
3. Return a fully transparent `App::clear_color` while a shadow is attached (eframe's default clear colour is partly transparent and would show through).

### TEMP commit

The last commit, "TEMP, not for merging", pins winit to 30358ee (the review head of storytold/winit#74) and egui to 4296dac on addition-official/egui, a test-only merge of storytold/egui#129's review head (99adc1f) onto storytold/egui `next` at 600b52a, the egui this main pins. #129's head alone is older than main's egui and lacks `ViewportBuilder::with_owner`, which craft-ui-contract uses. `craft::egui_fork` names the same revisions. Once both PRs merge, this commit is dropped and the pins move to the merged revisions.

### Tests

- `shadow::tests::the_band_holds_the_whole_shadow`: the band is at least half the blur plus spread and offset, and at least 1 px with no shadow.
- `shadow::tests::the_ui_sits_inside_the_band_and_fills_the_window_without_one`: the UI is inside the band, fills the window with no band, and a window smaller than its band keeps its whole surface.
- `shadow::tests::a_press_in_the_band_resizes_from_the_nearest_edge_or_corner`: inside the window and past the band are not resize areas; each edge and corner maps to its direction.
- `shadow::tests::each_window_keeps_its_own_frame`: two windows with different bands each get their own frame, and one window's frame doesn't hide the other's.
- `shadow::tests::a_window_opened_again_is_handed_its_frame_again`: a reopened window gets its rounded corners and shadow again.

### Verification

Ran in a Linux container with stable Rust 1.100.1, on this branch with the TEMP pins:

- `cargo fmt --check`: passed.
- `cargo clippy -D warnings`: passed for craft-window (`--features shadow --all-targets`), craft-ui-shell (`--features frame-shadow`), craft-ui-contract, craft-ui (`--features frame-shadow`) and craft (`--features ui-frame-shadow,window-shadow`).
- `cargo test -p craft-window --features shadow`: 69 + 1 passed (2 ignored, as on main), including the five tests above.
- `cargo test -p craft-ui-shell --features frame-shadow`: 305 passed.
- `cargo test -p craft egui_fork`: 4 passed (the pins and `craft::egui_fork` agree).
- `cargo test -p craft-ui-contract`: `body::nesting::sixteen_nested_containers_show_on_a_440_kib_stack_on_linux` overflows its stack and aborts the run, on unchanged main (f8b8b07) too, in the same place. With that one test skipped, this branch and main give the same results: 1609, 40, 6 and 1 passed, 0 failed.
- `cargo build -p craft-window --features shadow --example frame_shadow`: passed.
- The example in a real Wayland session (weston 13, nested in Xvfb, wgpu on a software Vulkan driver): the band attaches to each window ("shadow band attached"), the corners are rounded with the shadow behind them, maximized is square without a shadow and restoring brings the shadow back, and a second window gets its own shadow and corners over the first. Screenshots below.
- Before the rebase onto current main, the example was also checked on KDE Plasma 6 (Wayland) with both renderers (wgpu and glow): rounded corners with the shadow following them, maximized square without a shadow.

Not run: the glow renderer in weston (wgpu only there), fractional scaling, other compositors (GNOME, Sway), and an app build; PdfCraft and WordCraft turn this on in their own PRs after this merges. `cargo xtask` checks were not run.

### Accessibility

No new controls, text or focus stops. The band around the window is a pointer target for resizing; resizing by keyboard stays with the desktop's own shortcuts, unchanged. The outline gives the window an edge that doesn't depend on the shadow's contrast.

### Screenshots

SCREENSHOTS: attach status/shadow-pr-prep/floating.png, corner-top-left-zoom.png, corner-bottom-right-zoom.png, maximized.png, two-windows.png, two-windows-corner-zoom.png (upload them into the PR description; they are not committed to craft-libs).

🤖 Generated with [Claude Code](https://claude.com/claude-code)
