# Title

comments: a dragged comment shows once, as itself, where it goes (#9534)

# Body

A comment being moved, resized or reshaped now shows in one place only, where it is going, and looks exactly as it will once dropped (its own stroke width, fill, dash and arrow heads, as sharp as the page). The comment and its blue frame move together in every frame, from the press until the page is drawn again, also on a heavy page that takes seconds to draw.

Fixes #9534.

**What users saw.** While a rectangle, oval, line, text box, note or other comment was dragged, it showed twice: the moved copy under the pointer and, in the page picture, the original where it was. After the drop the original stayed until the page was drawn again, seconds on a heavy plan. Dragging a corner handle showed the old full-size comment under the new frame, and dragging a line's end showed the old line. Right after the drop, the blue frame and handles were drawn back at the old place for a few frames. During a drag the pointer showed the plain arrow.

**Cause.** There were several:

- The comment is drawn where it goes from a picture of its own laid over the page raster. That raster still shows the comment where it was until the page is drawn again with the edit. Rendering the whole page without the comment for every drag would cost a whole page's render on a heavy plan, so nothing covered the original.
- A resize or reshape had no picture at all, only the frame.
- The moved picture was rendered in the background and arrived some frames after the pointer, while the frame was drawn from the current pointer. On a fast screen the comment and its frame drifted apart and caught up, which read as jumping or as two or three copies.
- When the same comment was dragged again before its page was drawn again, the page's redraw for the drag before could land in the middle of the new drag (on a fast machine it usually did). The preview then counted as done and was made afresh, and until the page under the comment's new place was rendered nothing covered it: the comment showed at the earlier drag's place, away from the pointer and its frame.
- After the page had caught up, the next drag of the comment waited for the page under it to be rendered again, so for a moment only its frame moved.
- The selection overlay drew the frame from the document, which keeps the old position until the released edit is applied (several frames on a heavy page).
- During a drag, the comments tool's cursor fell through to the default arrow.

**What changed.**

- `Document::page_without_comment` (engine): a renderer of the displayed page with only that comment hidden, through the existing `RenderConfig::annotations` override, on a worker or in the caller's thread. Nothing is copied or written out.
- `pdfcraft_render::annotation_object`: the comment's object number as the renderer reads the displayed bytes, checked against its subtype and `/Rect`. A repaired file's objects can be numbered differently in the editing copy, which would hide the wrong comment.
- `Document::comment_shape` and `CommentShape` (engine): the comment alone in a one-page copy, made once per drag. It is moved, resized or reshaped there by the same `pdfcraft_annot` functions the edit uses (`move_annotation`, `set_rect`, `set_points`) and written out in a few kilobytes.
- `canvas/comment_cover.rs` (new): two pictures over the page while a comment is changed, kept until the page raster shows the edit:
  - the page under the comment's old box (one tile, about 10 times faster than the whole page here), rendered in the background once the comment is under the pointer or selected, so it is ready before the press in normal use;
  - the comment as it is going to be, rendered in the same frame from the same change the frame is drawn from (under a millisecond for one comment here). It therefore never lags the pointer or its frame.
  - Both are on the page raster's own pixel grid. They are shown together or not at all, so the comment never shows twice and never vanishes.
  - Each changed comment keeps its own preview until its page is drawn again: also while another comment is dragged, when the same one is dragged again, and when it is dragged off the page.
  - Each place an applied change puts the comment at gets its own tile of the page under it, asked for as soon as the change is applied. The page view swaps in its redraws on its own, so the tile for the place the shown page picture has the comment at is laid there; if it isn't in yet, it is rendered in that frame. A preview isn't done while its comment is being changed again, and when it is done it keeps the tile of where the comment now is, so the next drag is covered from its first frame.
  - It works under every comment tool and stays through a release before the page under the box is in.
- `signature_drag.rs`: only a hook so it doesn't also draw a comment the preview draws (stamps keep their own layers).
- Comments overlay and tool:
  - a released change is drawn as it goes until its edit is applied (`CommentView::released`);
  - during a drag the pointer shows the grabbing hand, the resize arrows of the edges moved, or the crosshair of a point (`tool.rs`).
- `parity/acrobat-features.toml`: `comment.move-preview` notes and evidence updated.

Limits:

- A comment written inline in `/Annots` (no object of its own) can't be hidden and behaves as before.
- When several comments are moved together, only the first is drawn where it goes, as before.
- On a page that takes long to draw, a comment grabbed the instant it is first pointed at stays where it was, with only its frame moving, until the page under it is rendered; it never shows twice.
- This also covers Fill & Sign text (Typewriter), which #8182 handles on its own; the overlap with #8182 is a few lines in `signature_drag.rs`.

Not changed, upstream behaviour: after drawing with the Rectangle (or Line) tool the tool stays on, and a press on an existing comment with it draws a new one; a selected comment's handles do resize under it.

**Tests.** All in `crates/ui-egui/tests/it/comments.rs`, on pages whose renders are held back like a slow page.

- `a_dragged_comment_shows_once_until_its_page_is_drawn_again` (new): rectangle, oval, line, text box and note. Mid-drag there is ink where it goes and none where it was; the same holds in every frame after release until the page is drawn again; then it is where it went only.
- `a_resized_or_reshaped_comment_shows_once_until_its_page_is_drawn_again` (new): a rectangle and an ink corner-resized smaller, and a line's end moved. Nothing is left where the comment no longer is, mid-drag and after release.
- `a_comment_let_go_before_its_old_place_is_covered_never_shows_twice` (new): on a page slow to render, a rectangle is grabbed and let go before the page under it is in. Every frame from the press until the page is drawn again is checked for the rectangle at both places. It depends on that render taking longer than the few frames of the drag (true here); on a much faster machine it would pass without exercising the late tile, never fail falsely.
- `a_resized_rectangle_keeps_its_stroke_while_dragged` (new): a 3 pt outline dragged bigger by its corner. Across its left and top edges, its fully and partly covered pixels while dragged match the page's once applied, within a pixel. A stretched picture fails it.
- `a_dragged_comment_keeps_the_cursor_of_what_was_taken` (new): the move cursor over the body becomes the grabbing hand while dragging; the corner's resize arrows stay while resizing.
- `a_dragged_comment_and_its_frame_follow_the_pointer_in_every_frame` (new): several frames for each pointer move, fast, crawling, jiggling and back to the start, then a resize. In every frame the comment's ink sits inside its frame, which is where the pointer put it.
- `two_comments_dragged_one_after_the_other_each_show_once` (new): a second comment dragged before the page is drawn again after the first.
- `a_comment_dragged_again_before_its_page_is_drawn_shows_once` (new): the same comment dragged a second time before the page is drawn again.
- `a_comment_dragged_off_the_page_is_not_shown_where_it_was` (new).
- `a_corner_dragged_across_the_comment_never_shows_the_old_size` (new): a corner pulled past the opposite one.
- `a_comment_dragged_again_and_again_shows_once_wherever_the_page_renders_land` (new): one comment dragged ten times in a row, every third time by its bottom-middle handle, with pauses of 0 to 8 frames, while the page's redraws land one per frame, every 2, 3, 5 or 7 frames, never, or all at each release. In every frame the comment is once where the pointer put it, with its handles there and none at an earlier place.
- `a_comment_taken_again_right_after_its_page_is_drawn_follows_from_the_first_frame` (new): on a page whose tiles take many frames, a comment moved, its page drawn again, and dragged again at once follows the pointer from the first frame.
- `a_handle_or_the_body_pressed_does_what_its_cursor_says` (new): over each of the eight handles of a selected rectangle and over its body, the cursor shown and what a press-and-drag there does agree (that edge or corner resized, or the whole moved), also right after a move before the page is drawn again.
- `escape_or_undo_during_a_drag_leaves_the_comment_once_where_it_was` (new): Esc mid-drag, and Ctrl+Z right after release.
- `a_moved_comment_is_drawn_where_it_goes_before_release` and `an_upright_comment_on_a_turned_page_is_drawn_where_it_goes_before_release` (changed): both asserted the bug ("the page still shows it where it was"); they now assert the opposite. Their fixture is a repaired file, which caught the object-number mismatch above. The second covers a NoRotate comment on a `/Rotate 90` page.

Each new or changed test fails on `main` or on an earlier version of this branch and passes with this change; no other test's result changes. The frame going back to the old place after release only shows when applying the edit takes several frames, which the test harness doesn't reproduce (it applies the edit within the release pass); it was checked in the app instead.

**Verification.**

- Ran, all passing:
  - `cargo fmt --check`;
  - `cargo clippy -p pdfcraft-engine -p pdfcraft-ui-egui -- -D warnings`, and `-p pdfcraft-ui-egui --all-targets`;
  - `cargo test -p pdfcraft-engine` (1019, 60 and 9 passed, 4 ignored);
  - `cargo test -p pdfcraft-ui-egui` (666 unit and 1890 integration passed, 9 ignored as on `main`);
  - `cargo xtask parity`; `cargo xtask layers`.
  - `pdfcraft-render` was last changed on an earlier version of this branch; its clippy and tests passed then.
- In the app (the packaged test build, a debug build at opt-level 1, on a virtual display with software rendering, under X11 and under a nested Wayland compositor):
  - Recorded at 60 frames a second and checked frame by frame for the comment away from its frame, at its old place, doubled, or behind the pointer: a rectangle moved fast, slowly and in small jiggles, and resized slowly and fast, on a plain and a busy page, at 100% and 200%, in the light and dark themes (40 recordings, 14,400 frames), and on a page of 150,000 curves. No problem frame.
  - Tried to break it: Esc mid-drag, the window losing focus while the button is held, double-clicks, Ctrl+Z right after release, releasing outside the window, and two drags back to back before the page was drawn again. No double, no jump back.
  - Looks: rectangle moved and resized from each corner and side, an oval resized, a line's and an arrow's end dragged, a text box moved, on a plain and a busy page at 100% and 200%. Each was captured mid-drag (pointer held still) and again once the page is drawn again: in all 52 captures the crop mid-drag is identical to the one after, pixel for pixel.
  - Repeated drags, on the final code (a test build of this branch merged with an unrelated pending tool change): one rectangle dragged ten times in a row, fast or slowly (drags of 0.2 to 2.4 seconds), with pauses of 0.2, 0.5, 1, 1.5 and 3 seconds, on a plain, a busy and a 150,000-curve page, under X11 (45 recordings) and under the nested Wayland compositor (9), plus the earlier fast, slow, jiggle and resize matrix and the break-it set again (29): 83 recordings, 107,760 frames, no problem frame. Before these fixes the same slow repeated drags on the busy page showed the rectangle at an earlier drag's place while its frame followed the pointer, in 2 of 6 runs under X11 and 2 of 3 under Wayland, and a resize by the bottom handle right after a move showed the frame growing while the rectangle kept its size; with them, never.
- Not run or not checked: `cargo xtask ci`, `cargo xtask wasm`, other crates' tests, other platforms, a real GPU, a KDE or other real Wayland desktop, HiDPI screens. Ink was not dragged in the app: the comments tool can't take ink by its line (see the PLAN note in `bridge.rs`), so it is only resized in the tests.

## Accessibility

No new controls, keys, focus moves or text: the change paints the page under a comment and the comment itself while it is changed, where its frame is drawn right after release, and the pointer's shape during a drag. Nothing is added to the accessibility tree. No screen-reader check was needed or done.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
