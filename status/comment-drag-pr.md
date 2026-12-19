# Title

comments: a dragged comment shows once, where it goes (#9534)

# Body

A comment being dragged, resized or reshaped now shows in one place only, where it is going, from the press until the page is drawn again, also on a heavy page that takes seconds to draw.

Fixes #9534.

**What users saw.** While a rectangle, oval, line, text box, note or other comment was dragged, it showed twice: the moved copy under the pointer and, in the page picture, the original where it was. After the drop the original stayed until the page was drawn again, seconds on a heavy plan. Dragging a corner handle showed the old full-size comment under the new frame, and dragging a line's end showed the old line. Right after the drop, the blue frame and its handles were drawn back at the old place for a few frames.

**Cause.** The comment is drawn where it goes from a layer of its own (`Document::comment_layer`) over the page raster, and that raster still has the comment where it was until the page is drawn again with the edit. Rendering the whole page without the comment for every drag would cost a whole page's render on a heavy plan, so nothing covered the original. The selection overlay drew the comment's frame from the document, which still has the old position until the released edit is applied; on a heavy page applying it takes several frames, and the frame shown meanwhile is the old one.

**What changed.**

- `Document::page_without_comment` (engine): a renderer of the displayed page with only that comment hidden, through the existing `RenderConfig::annotations` override. Nothing is copied or written out.
- `pdfcraft_render::annotation_object`: the comment's object number as the renderer reads the displayed bytes, checked against its subtype and `/Rect`. A repaired file's objects can be numbered differently in the editing copy, which would hide the wrong comment.
- `canvas/comment_cover.rs` (new): only the comment's box is rendered from that renderer, as one tile on the page raster's own pixel grid (texel for texel, as the page view lays its raster), and laid over the old place from the press until the page raster is of the edit. A small box renders about 10 times faster than the whole page here. The tile is asked for when a comment is selected or under the pointer, so it is ready before the press in normal use. It works under every comment tool (a drawing tool stays active after drawing and resizes the selected comment by its handles). If the drag is let go before the tile is in, the cover still comes and stays; if the same comment is changed again before the page is drawn, the cover stays.
- `signature_drag.rs`: the moved copy waits until the old place is covered, during the drag and after release, so the comment can never show twice; a resize now also draws the comment's own layer, stretched to the box as stamps already are.
- Reshaping a line or polygon by a point: the old place is covered and the comments overlay draws the comment from its points until the page is drawn again.
- Comments overlay: a released move, resize or reshape is drawn as it goes until its edit is applied (`CommentView::released`), so the frame doesn't go back to the old place meanwhile.
- `parity/acrobat-features.toml`: `comment.move-preview` notes and evidence updated (they said the page keeps showing the original, and that resizing showed the frame only).

Stamps keep their own whole-page layers, which already hid the original. A comment written inline in `/Annots` (no object of its own) can't be hidden and behaves as before. When several comments are moved together only the first is drawn where it goes, as before. On a page that takes long to draw, a comment grabbed the instant it is first pointed at stays where it was, with only its frame moving, until the page under it is rendered (it never shows twice); on an idle machine with the test page below this was not visible. This also covers Fill & Sign text (Typewriter), which #8182 handles on its own; the two overlap in `signature_drag.rs` (`prepare_move`, `committed`) and would need a merge if both land.

**Tests.**

- `comments::a_dragged_comment_shows_once_until_its_page_is_drawn_again` (new): rectangle, oval, line, text box and note on a page whose renders are held back, as a slow page holds them. Mid-drag, the comment has ink where it goes and none where it was; after release, every frame until the page is drawn again shows the same; then the drawn page has it where it went only.
- `comments::a_resized_or_reshaped_comment_shows_once_until_its_page_is_drawn_again` (new): a rectangle and an ink corner-resized smaller, and a line's end moved: nothing left where the comment no longer is, mid-drag and after release before the page is drawn again.
- `comments::a_comment_let_go_before_its_old_place_is_covered_never_shows_twice` (new): on a page slow to render, a rectangle is grabbed and let go before the page under it is in; every frame from the press until the page is drawn again is checked for the rectangle at both places. It depends on the tile being slower than the few frames of the drag, which held on this machine; on a much faster one it would pass without exercising the late tile, never fail falsely.
- `comments::a_moved_comment_is_drawn_where_it_goes_before_release` and `comments::an_upright_comment_on_a_turned_page_is_drawn_where_it_goes_before_release` (changed): both asserted the bug ("the page still shows it where it was"); they now assert the opposite. Their fixture is a repaired file, which caught the object-number mismatch above; the second also covers a NoRotate comment on a `/Rotate 90` page.

All five fail before this change (the third on the first version of this branch, which dropped the cover at release) and pass with it; no other test's result changes. The frame going back to the old place after release only shows when applying the edit takes several frames, which the test harness doesn't reproduce (it applies the edit within the release pass), so it was checked in the app (below), not by a test.

Ink is in the resize test, not the move test: the comments tool has no ink strokes to grab (see the PLAN note in `bridge.rs`), so ink is not dragged to a new place by pressing on it, on `main` either.

**Verification.**

- Ran, all passing: `cargo fmt --check`; `cargo clippy -p pdfcraft-render -p pdfcraft-engine -p pdfcraft-ui-egui -- -D warnings` (and `-p pdfcraft-ui-egui --all-targets`); `cargo test -p pdfcraft-render` and `-p pdfcraft-engine` (all suites, on the first version: this round changed only `pdfcraft-ui-egui`); `cargo test -p pdfcraft-ui-egui` (unit tests and every integration suite: 1879 passed, 9 ignored, as on `main`); `cargo xtask parity`; `cargo xtask layers`.
- In the app (debug build at opt-level 1, virtual display, software rendering), on a one-page PDF of 150,000 vector paths that takes about 3.7 s to render at 150 dpi, recorded at 60 frames a second and counted frame by frame: moving a filled rectangle (selected first, and grabbed at once), moving a text box, resizing a rectangle by a corner right after drawing it with the Rectangle tool still on, and dragging a line's end with the Select tool. On `main` each showed the comment twice (or the old size, or the old line) mid-drag and after release, and the frame went back to the old place after release. With this change: the comment never at both places, nothing at the old place during the drag or after release, and the frame only where it went. The covered spot matched the page drawn again afterwards to within 28 of 13,000 pixels, none differing by more than 6%.
- Not run: `cargo xtask ci`, `cargo xtask wasm`, other crates' tests, other platforms, a real GPU, HiDPI screens.

## Accessibility

No new controls, keys, focus moves or text: the change only paints the page under a comment while it is changed, and where its frame is drawn right after release. Nothing is added to the accessibility tree. No screen-reader check was needed or done.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
