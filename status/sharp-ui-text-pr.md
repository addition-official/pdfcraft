# fix(ui): put interface glyphs on whole pixels again, with the light text curve

Interface text (menus, panels, dialogs, captions) is crisp again at 100 %: upright strokes land on whole pixels, and light-theme text is no longer thin and grey.

Part of #730 (it also covers PDF page text, which this PR does not touch; page-text hinting is #7491). Related reports: #350, #10099, #10387, #9487, #9495, #6317, #8820.

## What users saw

Since v0.23, menu and panel text on Linux (and elsewhere at 100-110 % scaling) looked soft and slightly uneven next to other apps: thin letters such as l, i, t and the stems of n, m, r were smeared over two grey pixel columns, and the same letter looked different from one place to the next. In the light theme, text also looked thin and grey.

## Cause

#76 (v0.9.0) turned off egui's sub-pixel binning and gave the light theme a `Gamma(0.75)` text coverage curve in `theme::apply`. Since the framework merge 3bd873dab, styling comes from craft's `RootEnv` (`app.rs`, `root_env`), and `theme.rs` is not part of the module tree, so nothing applied those two settings. egui's defaults took over: each glyph is rasterized at a quarter-pixel offset, and light mode gets egui's linear `Off` curve.

## What changed

- `fonts::apply_text_rendering` (`crates/ui-egui/src/fonts.rs`) sets `subpixel_binning = false` on both egui theme styles and `Gamma(0.75)` on the light style. The dark style keeps egui's own curve (`2c - c²`).
- It runs in the app's raw-input hook (`app/frame.rs`), next to where the frame's `RootEnv` is built, before egui's fonts start the frame. It writes only while a style still bins glyphs, so it does nothing after the first frame.
- The curve follows the app's resolved mode, not the OS's. craft-libs at the pinned rev already copies the curve the app set on each mode's style to both styles each frame (`set_text_color_transfer`, craft-libs 362844f704 / 0b8bbaf4c8). The app only sets the per-mode curves.
- The dead `theme::apply` and its direction helpers (`sync_direction`, `direction_key`) are removed from `theme.rs`, together with the one test that called them. That test was not compiled either, so no running test is removed. The rest of `theme.rs` is also outside the module tree; removing it is a separate cleanup.
- Binning is off at every scale, as in #76. Measured on the real app (13 px labels, share of upright strokes that reach a solid pixel, with binning on vs off): a clear gain at 100 % and 110 % in both themes; at 125 %, 13 px light text is a little less solid (0.73 → 0.57) while 11 px captions gain (0.35 → 0.53) and dark is level; at 150 % and 175 % there is no difference. With binning off, each letter also has the same shape wherever it falls. A scale-dependent switch would rebuild the shared glyph atlas whenever windows on screens with different scales take turns, and the numbers do not justify that.
- Why in the app and not in storytold/egui's defaults: egui already exposes both settings (`TextOptions`). Changing the fork's defaults would be a permanent fork-only divergence that every Craft app inherits silently, and it would change every text snapshot. The light/dark choice is the app's, and craft-libs already keeps the curve in step with it. If more Craft apps want this, craft-libs' runtime install is the shared place. A separate storytold/egui PR adds the one missing piece, an opt-in automatic hinter per font (`FontTweak::hinting_engine`). PdfCraft can turn it on for Inter after a rev bump.
- Page (PDF) text is drawn by the page renderer and does not change. No file of #7491 is touched.

## Tests

In `crates/ui-egui/tests/it/theme.rs`. Both fail on `main` and pass with this change:

- `interface_text_sits_on_whole_pixels_with_the_curve_of_the_app_mode`: after the app's first frames, with the app in light mode on a dark desktop and the reverse, the text options egui's fonts use have binning off. The light curve weights a half-covered edge pixel more than egui's linear light curve and less than its dark curve. The dark curve weights it at least as much as egui's dark curve.
- `interface_text_stems_are_more_solid_than_with_quarter_pixel_glyphs`: 13 px interface text laid out with the app's text options has more upright strokes on a solid pixel than the same text with quarter-pixel glyph positions, in both modes.

## Verification

- `cargo fmt --check`: passes.
- `cargo clippy -p pdfcraft-ui-egui -- -D warnings`: passes.
- `cargo test -p pdfcraft-ui-egui`: passes (667 unit tests, 1878 integration tests, the doc and other test binaries).
- `cargo xtask layers` and `cargo xtask parity`: pass. No parity entry changes.
- The new tests were run once on unchanged `main`: both fail.
- The app on the Welcome page, "Organize pages" in the Tools panel (Inter 13 px, 100 %), under Xvfb (X11) and under weston 13 (Wayland, pixman). The two give the same numbers:

| | upright strokes solid | ink |
|---|---|---|
| Light, before | 0.495 | 306 |
| Light, after | 0.674 | 340 |
| Dark, before | 0.745 | 387 |
| Dark, after | 0.849 | 380 |

  Small 11 px captions in light mode: 0.24 → 0.50. Menus, the Preferences dialog, checkbox labels, captions and SemiBold headings were compared side by side in both themes. Nothing looked thinner, heavier or more uneven than before.
- Not run: a real KDE Plasma or GNOME session, Windows and macOS. On Windows and macOS this restores what v0.9.0 shipped. If KDE draws its own text with colored (subpixel) smoothing, KDE apps will still look a little crisper: egui draws grey-smoothed text only.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
