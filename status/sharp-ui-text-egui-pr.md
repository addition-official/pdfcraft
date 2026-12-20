# epaint: FontTweak::hinting_engine, to hint a font with the automatic hinter

Apps can make small interface text crisper on low-dpi screens by hinting a face with the automatic hinter instead of the font's own instructions.

Part of storytold/pdfcraft#730 (interface text). Needed by PdfCraft's follow-up to its sharp-interface-text PR; no other Craft app changes until it opts in.

## What users saw

At 100 % on Linux, PdfCraft's interface text (Inter, 13 px) still looks softer than KDE and GNOME apps, even with glyphs on whole pixels (binning off). Inter ships TrueType instructions that only move points vertically. They snap heights, but upright stems land wherever the outline puts them, so a 1.1 px stem covers two grey columns. FreeType's default "slight" style uses its automatic hinter instead, which snaps stems, the baseline and the x-height.

## Cause

epaint always builds its `HintingInstance` with skrifa's default engine, `Engine::AutoFallback`. That picks the font's interpreter whenever `fpgm` or `prep` exists. An app has no way to ask for skrifa's automatic hinter for such a face. emilk/egui#8262 made the hinting *target* configurable, not the engine; no open egui PR or issue covers the engine.

## What changed

- `FontTweak::hinting_engine: HintingEngine`, with `FontInstructions` (the default: skrifa's `AutoFallback`, exactly today's behaviour) and `Automatic` (skrifa's `Engine::Auto`).
- For `Automatic`, the autohinter's glyph styles are computed once when the face loads. The engine is passed with the target at every `reconfigure`, the only point where skrifa reads it.
- `font_tweak_ui` shows the new field, since it destructures every `FontTweak` field.
- `PATCHES.md`: row E45.
- It is a per-face tweak, not a `TextOptions` switch: an app opts in only its interface faces, and fonts it also uses elsewhere keep their own hinting. No default changes, so no snapshot changes.

Not in this PR: turning sub-pixel binning off and per-mode text coverage curves. egui already exposes both (`TextOptions::subpixel_binning`, `TextOptions::color_transfer_function`). Changing their defaults in the fork would be a permanent, fork-only divergence from upstream that every Craft app inherits silently, and it would change every text snapshot here and in the apps. The light/dark choice also belongs to the app and craft-libs (craft-libs already keeps the curve in step with the app's mode). PdfCraft sets both itself (storytold/pdfcraft, the sharp-interface-text PR). If other Craft apps want the same, the shared place is craft-libs' runtime install, not egui's defaults.

## Test

`text::fonts::tests::the_automatic_hinter_replaces_the_font_instructions_only_when_chosen` (epaint, `default_fonts`):
- With the default tweak, glyph rasters equal `FontInstructions`.
- `Automatic` draws differently from the font's instructions for both default faces.
- On Ubuntu Light (proportional), more of the ink is solid with `Automatic`.
- Hack's instructions are already a full hinting pass, so for monospace the test only checks that the raster changes.
- Without this change the test does not compile (no `HintingEngine`).

## Verification

- `cargo fmt --check -p epaint -p egui`: passes.
- `cargo clippy -p epaint -p egui --all-targets --features epaint/default_fonts -- -D warnings`: passes.
- `cargo test -p epaint --features default_fonts`: passes (154 unit tests, the integration and doc tests).
- In PdfCraft, with Inter opted in on a test branch that patches egui to this commit, the real app was measured and compared (share of upright strokes on a solid pixel, "Organize pages" at 13 px). At 100 %, light mode, 0.674 with binning off alone and 0.753 with the automatic hinter; dark, 0.849 and 0.918. Horizontal edges are sharper too (0.371 to 0.402 light, 0.402 to 0.439 dark). Text gets lighter (ink 340 to 299 light) and the x-height drops by about half a pixel, as in FreeType's "slight" style. Spacing is unchanged. At 125 % there is almost no difference. X11 (Xvfb) and Wayland (weston) give the same numbers. Crops: `status/sharp-ui-text/v2-*.png` on the PdfCraft fork's status branch.
- Looks, on Inter in PdfCraft: stems are crisper, but text is lighter and its x-height about half a pixel lower. Advances are unchanged, so words read as slightly loosely spaced, most visibly in dark mode and grey hint text. PdfCraft therefore keeps it off for now. The option is useful on its own (for example with a stem-darkening curve or for fonts with weaker instructions), and the default is unchanged.
- Not run: the whole egui workspace test suite and snapshot tests (no default changes; only epaint and egui were built and tested). Not tried on Windows or macOS.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
