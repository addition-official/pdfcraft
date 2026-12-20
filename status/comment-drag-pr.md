# Title

comments: a dragged comment shows once, as itself, where it goes (#9534)

# Body

A comment being moved, resized or reshaped now shows in one place only, where it is going, and looks exactly as it will once dropped (its own stroke width, fill, dash and arrow heads, as sharp as the page), from the press until the page is drawn again, also on a heavy page that takes seconds to draw.

Fixes #9534.

**What users saw.** While a rectangle, oval, line, text box, note or other comment was dragged, it showed twice: the moved copy under the pointer and, in the page picture, the original where it was. After the drop the original stayed until the page was drawn again, seconds on a heavy plan. Dragging a corner handle showed the old full-size comment under the new frame, and dragging a line's end showed the old line. Right after the drop, the blue frame and handles were drawn back at the old place for a few frames. During a drag the pointer showed the plain arrow.

**Cause.** The comment is drawn where it goes from a picture of its own laid over the page raster, and that raster still has the comment where it was until the page is drawn again with the edit. Rendering the whole page without the comment for every drag would cost a whole page's render on a heavy plan, so nothing covered the original. A resize or reshape had no picture at all, only the frame. The selection overlay drew the frame from the document, which keeps the old position until the released edit is applied (several frames on a heavy page). The comments tool's cursor during a drag fell through to the default arrow.

**What changed.**

- `Document::page_without_comment` (engine): a renderer of the displayed page with only that comment hidden, through the existing `RenderConfig::annotations` override. Nothing is copied or written out.
- `pdfcraft_render::annotation_object`: the comment's object number as the renderer reads the displayed bytes, checked against its subtype and `/Rect`. A repaired file's objects can be numbered differently in the editing copy, which would hide the wrong comment.
- `Document::comment_shape` and `CommentShape` (engine): the comment alone in a one-page copy (made once per drag, the cost `comment_layer` already had), moved, resized or reshaped there by the same `pdfcraft_annot` functions the edit uses (`move_annotation`, `set_rect`, `set_points`), and written out in a few kilobytes for each step of the drag.
- `canvas/comment_cover.rs` (new): two pictures over the page while a comment is changed and until the page raster is of the edit: the page under its old box (one tile, about 10 times faster than the whole page here) and the comment as it is going to be. Both are rendered on the page raster's own pixel grid; a moved comment's picture is shifted by whole pixels, a resized or reshaped one is rendered again at its new geometry (one render in flight at a time). The two are shown together or not at all, so the comment never shows twice and never vanishes. The page under the box is asked for when a comment is selected or under the pointer, so it is ready before the press in normal use. It works under every comment tool, stays through a release before it is in, and holds when the same comment is changed again before the page is drawn.
- `signature_drag.rs`: only a hook so it doesn't also draw a comment the preview draws (stamps keep their own layers).
- Comments overlay and tool: a released change is drawn as it goes until its edit is applied (`CommentView::released`), and during a drag the pointer shows the grabbing hand, the resize arrows of the edges moved, or the crosshair of a point (`tool.rs`).
- `parity/acrobat-features.toml`: `comment.move-preview` notes and evidence updated.

A comment written inline in `/Annots` (no object of its own) can't be hidden and behaves as before. When several comments are moved together only the first is drawn where it goes, as before. On a page that takes long to draw, a comment grabbed the instant it is first pointed at stays where it was, with only its frame moving, until the page under it is rendered; it never shows twice. This also covers Fill & Sign text (Typewriter), which #8182 handles on its own; the overlap with #8182 is now a few lines in `signature_drag.rs`.

Not changed, upstream behaviour: after drawing with the Rectangle (or Line) tool the tool stays on, and a press on an existing comment with it draws a new one; a selected comment's handles do resize under it.

**Tests.**

- `comments::a_dragged_comment_shows_once_until_its_page_is_drawn_again` (new): rectangle, oval, line, text box and note on a page whose renders are held back: mid-drag ink where it goes and none where it was; the same in every frame after release until the page is drawn again; then where it went only.
- `comments::a_resized_or_reshaped_comment_shows_once_until_its_page_is_drawn_again` (new): a rectangle and an ink corner-resized smaller, and a line's end moved: nothing left where the comment no longer is, mid-drag and after release.
- `comments::a_comment_let_go_before_its_old_place_is_covered_never_shows_twice` (new): on a page slow to render, a rectangle grabbed and let go before the page under it is in; every frame from the press until the page is drawn again is checked for the rectangle at both places. It depends on that render taking longer than the few frames of the drag (true here); on a much faster machine it would pass without exercising the late tile, never fail falsely.
- `comments::a_resized_rectangle_keeps_its_stroke_while_dragged` (new): a 3 pt outline dragged bigger by its corner: across its left and top edges, its fully and partly covered pixels while dragged match the page's once applied (within a pixel). A stretched picture fails it (13 and 4 pixels against 11 and 1).
- `comments::a_dragged_comment_keeps_the_cursor_of_what_was_taken` (new): the move cursor over the body becomes the grabbing hand while dragging; the corner's resize arrows stay while resizing.
- `comments::a_moved_comment_is_drawn_where_it_goes_before_release` and `comments::an_upright_comment_on_a_turned_page_is_drawn_where_it_goes_before_release` (changed): both asserted the bug ("the page still shows it where it was"); they now assert the opposite. Their fixture is a repaired file, which caught the object-number mismatch above; the second covers a NoRotate comment on a `/Rotate 90` page.

Each new or changed test fails on `main` or on an earlier version of this branch and passes with this change; no other test's result changes. The frame going back to the old place after release only shows when applying the edit takes several frames, which the test harness doesn't reproduce (it applies the edit within the release pass); it was checked in the app instead.

**Verification.**

- Ran, all passing: `cargo fmt --check`; `cargo clippy -p pdfcraft-engine -p pdfcraft-ui-egui -- -D warnings` (and `-p pdfcraft-ui-egui --all-targets`; `pdfcraft-render` was last changed and checked earlier on this branch); `cargo test -p pdfcraft-engine` (1019, 60 and 9 passed, 4 ignored) and `cargo test -p pdfcraft-ui-egui` (666 unit and 1881 integration passed, 9 ignored as on `main`); `cargo test -p pdfcraft-render` on the earlier version that last changed it; `cargo xtask parity`; `cargo xtask layers`.
- In the app (debug build at opt-level 1, virtual display, software rendering), looks: on a plain and a busy page (40,000 curves), at 100% and 200%, a rectangle moved and resized from each corner and side, an oval resized, a line's and an arrow's end dragged, a text box moved, each captured mid-drag (pointer held still) and again once the page is drawn again: in all 56 captures the comment's crop mid-drag is identical to the one after, pixel for pixel, the same edge sharpness, also with the packaged test build. While the pointer is still moving, a resize shows the last size rendered (one render behind) and a move is shifted by whole pixels. Duplicates: on a page of 150,000 curves recorded at 60 frames a second (moving a rectangle selected or grabbed at once, a text box, a resize right after drawing with the Rectangle tool on, a line's end): on `main` the comment showed twice or at its old size, and the frame went back to the old place; with this change never.
- Not run: `cargo xtask ci`, `cargo xtask wasm`, other crates' tests, other platforms, a real GPU, HiDPI screens. Ink was not dragged in the app: the comments tool can't take ink by its line (see the PLAN note in `bridge.rs`), so it is only resized in the tests.

## Accessibility

No new controls, keys, focus moves or text: the change paints the page under a comment and the comment itself while it is changed, where its frame is drawn right after release, and the pointer's shape during a drag. Nothing is added to the accessibility tree. No screen-reader check was needed or done.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
