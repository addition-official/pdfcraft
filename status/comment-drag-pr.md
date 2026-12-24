# Title

comments: a dragged comment shows once, as itself, where it goes (#9534)

# Body

A comment being moved, resized or reshaped now shows once, where it is going, and looks as it will once dropped (its own stroke, fill, dash and arrow heads, as sharp as the page). Its frame is drawn from the same change in the same frame. This holds from the press until the page is drawn again, also on a page that takes seconds to draw and when the comment is dragged again before that.

Fixes #9534.

**Cause.** The page's picture still shows the comment where it was until the page is drawn again, and only the frame was drawn where it goes. A resize or reshape had no picture at all.

**What changed.**

- `Document::comment_under` (engine) and `pdfcraft_render::annotation_object`: the displayed page with only that comment left out, rendered on a worker. The comment is found by its object in the displayed bytes, checked against its subtype and `/Rect`.
- `Document::comment_shape` (engine): the comment alone in a one-page copy, moved, resized or reshaped by the same `pdfcraft_annot` code the edit uses, and rendered in the frame for the change in hand.
- `canvas/comment_cover.rs` (new): lays the page under the comment's old box, and the comment as it goes, over the page's picture. Both are on the page picture's pixel grid, and shown together or not at all, so the comment never shows twice.
  - The page under the comment is asked for when it is pointed at or selected; the page under where it is let go is asked for at once, ahead of the page's redraw.
  - Until the page under the comment is in, the comment stays where the page has it, only its frame moving.
  - A preview lasts until the page is drawn with the change, also while another comment is dragged, while the same one is dragged again, and when a comment is added or the document saved. An undo, a change of the comment's own text, other edits, or new reading colors end it. A drag cancelled with Escape shows the comment where the document has it.
  - Two previews whose boxes meet, counting the device pixels their pictures take around them, are not shown: the page under each was rendered with the other where it was. Both comments show where the page has them until it is drawn again.
  - An edit applied while a preview waits for its page runs the frame again, so the page is asked for at the new revision at once and a drawing of an earlier one finishing meanwhile is never shown under the preview. Where the frame can't run again, the preview ends.
- Comments overlay and tool: a released change's frame is drawn where it went until its edit is applied or refused; a just-drawn shape taken again is left to its preview; during a drag the pointer keeps the grabbing hand, or the resize arrows of the handle taken.
- `signature_drag.rs`: a hook so it doesn't draw a comment the preview draws.
- `parity/acrobat-features.toml`: `comment.move-preview` notes and evidence.

Limits: a comment written inline in `/Annots` can't be left out, and one on a layer, by its own `/OC` or by its appearance, isn't copied (the copy numbers its objects anew, so the viewer's layer choices can't be told there); both are dragged as on `main`, their look moving with the pointer. So is a comment whose page under it can't be rendered whole (content cut short, or an error). When several comments move together only the first is drawn where it goes.

**Tests.** All in `crates/ui-egui/tests/it/comments.rs`; page redraws and the page under the comment are held back by the test's job queue and run when the test says.

- New: `a_comment_whose_page_under_it_fails_is_left_to_the_drag_layers` (unit), `a_comment_written_inline_is_dragged_with_its_look`, `a_comment_drawn_on_a_layer_is_not_copied_to_drag` (engine), `previews_meet_where_their_tiles_reach_each_other` (unit), `a_second_drag_cancelled_before_the_page_is_drawn_leaves_the_comment_where_the_first_put_it`, `a_dropped_comment_whose_text_changes_is_not_shown_with_its_old_look`, `a_comment_on_a_layer_is_not_copied_to_drag` (engine), `a_dragged_comment_shows_once_until_its_page_is_drawn_again` (five kinds), `a_resized_or_reshaped_comment_shows_once_until_its_page_is_drawn_again`, `a_corner_dragged_across_the_comment_never_shows_the_old_size`, `a_resized_rectangle_keeps_its_stroke_while_dragged`, `a_dragged_comment_keeps_the_cursor_of_what_was_taken`, `a_comment_let_go_before_the_page_under_it_is_rendered_never_shows_twice`, `two_comments_dragged_one_after_the_other_each_show_once`, `a_comment_dragged_again_and_again_shows_once_wherever_the_page_renders_land`, `a_comment_taken_again_right_after_its_page_is_drawn_follows_from_the_first_frame`, `escape_or_undo_during_a_drag_leaves_the_comment_once_where_it_was` (also a nudge undone before the redraw), `a_comment_dragged_off_the_page_is_not_shown_where_it_was`, `a_dropped_comment_stays_where_it_went_when_the_document_is_saved_or_a_comment_added`.
- Changed: `a_moved_comment_is_drawn_where_it_goes_before_release` and `an_upright_comment_on_a_turned_page_is_drawn_where_it_goes_before_release` asserted the bug ("the page still shows it where it was"); they now assert the opposite.

Each fails on `main` or on an earlier version of this branch. The frame drawn back at the old place after release, a just-drawn shape shown twice, and two overlapping previews need the page under a comment in while a page's redraw is not, which the test queue can't order; they were checked in a real window.

**Verification.**

- No test for running the frame again after an edit: in the test harness the frame applying a drop always runs again already (for layout), so the drawing of the earlier revision is thrown away with or without it. A sweep in a real window, letting go of a second drag 0.15 to 1.6 s after the first in 15 ms steps on a heavy page, showed no doubled frame before the change either.
- Ran: `cargo fmt --check`; `cargo clippy -p pdfcraft-annot -p pdfcraft-engine -p pdfcraft-ui-egui --all-targets -- -D warnings`; `cargo test -p pdfcraft-annot`; `cargo test -p pdfcraft-engine`; `cargo test -p pdfcraft-ui-egui`; `cargo xtask parity`; `cargo xtask layers`. All passed. On this branch merged with the current `main` and #10966: the same clippy, the comments integration tests and the `pdfcraft-ui-egui` unit tests passed.
- In a real window, recorded frame by frame on a plain and a heavy page, under X11 and a nested Wayland compositor: repeated moves and resizes with short and long pauses, quick grab and drop, Esc, two drags then Esc, two overlapping comments moved apart then pointed at, undo, a nudge undone, a save right after a drop. No frame showed a comment twice, at an earlier place while dragged, or missing.
- <<< KWIN 6 RESULTS >>>
- Not run: `cargo xtask ci`, `cargo xtask wasm`, other crates' tests, other platforms.

## Accessibility

No new controls, keys, focus moves or text: the change paints the page under a comment and the comment itself while it is changed, and keeps the pointer's shape during a drag. Nothing is added to the accessibility tree.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
