# fix(ui): put interface glyphs on whole pixels again at 100 %, with the light text curve

Interface text (menus, panels, dialogs, captions) is crisp again at 100 % and 110 %: more upright strokes land on whole pixels, and light-theme text is no longer thin and grey. From 115 % up nothing changes.

Part of #730. Related reports: #10099, #10594, #10387 (the last is mostly page text, which this PR does not touch).

## Cause

#76 (v0.9.0) turned off egui's sub-pixel binning and gave the light theme a `Gamma(0.75)` text curve in `theme::apply`. Since the framework merge, `theme.rs` is not part of the module tree, so nothing applies them: egui rasterizes each glyph at a quarter-pixel offset, and light mode gets its linear curve.

## What changed

- `fonts::apply_text_rendering` turns binning off and sets `Gamma(0.75)` on the light style while the interface is drawn below 1.125 pixels per point (display scale times interface size). From there up, both are egui's defaults, as on `main`. The dark curve stays egui's.
- Why 1.125: whole pixels help up to 110 %, make no clear difference at 115 %, and from 120 % they smear the wider strokes (light, 13 px, share of strokes that reach a solid pixel, `main` to whole pixels: 100 % 0.53 to 0.80, 110 % 0.62 to 0.73, 120 % 0.64 to 0.54, 125 % 0.73 to 0.57). The value sits between the 110 % and 115 % interface sizes, so rounding tips neither over. The light curve alone at 125 % makes text about 10 % heavier, not clearly sharper, so it has the same limit.
- It runs in the app's raw-input hook (`app/frame.rs`), before egui's fonts start the frame, and writes only when the scale crosses the limit. The main window's scale decides for every window, because they share one glyph atlas that a change of options rebuilds.
- The framework already copies the curve of the mode the app resolves to both styles, so the curve follows the app's theme, not the desktop's.
- The dead `theme::apply` and its direction helpers are removed, with the one test that called them. That test did not compile either, so no running test is lost. The rest of `theme.rs` is left for a separate cleanup.

## Known limits, below 112.5 % only

- Letters snap to whole pixels, so spacing is slightly less even than on `main`.
- While someone types in a paragraph with Edit text, egui draws it with these options, so in the light theme it is heavier than the page until it is applied: 1.18 times the page's ink at 100 %, 1.04 on `main`. A fix needs a text curve per font in egui, which the pinned revision does not have.
- With a fixed interface size, the framework draws one frame at the old zoom when the display scale changes, as on `main`. The text options already fit the new size in that frame.

## Tests

In `crates/ui-egui/tests/it/theme.rs`. All five fail without the change they guard:

- `interface_text_sits_on_whole_pixels_with_the_curve_of_the_app_mode`: the options egui's fonts use, with the app's theme opposite to the desktop's.
- `interface_text_stems_are_more_solid_than_with_quarter_pixel_glyphs`: more upright strokes reach a solid pixel than with quarter-pixel positions.
- `interface_text_options_follow_theme_and_language_changes`: the options survive theme and language changes, and an unchanged frame keeps the glyph atlas. The language step is skipped in a build without translations.
- `interface_text_options_follow_the_scale_both_ways`: frame by frame across the limit, by display scale and by interface size, in both themes.
- `a_second_window_on_another_scale_leaves_the_text_options_alone`.

## Verification

- `cargo fmt --check`, `cargo clippy -p pdfcraft-ui-egui -- -D warnings`, `cargo xtask layers`, `cargo xtask parity`: pass.
- `cargo test -p pdfcraft-ui-egui`: passes (756 unit tests, 2010 integration tests, and the smaller test binaries), built without translations. The five new tests also pass with them embedded.
- Release builds of `main` (82389a341) and this branch, side by side under Xvfb and weston, light and dark, 100 %, 110 %, 125 % and 200 %, with a 3-page and a 150-page PDF, 10 screens each (Welcome, File menu, tooltip, Preferences, panels, page box, typed search). At 125 % and 200 % all 160 screens are pixel-identical to `main`. At 100 % and 110 % the measured page area is pixel-identical and the tool names are not moved or clipped.

Share of upright strokes that come within 10 % of the full text color, under Xvfb:

| | 100 %, `main` | here | 110 %, `main` | here |
|---|---|---|---|---|
| Tool names, light | 0.33 | 0.49 | 0.40 | 0.56 |
| Tool names, dark | 0.76 | 0.84 | 0.79 | 0.89 |
| Comment list, light | 0.27 | 0.52 | 0.30 | 0.61 |
| Comment list, dark | 0.57 | 0.65 | 0.62 | 0.73 |

- Interface size changed while running (100, 110, 125 and 200 %, both ways, and with a theme change): the text ends up the same as in an app started at that size. Window dragged from a 100 % to a 200 % weston screen and back: the text returns to what it was.
- Comment list scrolled and window resized in 1 px steps: text moves by whole pixels only. Idle CPU is 0.0 %, as on `main`.

Not run with this version: a real graphics card, KDE Plasma, GNOME, Windows, macOS, touchpad scrolling, a live move between two real screens of different scales, the full workspace test suite.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
