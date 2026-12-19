# Title

comments: a dragged comment shows once, where it goes (#9534)

# Body

A comment being dragged or resized now shows in one place only, where it is going, also on a heavy page that takes seconds to draw again.

Fixes #9534.

**What users saw.** While a rectangle, oval, line, text box, note or other comment was dragged, it showed twice: the moved copy under the pointer and, in the page picture, the original where it was. After the drop the original stayed until the page was drawn again, which takes seconds on a heavy plan. A corner resize showed the old full-size comment under the new frame.

**Cause.** The comment is drawn where it goes from a layer of its own (`Document::comment_layer`) laid over the page raster, and that raster still has the comment where it was until the page is drawn again with the edit. Rendering the whole page without the comment at every drag would cost a whole page's render on a heavy plan, so nothing covered the original.

**What changed.**

- `Document::page_without_comment` (engine): a renderer of the displayed page with only that comment hidden, through the existing `RenderConfig::annotations` override. Nothing is copied or written out.
- `pdfcraft_render::annotation_object`: the comment's object number as the renderer reads the displayed bytes, checked against its subtype and `/Rect`. A repaired file's objects can be numbered differently by the editing copy, which would hide the wrong comment.
- `canvas/comment_cover.rs` (new): only the comment's box is rendered from that renderer, as one tile on the page raster's own pixel grid (texel for texel, as the page view lays its raster), and laid over the old place from the press until the page raster is of the edit. The tile is asked for when a comment is selected, so it is usually ready before a drag starts. A small box renders about 10 times faster than the whole page here.
- `signature_drag.rs`: the moved copy waits until the old place is covered, so it never shows twice; a resize (a corner or edge handle) now also draws the comment's own layer, stretched to the box as stamps already are.
- Reshaping a line or polygon by a point: the old place is covered and the comments overlay draws the comment from its points until the page is drawn again.
- `parity/acrobat-features.toml`: `comment.move-preview` notes and evidence updated (they said the page keeps showing the original, and that resizing showed the frame only).

Stamps keep their own whole-page layers, which already hid the original. A comment written inline in `/Annots` (no object of its own) can't be hidden and behaves as before. When several comments are moved together only the first is drawn where it goes, as before. This also covers Fill & Sign text (Typewriter), which #8182 handles on its own; the two overlap in `signature_drag.rs` (`prepare_move`, `committed`) and would need a merge if both land.

**Tests.**

- `comments::a_dragged_comment_shows_once_until_its_page_is_drawn_again` (new): rectangle, oval, line, text box and note on a page whose renders are held back, as a slow page holds them. Mid-drag, the comment has ink where it goes and none where it was; after release, every frame until the page is drawn again shows the same; then the drawn page has it where it went only.
- `comments::a_resized_or_reshaped_comment_shows_once_until_its_page_is_drawn_again` (new): a rectangle and an ink corner-resized smaller, and a line's end moved: nothing left where the comment no longer is, mid-drag and after release before the page is drawn again.
- `comments::a_moved_comment_is_drawn_where_it_goes_before_release` and `comments::an_upright_comment_on_a_turned_page_is_drawn_where_it_goes_before_release` (changed): both asserted the bug ("the page still shows it where it was"); they now assert the opposite. Their fixture is a repaired file, which caught the object-number mismatch above; the second also covers a NoRotate comment on a `/Rotate 90` page.

All four fail on `main` and pass with this change; no other test's result changes. Ink is in the resize test, not the move test: the comments tool has no ink strokes to grab (see the PLAN note in `bridge.rs`), so ink is not dragged to a new place by pressing on it, on `main` either.

**Verification.**

- Ran, all passing: `cargo fmt --check`; `cargo clippy -p pdfcraft-render -p pdfcraft-engine -p pdfcraft-ui-egui -- -D warnings`; `cargo test -p pdfcraft-render` and `-p pdfcraft-engine` (all suites); `cargo test -p pdfcraft-ui-egui` (unit tests and every integration suite; the one failure of the first run, the turned-page test above, was then changed and passes); `cargo xtask parity`; `cargo xtask layers`.
- In the app (debug build at opt-level 1, virtual display, software rendering), on a one-page PDF of 150,000 vector paths that takes about 3.7 s to render at 150 dpi: dragged a filled rectangle and a text box, and resized the rectangle by a corner. On `main` each showed twice mid-drag and right after release; with this change once, where it goes. The covered spot matched the page drawn again afterwards to within 28 of 13,000 pixels, none differing by more than 6%.
- Not run: `cargo xtask ci`, `cargo xtask wasm`, other crates' tests, other platforms, a real GPU, HiDPI screens.

## Accessibility

No new controls, keys, focus moves or text: the change only paints the page under a comment while it is dragged, and nothing is added to the accessibility tree. No screen-reader check was needed or done.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
