# Blurry interface text on Linux: findings

## In plain words

PdfCraft's interface text looks soft mainly because a setting that made it sharp was lost. In October, PdfCraft told its text engine to put each letter exactly on whole screen pixels and to draw dark text slightly darker at the edges (issue #76, shipped in v0.9.0). When the interface moved to the shared Craft framework in November, the code that applied those two settings stopped being called. It is still in the source, but nothing runs it. Now letters land on quarter-pixel positions, so their upright strokes smear across two pixels, and the same letter looks different each time it appears, which reads as soft and slightly jagged. The fix is about 10-15 lines in the PdfCraft app (`crates/ui-egui`): apply those two settings again. A second, optional step in PdfCraft's copy of egui (about 30 lines) would match KDE's "slight" hinting style even more closely.

What this will not do: if KDE uses colored "subpixel" smoothing (RGB) for text, KDE apps will still look a little crisper. egui can only draw gray-smoothed text, and changing that is a large job that belongs in storytold/egui.

## Scope and method

- Code read: storytold/pdfcraft `main` at `1d3b98993` and this fork's `main` (`550f264a3`). Both have the same text code. egui is storytold/egui at `c4550042` (upstream) or `f5025284` (fork). Between those two revs nothing changed in glyph rasterizing, the atlas or text layout, only paint-chunk tessellation. craft-libs is at `3d597d24` upstream and `9888a585` in the fork.
- Measured: a debug build of the fork's `main` under Xvfb (X11, 1600x1000, 96 dpi) and under weston 13 (Wayland, x11 backend nested in Xvfb, pixman renderer, scale 1). Both runs used the Welcome page at 100%, `PDFCRAFT_SYSTEM_FONTS=0`, and the light theme, which is what the app picks with no desktop settings available.
- Harness: a small Rust program renders text through the same epaint rev (layout, atlas, tessellator) and composites it the way egui-wgpu does: linearly filtered atlas, gamma-space blending. **Its output matches the app's screenshot pixel for pixel** (0 of 1,358 pixels differ by more than 2/255 for "Organize pages" at 13 px), so harness numbers are app numbers.
- Reference: FreeType through pango-view 1.52 / cairo, with the same Inter file at 13 px, hint-metrics on, and fontconfig limited to that file.
- Metrics, computed on the coverage map (0 = background, 1 = full ink):
  - **stem_solid**: the share of thin horizontal cross-sections (vertical strokes, at most 3 px wide) whose peak reaches at least 0.9. Higher means upright strokes sit on whole pixels.
  - **stem_peak**: the mean of those peaks.
  - **xedge / yedge**: the mean pixel-to-pixel contrast across ink edges, horizontally and vertically. Higher means sharper.
  - **mass**: total ink. It shows how heavy the text looks.
- Crops are in `status/blurry-ui-text/`, scaled 4x with nearest-neighbor.

## Answers to the questions

### 1. Pipeline, hinting, fonts

- **egui/epaint 0.37.0, storytold/egui fork.** epaint depends on `skrifa 0.44`, `vello_cpu 0.2` and `harfrust 0.12` (Cargo.lock, `[[package]] epaint`). This is the Skrifa + vello_cpu + hinting pipeline from emilk/egui#7694. Glyph outlines are drawn through `skrifa::outline::DrawSettings::hinted` and filled by vello_cpu (`crates/epaint/src/text/font_face.rs:149-190`).
- **Hinting is ON.** The default is `TextOptions::font_hinting: true` (`crates/epaint/src/text/mod.rs:76-85`). PdfCraft's only tweak is for JetBrains Mono, and only on Windows (`crates/ui-egui/src/fonts.rs:31-37`). Inter ships TrueType instructions (`fpgm`, `prep`, `cvt `, `gasp` 0xFFFF:15; 1,965 of 2,937 glyphs have instructions), so skrifa's `Engine::AutoFallback` uses the TrueType interpreter.
  - The hinting target is egui's default, `Smooth { light: false, symmetric_rendering: true, preserve_linear_metrics: true }` (`font_tweak.rs:214`).
  - **Inter's instructions only move points vertically.** Switching the target to `Mono`, `light`, asymmetric, or not preserving linear metrics gives **bit-identical** output at 13 px. Hinting therefore snaps heights (baseline, x-height) but never makes an upright stroke land on a pixel.
- **Fonts.** The interface uses embedded Inter 4.001 Regular, Medium and SemiBold, plus JetBrains Mono 2.305 for monospace (`assets/fonts/`, wired up in `crates/ui-egui/src/fonts.rs:66-69`). They are full fonts, not subsets.
  - Sizes come from the theme: labels 13 px and captions 11 px (`crates/ui-egui/src/app.rs:612-613`); headings are larger and SemiBold. At 100%, 1 point = 1 pixel.
  - Inter's vertical stem at 13 px is about 1.1-1.2 px wide, so it always covers two pixel columns unless it starts on a pixel edge.

