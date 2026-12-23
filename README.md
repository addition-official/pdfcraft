# frame_shadow test build (not for release)

A Linux x86-64 build of craft-window's `frame_shadow` example, for checking the shadow band on a real compositor:
resize, maximize/restore and tile/untile with the band enabled, and whether the surface, the window geometry and the
size limits agree. Needs glibc 2.35 or newer and a Wayland session.

```
sha256  c04263a7d223c33c0f000a848f11425bc0b2b257e6cfaca6c1e5cb3068ea756e  frame_shadow
```

## Run

```bash
chmod +x frame_shadow
```

```bash
WINIT_CLIENT_INSET_LOG=1 ./frame_shadow 2>&1 | tee wgpu.log
```

```bash
WINIT_CLIENT_INSET_LOG=1 FRAME_SHADOW_GLOW=1 ./frame_shadow 2>&1 | tee glow.log
```

- Default renderer: wgpu. `FRAME_SHADOW_GLOW=1`: eframe's OpenGL (glow) renderer. The first line says which.
- `WINIT_CLIENT_INSET_LOG=1` prints, to stderr:
  - `[client-inset] configure:` on each configure: maximized, fullscreen, `tiled(all four)` (sctk's `is_tiled`, true
    only with all four edges tiled), `tiled_edges` (the raw edges the compositor sent), the size and bounds the
    compositor suggests (for the window geometry), the inset in effect and the resulting surface size.
  - `[client-inset] geometry:` each time the window geometry is set: surface size, window geometry (x, y, width x
    height) and inset. Expected: geometry = surface minus 2 x inset, at (inset, inset); inset 0 while maximized,
    fullscreen or tiled on any edge (half and quarter tiles included).
  - `[client-inset] size limits:` each time the min/max sizes are sent: what the compositor gets (without the band)
    and the window's own limits (with it).
- Drag the title bar to move, double-click it or "Maximize" to maximize/restore, drag just outside a window's edge
  (in its shadow) to resize, "Open another window" for a second window with its own shadow.

## What it is built from

- craft-libs: addition-official/craft-libs `claude/frame-corners-pr` at 1a80b22 (storytold/craft-libs main f8b8b07
  + the shadow commits + the TEMP pin commit), with winit moved to the test-log commit below.
- winit: addition-official/winit `claude/wayland-client-inset-test-log` at b24ad3a = storytold/winit#74's review
  head 30358ee (a half- or quarter-tiled window has no band) + test-only commits that add the
  `WINIT_CLIENT_INSET_LOG` logging, tiled edges included (not part of the PR).
- egui: addition-official/egui `claude/window-corner-radius-on-next` at 4296dac = storytold/egui#129's review head
  99adc1f merged onto storytold/egui `next` 600b52a (the egui craft-libs main pins).
- `cargo build --release -p craft-window --features shadow --example frame_shadow`, stable Rust 1.100.1, debug info
  stripped.

Changes since the first build (332010c): half and quarter tiles drop the band (winit 30358ee); the log shows the raw
tiled edges; every drag of a window's title bar moves it (the example now hands the kept release back to egui, so
drags no longer alternate).

Checked before upload in weston 13 (nested, software rendering): with both renderers the band attaches, maximize
gives inset 0 and a square window, restore brings the inset and shadow back, and resizing from the band gives
configures whose suggested size plus 2 x 26 is the new surface; four title-bar drags in a row each move the window. Weston has no tiling, so tile/untile was not checked.
