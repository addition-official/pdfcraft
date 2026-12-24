Title: egui, eframe, egui-wgpu, egui_glow: a window that draws its own frame gets rounded corners and a shadow

A window that draws its own frame can now have rounded corners and a shadow, like the windows a compositor decorates.

Part of storytold/pdfcraft#1001. craft-libs uses this for the Craft apps' own title bar on Wayland, together with storytold/winit#74 (the band the compositor treats as shadow); that PR follows once both are merged.

**What users saw:** on KDE Plasma and other Wayland desktops, a Craft app with its own title bar is a flat rectangle with square corners and no shadow, next to windows that have both.

**Cause:** a compositor rounds and shadows only the windows it decorates. Painting the frame in egui falls short: the app's panels paint to the frame's edge, and painting only adds to pixels, so neither the corners nor the shadow under them can stay transparent once the panels are painted.

**What changed:**

- `ViewportCommand::WindowFrame(Some(WindowFrame { rect, corner_radius, shadow }))` makes the renderer finish the window's frame after its content; `None` paints the window as it is.
- Two full-screen draws at the end of the pass: a clip makes the pixels in the corners of `rect`, outside the rounded corners, transparent (anti-aliased along the arcs), then the shadow is drawn behind the window (a "destination over" blend), so it shows only where the window is transparent: around `rect` and in its corners, up to the rounded edge.
- `rect` is rounded to physical pixels the way egui rounds the content (`GuiRounding::round_to_pixels`), so at a fractional scale the straight edges between the corners stay whole, opaque pixels and the shadow meets them without a gap.
- The shadow is the one `Shadow::as_shape` gives `rect`, faded the way the tessellator feathers a blurred shape (`WindowFrame::shadow_fade`, shared by both renderers), so it matches an egui shadow.
- eframe's native integrations take a pass's own `WindowFrame` from its output before painting it, so the frame always matches the content it finishes (a window that grows or is maximized is never painted with the previous frame). They keep the last frame per viewport, as they keep `Transparent`, and hand it to the renderer: `egui_wgpu::winit::Painter::set_viewport_frame` (next to `set_viewport_transparent`) and `egui_glow::Painter::paint_window_frame`. A frame sent to another viewport is applied with the other commands and asks that window for a paint. The wgpu paint fingerprint of an immediate viewport (`LastPaint`) includes the frame, so a frame that comes, changes or goes is painted even over the same shapes.
- If glow can't build the frame's shaders, it warns once, paints no frame from then on, and frees every GL object it made.
- egui-winit ignores the command; eframe on the web ignores it. Without the command nothing changes: no pipeline or program is created.
- An app that uses it returns a fully transparent `App::clear_color` (eframe's default isn't).
- On an sRGB target, the clip scales the anti-aliased pixels along the arcs in linear color, as egui's own anti-aliased edges blend on such a target.
- `PATCHES.md`: row E61, and E48 (the paint fingerprint) mentions the frame.

**Tests:**

- `viewport::window_frame_tests`: the shadow fades where the tessellator feathers `Shadow::as_shape`'s shape; spread and offset move it; the blur stays within the shape.
- `egui_wgpu::window_frame::tests`: the frame reaches the shader in physical pixels; an unblurred shadow keeps a pixel of anti-aliasing.
- Pixel tests of the finished frame, offscreen: `a_framed_window_has_transparent_corners_and_a_shadow_and_is_square_again_without_its_frame` and `at_a_fractional_scale_the_edges_stay_opaque_and_the_shadow_meets_them`, in egui-wgpu (any adapter, a software one first; a linear and an sRGB target) and in egui_glow (`tests/window_frame.rs`, Linux, a headless EGL context). With the frame: the corners lose the content, the edges between them stay opaque, the shadow shows outside the window, the band past it stays transparent. At scale 1.25 with edges at .4 and .6 of a pixel: the outermost pixel of each edge keeps the content and the shadow starts right below. Without the frame, or with a square frame without a shadow, every pixel is the window's own. Without a GPU or software adapter (wgpu) or an EGL device (glow) they fail with a message saying so, as egui_kittest's GPU tests do; they don't skip. The fractional-scale tests fail without the rounding, and the first ones fail without the clip.
- eframe `native::wgpu_integration::tests::a_frame_that_comes_changes_or_goes_is_painted_over_the_same_shapes`: the paint fingerprint.
- eframe `native::winit_integration::window_frame_tests::a_pass_that_changes_the_frame_is_painted_with_the_new_one`: the pass's last `WindowFrame` is the one painted, `None` paints square, a pass without one keeps the frame in effect, another viewport's frame doesn't count.

**Verification:**

- `cargo fmt --all --check`; `cargo clippy --all-targets --all-features -- -D warnings` on egui, egui-winit, egui-wgpu and egui_glow; eframe clippy with `--no-default-features --features glow,wgpu,wayland,x11,default_fonts,accesskit,persistence` and with `--features x11`; wasm32 clippy of eframe (`--no-default-features --features wgpu,persistence`); `RUSTDOCFLAGS=-D warnings cargo doc --no-deps --all-features` on egui, egui-wgpu, egui_glow and eframe.
- Tests: `cargo test --all-features` for egui, egui-winit, egui-wgpu and egui_glow, and `cargo test --lib` for eframe (egui 529 passed and 1 ignored, egui-winit 162, egui-wgpu 19, egui_glow 5, eframe 71 passed and 3 ignored; all pass). The pixel tests ran on Linux with software rendering (lavapipe for wgpu, llvmpipe through EGL for glow).
- `scripts/lint.py`: no findings in this change; its 2 findings in `crates/egui/src/widgets/button.rs` are in `next` too. `typos`: clean.
- `git merge-tree` with the current `next` (3825167) is clean, and the merged tree builds (`cargo check --all-targets` of egui, egui-winit, egui-wgpu, egui_glow and eframe; eframe's 76 lib tests pass there).
- Shaders: unchanged in the review fixes; `window_frame.wgsl` was validated with naga and the GLSL with glslangValidator as GLSL 1.40, 3.30, ES 1.00 and ES 3.00 when they were written.
- No downstream match on `ViewportCommand` in storytold/craft-libs is exhaustive, so the new variant breaks none.
- craft-libs' `frame_shadow` example (an undecorated transparent window with its own title bar) in weston 13, nested with software rendering, wgpu and glow: rounded corners with the shadow behind them, square without a shadow when maximized, back on restore.
- <<< KWIN 6 RESULTS >>>
- Not tested: other desktops, macOS, Windows, the web, and MSAA or a depth attachment; the pipelines take both from `RendererOptions`, as the egui pipeline does.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
