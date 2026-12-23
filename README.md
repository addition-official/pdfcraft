# frame_shadow test build (not for release)

A Linux x86-64 build of craft-window's `frame_shadow` example, for checking the shadow band on a real compositor:
resize, maximize/restore and tile/untile with the band enabled, and whether the surface, the window geometry and the
size limits agree. Needs glibc 2.35 or newer and a Wayland session.

```
sha256  f417d4655a017102e220cc6606464273a5e028771d29dc3bf2f6c0af8fdd609d  frame_shadow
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
- `FRAME_SHADOW_LIMITS=1` (test build only): the main window gets a min inner size of 452x352 and a max of 952x752,
  band included, so with the band in effect the compositor should get min 400x300 and max 900x700 (the
  `size limits:` log lines), and min 452x352 / max 952x752 while maximized or tiled.
- `FRAME_SHADOW_NO_BAND=1` (test build only, a control): no band is attached; a press in the window's bottom-right
  24 px corner starts a resize instead, so a compositor's handling of the limits can be compared without the band.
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
- Test-only changes to the example: `test-build-example.patch` (the two switches above), not in any PR.
- `cargo build --release -p craft-window --features shadow --example frame_shadow`, stable Rust 1.100.1, debug info
  stripped.

Changes since the first build (332010c): half and quarter tiles drop the band (winit 30358ee); the log shows the raw
tiled edges; every drag of a window's title bar moves it (the example now hands the kept release back to egui, so
drags no longer alternate).

Size limits (this build): the values sent are right in every state, with wgpu and glow: min 400x300 / max 900x700
while floating, 452x352 / 952x752 while maximized, 400x300 / 900x700 again after restore. Neither weston 13 nor labwc
0.7.1 (both nested, software rendering) enforces them: an interactive resize went down to about 100x71 and up to the
screen edge, and maximize filled the output past the 900x700 maximum, and the no-band control behaves the same, so
those runs cannot show the window stopping at the limits. KWin has to show that.

Checked before upload in weston 13 (nested, software rendering): with both renderers the band attaches, maximize
gives inset 0 and a square window, restore brings the inset and shadow back, and resizing from the band gives
configures whose suggested size plus 2 x 26 is the new surface; four title-bar drags in a row each move the window. Weston has no tiling, so tile/untile was not checked.