### 2. Pixel placement at 100%

- Positions are snapped correctly:
  - The galley origin is rounded to whole pixels (`tessellator.rs:2262`, `round_text_to_pixels: true`).
  - Row and glyph `y` are rounded (`text_layout.rs:1505, 1512`).
  - Each glyph's quad sits on a whole pixel `x_px` (`glyph_atlas.rs:328-334`), and atlas offsets are whole pixels (`font_face.rs:174`, `control_box().expand()`).
  - With quads 1:1 on texels, linear filtering of the atlas (`texture_atlas.rs:192`) changes nothing.
- **The problem is inside the bitmap:** with `subpixel_binning: true`, egui's default, every glyph is rasterized at a 0, 1/4, 1/2 or 3/4 pixel offset (`glyph_atlas.rs:78-130`, `font_face.rs:716-724`). A stem drawn at 1/4 or 1/2 offset becomes two half-gray columns. The same letter also gets a different bitmap depending on where it falls, which makes text look uneven ("jagged"). egui's own doc comment on the option says it makes text blurrier (`text/mod.rs:61-66`).
- **PdfCraft used to turn binning off**, in `crates/ui-egui/src/theme.rs:476-483` (#76). Shipped in v0.9.0, that code also set `Gamma(0.75)` for the light theme. On `main`, `theme::apply` (`theme.rs:438`) **has no caller**: `git grep 'theme::apply'` finds none on upstream `main` or the fork. The styling moved to craft's `RootEnv` (`app.rs:599-640`). As far as history shows, this happened with the framework merge `3bd873dab`, 2026-11-22. egui's defaults have applied ever since.

### 3. App-specific factors

- **Coverage curve (text gamma) chosen by the wrong theme.** egui keeps one curve per egui theme style: `Visuals::dark()` uses `2c-c²` (bolder) and `Visuals::light()` uses `Off`, linear coverage that is thin and gray for dark text (`style.rs:1639, 1706`; `image.rs:389-398`). PdfCraft no longer sets either curve (`theme::apply` is dead), so:
  - **Fork rev (craft-libs `9888a585`):** egui picks the style from what it believes the OS theme is, not from PdfCraft's mode. Under Xvfb or weston, where no desktop setting exists, egui falls back to Dark. The light UI is then drawn with the dark curve: the app's pixels match the harness only with `2c-c²`. That is 42% more ink than FreeType (mass 387 vs 272) and looks smudgy. On a desktop where the OS is light and PdfCraft is dark, the opposite happens: white text gets the thin `Off` curve.
  - **Upstream main (craft-libs `3d597d24`)** already includes craft-libs `362844f704` and `0b8bbaf4c8`, which sync the curve to the app's resolved mode and keep an app's own per-mode curve. So the mismatch is gone there. But light mode gets egui's plain `Off`, the thin gray look #76 fixed with `Gamma(0.75)`.
- **Scale factor:** 1.0 exactly at 100%. Auto adds only GNOME's `text-scaling-factor` (`platform/ui_scale.rs:26-31`, craft-libs `appearance/portal.rs:234`), and on KDE that is not read. My runs report `pixels_per_point` 1.0.
- **No render-to-texture, no surface mismatch:** X11 and Wayland screenshots are pixel-identical (`01-app-x11-vs-wayland.png`) and identical to the CPU harness. That rules out any scaling, extra texture pass or transparent band in the path. Caveat: under weston at scale 1. KDE's fractional-scale protocol at 100% should also give 1.0, but I could not test KDE itself here.
- **Dark-theme contrast:** with the right curve (`2c-c²`) and binning off, dark text measures as sharp as FreeType (stem_solid 0.85 vs 0.62; it is a little heavier: mass 380 vs 272). No dark-theme-specific problem beyond the curve.

### 4. Measurements ("Organize pages", Inter 13 px, 100%)

Light theme, `#222226` on white. App rows are from the real app under Xvfb, set with an env-gated local patch.

| Rendering | stem_solid | stem_peak | xedge | yedge | mass |
|---|---|---|---|---|---|
| 1. App now, no desktop theme (dark curve on light text) | 0.745 | 0.914 | 0.453 | 0.403 | 387 (heavy) |
| 2. App now, curve = light `Off` (what upstream main draws in light mode) | **0.495** | 0.822 | 0.435 | 0.372 | 306 |
| 3. = 2 + binning off | 0.678 | 0.876 | 0.457 | 0.371 | 306 |
| 4. #76 settings: binning off + `Gamma(0.75)` | 0.674 | 0.885 | 0.438 | 0.369 | 340 |
| 5. = 4 + Skrifa autohinter (egui fork experiment) | **0.797** | 0.931 | 0.446 | 0.402 | 299 |
| FreeType slight, grayscale (KDE's default hint style) | 0.607 | 0.898 | 0.462 | 0.409 | 272 |
| FreeType full (TrueType bytecode), grayscale | 0.721 | 0.875 | 0.453 | 0.372 | 308 |

Crops: `02-light-app-experiments.png` (rows 1-5 plus FreeType slight and FreeType slight RGB), `04-welcome-cards-before-after.png` (Welcome cards, rows 1/4/5), `05-freetype-references.png`.

Dark theme, harness only (`#e6e6e6` on `#1e1e1e`, `03-dark-harness-experiments.png`):

| Rendering | stem_solid | yedge | mass |
|---|---|---|---|
| Now (2c-c², binning on) | 0.755 | 0.402 | 388 |
| Now, if the curve is `Off` (OS light / app dark on the fork rev) | 0.495 | 0.373 | 307 |
| Binning off | 0.849 | 0.402 | 380 |
| Binning off + autohinter | 0.920 | 0.439 | 335 |
| FreeType slight grayscale | 0.617 | 0.410 | 272 |

Binning across scales (harness, a long mixed-text sample, light `Off` curve, stem_solid with binning on → off):

| Scale | 11 px | 13 px |
|---|---|---|
| 100% | 0.28 → 0.29 | **0.37 → 0.53** |
| 110% | 0.31 → 0.46 | 0.44 → 0.37 |
| 125% | 0.43 → 0.61 | 0.70 → 0.54 |
| 150% | 0.74 → 0.56 | 0.95 → 0.95 |
| 200% | 0.96 → 0.96 | 0.96 → 0.96 |

At 100%, turning binning off is a clear win. Between 110% and 150% the result depends on the size and goes either way, because stems are then 1.3-1.7 px wide and land wherever their outline puts them. From 175% up it makes no difference.

### 5. Experiments: what fixes it most

1. **Binning off (restoring #76): the largest single gain at 100%.** In the light theme, stem_solid goes from 0.50 to 0.68; in the dark theme, from 0.76 to 0.85. Every letter is then drawn the same way wherever it falls, which removes the uneven look. It does not change layout: advances still come from the shaper, and only the bitmap offset rounds.
2. **The right curve per theme.** `Gamma(0.75)` for light gives dark text a little more weight (mass 306 → 340) without the smear of `2c-c²` (387). Dark keeps `2c-c²`.
3. **Autohinter instead of Inter's bytecode** (`skrifa::outline::Engine::Auto`; env-gated patch in a local epaint copy, not pushed). This snaps x-height and baseline the way FreeType "slight" does. yedge goes from 0.37 to 0.40, matching FreeType slight at 0.41. Ink matches FreeType slight to within 1% in the harness (273 vs 272, light `Off` curve), and stem_solid reaches 0.80. It visibly lowers the x-height by about half a pixel at 13 px, exactly as KDE's slight style does. Choosing a hinting target makes no difference for Inter (see 1).
4. **Nearest vs linear atlas sampling:** no effect, because quads sit 1:1 on texels.
5. **Rounding glyph positions or snapping baselines:** already done by egui. There is nothing left to round.

## Root causes, ranked by impact (at 100% on Linux)

1. **Sub-pixel binning is on** because `theme::apply`, which turned it off for #76, is dead code since the framework move. This is a regression in the app.
2. **The text coverage curve is egui's default, not PdfCraft's.** On upstream `main`, light mode gets `Off` (thin, gray); on older craft-libs revs, the curve can come from the opposite theme (smudgy, or thin). This is the same dead code, plus a craft-libs bug fixed in `362844f704` and `0b8bbaf4c8`.
3. **Inter's TrueType hints are vertical-only, and vertical hinting does not match KDE's slight.** This is minor, and an egui fork option could fix it.
4. **Grayscale vs colored subpixel smoothing.** If the KDE session uses RGB subpixel smoothing, KDE text resolves vertical strokes at 1/3 pixel. egui cannot do this. This is the remaining visible difference, and it is not a defect.

## Recommended fix

**Step 1 (do this): app, storytold/pdfcraft `crates/ui-egui`, about 10-15 lines plus a test.**

- On startup (in `PdfCraftApp` creation, where `cc.egui_ctx` is available), set:
  - `ctx.all_styles_mut(|s| s.visuals.text_options.subpixel_binning = false)`;
  - `ctx.style_mut_of(egui::Theme::Light, |s| s.visuals.text_options.color_transfer_function = FontColorTransferFunction::Gamma(0.75))`;
  - leave the Dark style on egui's `2c-c²`.
- Set the curve **on each theme style**, not on the current style. craft-libs `0b8bbaf4c8` (already on upstream main) then keeps "the app's own curve" for each mode and applies it to whichever mode PdfCraft draws. The app can then draw in light mode while the OS is dark without changing curve.
- Delete the text-options lines from the dead `theme::apply`, or the whole dead function if nothing else needs it, so nobody edits code that never runs.
- This restores exactly what v0.9.0 shipped, so the behavior on Windows and macOS is the known #76 behavior.
- Optional: limit binning off to `pixels_per_point < 1.1`. The table above shows no consistent win at 110-150%. `text_options` is per style, not per viewport, so the simplest correct choice is "always off", as #76 did.

**Step 2 (optional, later): storytold/egui fork, epaint, about 30 lines.**

- Add a `FontTweak` (or `TextOptions`) choice of hinting engine: interpreter (now) or autohinter light. Pass it as `HintingOptions { engine, target }` at the two `HintingInstance` sites in `crates/epaint/src/text/font_face.rs` (lines ~151-157 and ~405-415, 470-476).
- PdfCraft (or craft-libs' `UiFonts`) opts Inter into the autohinter on Linux at low DPI.
- This is where craft-libs#7376 (it reads KDE's `XftHintStyle`/`XftAntialias`) gets its first consumer: `hintslight` → autohinter, `hintfull` → interpreter, `hintnone` → hinting off. Do it as its own egui-rev PR, per the Craft rules.

**Not recommended now:** colored subpixel (LCD) text. It needs a three-channel atlas, dual-source blending in egui-wgpu and egui_glow, and a fallback for transparent or rotated text. It is a big change in the egui fork with real risks (color fringes on screenshots, on rotated displays and with BGR panels), and only worth doing once #7376 can say whether the desktop uses it.

## Risks and collisions

- **Other platforms:** Step 1 restores v0.9.0 behavior everywhere. Windows keeps the JetBrains Mono tweak (`fonts.rs:31-37`). On macOS Retina (2x), binning on/off measures the same.
- **HiDPI / fractional scales:** no change at 175%+; mixed ±0.1 stem_solid at 110-150% (see the table). Worth one look at 125% on a real display.
- **Layout:** none. Binning only moves the bitmap inside the glyph's pixel; advances and galley sizes are unchanged (egui positions glyphs from shaper advances). Step 2 changes glyph shapes, not advances, while `preserve_linear_metrics` stays true.
- **Page text (#7491, j0ker70):** no collision. It changes the PDF page rasterizer (`crates/render`, `vendor/hayro*`). Interface `TextOptions` do not reach page rasters.
- **#1607 (draft, "interface font and text rendering options"):** it adds a "like macOS" choice by editing the same lines inside `theme::apply`, which is dead on `main`. Step 1 gives it a live place to hook into. #1607 should build on Step 1, not the other way round. Its base is from October and it vendors an old epaint, so it needs rebasing anyway.
- **craft-libs#7376 (draft, reading KDE's font settings):** complementary, with no file overlap. Step 2 would be its first consumer.
- **Snapshot tests:** any `egui_kittest` snapshot of interface text changes when binning or the curve changes. Expect to regenerate them.

## How to test

- **Unit (crates/ui-egui):**
  - Build the app context the way startup does, then assert that both theme styles have `subpixel_binning == false` and that Light has `Gamma(0.75)`. This guards the exact regression that happened: settings present in source but never applied.
  - A behavior test better fits the Craft testing rules: lay out a 13 px Inter galley with the app's text options at ppp 1. Assert that the same character drawn at two different fractional pen positions gives identical bitmaps (a relation, not exact pixels).
- **Visual:** `cargo xtask screenshots` before and after; compare stem crops as in `02-light-app-experiments.png`.
- **Manual:**
  - Linux KDE Wayland at 100% and 125%, and GNOME at 100%.
  - PdfCraft light and dark, each with the OS in light and in dark.
  - Windows at 100% (check JetBrains Mono); macOS Retina.
- **Measurement script:** the coverage metrics above (stem_solid, yedge, mass). After Step 1, the "Organize pages" crop should read about 0.67 stem_solid and about 340 mass in light mode. Today it reads 0.50 / 306 when the light curve applies, and 0.75 / 387 when the dark curve leaks in.

## Not verified

- I could not run real KDE Plasma (with its portal and fractional-scale protocol) here. Weston at scale 1 stands in for native Wayland. KDE's own text settings (whether subpixel smoothing is on) are not known for the reporting machine.
- I could not read the PR descriptions of #1607, #7491 or craft-libs#7376: this session has no GitHub API access to storytold. The notes above come from their branches' code, fetched read-only.
- Step 1 was tested through env-gated overrides of the style each frame, not as the final startup code. Step 2 was tested in a local epaint copy. Nothing was pushed except these status files.
