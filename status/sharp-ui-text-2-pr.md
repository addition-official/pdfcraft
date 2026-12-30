# fix(ui): put interface glyphs on whole pixels again, with the light text curve

Interface text (menus, panels, dialogs, captions) is crisp again at 100 %: more upright strokes land on whole pixels, and light-theme text is no longer thin and grey.

Part of #730. Related reports: #10099, #10594, #10387 (the last is mostly page text, which this PR does not touch).

## Cause

#76 (v0.9.0) turned off egui's sub-pixel binning and gave the light theme a `Gamma(0.75)` text curve in `theme::apply`. Since the framework merge, `theme.rs` is not part of the module tree, so nothing applies them: egui rasterizes each glyph at a quarter-pixel offset, and light mode gets its linear curve. (`theme/tests.rs` names both options, but it belongs to the same uncompiled module and never runs.)

## What changed

- `fonts::apply_text_rendering` sets `subpixel_binning = false` on both egui theme styles and `Gamma(0.75)` on the light one. The dark style keeps egui's curve.
- It runs in the app's raw-input hook (`app/frame.rs`), before egui's fonts start the frame, and writes only while a style still bins glyphs.
- The framework already copies the curve of the mode the app resolves to both styles, so the curve follows the app's theme, not the desktop's.
- The dead `theme::apply` and its direction helpers are removed, with the one test that called them. That test did not compile either, so no running test is lost. The rest of `theme.rs` is left for a separate cleanup.

## Trade-offs

- Letters snap to whole pixels, so spacing at 100 % and 125 % is slightly less even than on `main`.
- At 125 % in the light theme, text is heavier (+10 % ink on tool names), and fewer strokes reach a solid pixel (0.43 to 0.22). Dark text at 125 % is level. Binning is off at every scale, as in #76.
- While someone types in a paragraph with Edit text, egui draws it with these options, so in the light theme it is heavier than the page until it is applied: 1.18 times the page's ink at 100 %, 1.04 on `main` (dark: 1.38, 1.33 on `main`). A fix needs a text curve per font in egui, which the pinned revision does not have.

## Tests

In `crates/ui-egui/tests/it/theme.rs`. All three fail on `main` and pass here:

- `interface_text_sits_on_whole_pixels_with_the_curve_of_the_app_mode`: the options egui's fonts use, with the app's theme opposite to the desktop's.
- `interface_text_stems_are_more_solid_than_with_quarter_pixel_glyphs`: more upright strokes reach a solid pixel than with quarter-pixel positions.
- `interface_text_options_follow_theme_and_language_changes`: the options survive theme and language changes, and an unchanged frame keeps the glyph atlas. The language step is skipped in a build without translations.

## Verification

- `cargo fmt --check`, `cargo clippy -p pdfcraft-ui-egui -- -D warnings`, `cargo xtask layers`, `cargo xtask parity`: pass.
- `cargo test -p pdfcraft-ui-egui`: passes (756 unit tests, 2008 integration tests, and the smaller test binaries), built without translations. The three new tests were also run with them embedded, language step included: pass.
- Release builds of `main` (82389a341) and this branch, side by side under Xvfb and weston, light and dark, 100 %, 125 % and 200 %, with a 3-page and a 150-page PDF: Welcome, File menu, tooltip, Preferences, Comments, Bookmarks, Page thumbnails, page box, typed search. No clipped or moved text, and the page area is pixel-identical.

Measured at 100 %, the same under Xvfb and weston:

| | upright strokes solid, `main` | here | ink, `main` | here |
|---|---|---|---|---|
| Tool names, light | 0.20 | 0.29 | 3083 | 3423 |
| Tool names, dark | 0.70 | 0.82 | 4092 | 4030 |
| Comment list, light | 0.17 | 0.43 | 5113 | 5558 |
| Comment list, dark | 0.55 | 0.64 | 6607 | 6313 |

- At 200 % the difference is barely visible.
- Theme and language switched while running and back: pixel-identical to the start. Comment list scrolled and window resized in 1 px steps: text moves by whole pixels only. Idle CPU stays at or below 0.1 %.

Not run: a real graphics card, KDE Plasma, GNOME, Windows, macOS, touchpad scrolling, the full workspace test suite.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
