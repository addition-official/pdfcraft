# Round 5 (CodeRabbit on 6f9ff55fe)

## Reply for storytold/pdfcraft#10967 (drag, 6eb0e3809)

1. (5048100441, comment_cover.rs:664) Right: with the page under where it was in and the one under a later place failed, `drawing()` gave the comment to the drag layers while `prepare()` could still lay the cover, so both painted it. One predicate, `Preview::paints()` (comment_cover.rs:668), now decides both, with any failed picture counted whichever place the page calls for (comment_cover.rs:595 and `drawing()`). `a_comment_whose_page_under_it_fails_is_left_to_the_drag_layers` now also checks a failed later place and fails without it.
2. (an active comment meeting a settling one shows only its frame moving) No change: that is the stated choice, the comment shown once where the page has it rather than twice.

# Round 4 (CodeRabbit on 2e4514615)

## Reply for storytold/pdfcraft#10967 (drag, 6f9ff55fe)

1. (page under the comment can't be rendered whole) Right: `under.failed` stopped the laying but not `drawing()`, so the drag layer stepped aside and only the frame moved. `!failed` alone wasn't enough, as `Rendered::ask` clears it when the tile is asked again at another zoom, which would hand the comment back and forth. A failed tile now drops its source and picture, so it is never asked again for that preview, and `drawing()` doesn't name a comment any of whose pictures of the page under it failed (comment_cover.rs, `Rendered::receive`, `Preview::drawing`). The comment is then dragged as on `main`. `a_comment_whose_page_under_it_fails_is_left_to_the_drag_layers` fails without it, at the failure and, with `!failed` alone, at the retry.
2. (Pattern and soft mask resources in `uses_layers`) Left as it is: `comment_layer` on `main` makes the same copy with no layer check at all, so such a comment is no worse here than there.

## Description sentence that changed (#10967)

- Limits, added: "So is a comment whose page under it can't be rendered whole (content cut short, or an error)."
- Tests: the new unit test listed.

# Round 3 (CodeRabbit on 41d184f91)

## Reply for storytold/pdfcraft#10967 (drag, 2e4514615)

1. (5045929278, comment_cover.rs:308) Right: `stamp_tile` floors and adds a pixel, so a tile reaches up to two device pixels past the box, more than 1 pt below 200%. Each preview's boxes now take two device pixels at the coarsest scale its tiles were asked at, at least a point (comment_cover.rs:648); `previews_meet_where_their_tiles_reach_each_other` fails with the old margin.
2. (5045929289, comment_cover.rs:658) The window is real in the code: a drop's edit is applied after the pages are listed (app.rs:984), so that frame can still ask for the previous revision, whose drawing, finishing before the next frame, would be stored and shown as the stand-in. It did not show in practice: the frame applying a drop runs again for layout and asks for the new revision, and the loader throws away a drawing of any other revision. A sweep on a heavy page, letting go of the second drag 0.15 to 1.6 s after the first in 15 ms steps (97 pairs), showed no doubled frame. To not rely on that, an edit applied while a preview waits now runs the frame again (`discard_pass`), and where the frame can't run again the previews end (editing.rs:306). No test: the harness reruns that frame already, so a test passes either way.
3. (review body) Right: an inline comment got a copy of itself but no page under it, and the drag layer, told the cover drew it, stepped aside, so only the frame moved. `comment_under` now returns `None` for a comment written inline (stamp_preview.rs:186, `pdfcraft_annot::annotation_written_inline`), so the drag layer moves its look as on `main`; `a_comment_written_inline_is_dragged_with_its_look` fails without it.
4. (stamp_preview.rs:281) Confirmed with a file: with the layer turned on in the viewer, the copy of a comment whose appearance form has `/OC`, or whose content is marked `BDC /OC`, draws nothing. `annotation_on_layer` now also looks through the appearance and the forms it draws for an `/OC` or a `/Properties` resource (lookup.rs:314); such a comment gets no copy. `a_comment_drawn_on_a_layer_is_not_copied_to_drag` fails without it.

## Reply for storytold/pdfcraft#10966 (handles, e3715b892, unchanged)

5. (tool.rs:105) It can't change anything: the tool host calls `hover` only while no button is held (`PressPhase::Hover` in craft-libs `tool_host.rs`; `hover_outside` returns during a gesture or press), so during a gesture the tool gets only `drag` and `release`, both with the offset pointer, and `in_flight` reads the position `drag` set. Once the button is up there is no edit in flight. No change.

## Description sentences that changed (#10967)

- New bullet: "Two previews whose boxes meet, counting the device pixels their pictures take around them, are not shown: ..."
- New bullet: "An edit applied while a preview waits for its page runs the frame again, so the page is asked for at the new revision at once and a drawing of an earlier one finishing meanwhile is never shown under the preview. Where the frame can't run again, the preview ends."
- Limits: "a comment written inline in `/Annots` can't be left out, and one on a layer, by its own `/OC` or by its appearance, isn't copied (...); both are dragged as on `main`, their look moving with the pointer."
- Tests: three new tests listed, and a note on why running the frame again has no test.

#10966: no change.

# Round 2

# Reply for storytold/pdfcraft#10967 (drag, 41d184f91)

1. (5044968373, comment_cover.rs:394) Agreed and fixed: a preview no longer being changed after a second drag goes back to no change, so the comment shows where the document has it (comment_cover.rs:450); `a_second_drag_cancelled_before_the_page_is_drawn_leaves_the_comment_where_the_first_put_it` fails without it.
2. (5044968356, comment_cover.rs:228) Agreed and fixed: a `SetAnnotationContents` ends the edited comment's preview, and the others have the page under them rendered again as for an added comment (`retexted`, comment_cover.rs:228); `a_dropped_comment_whose_text_changes_is_not_shown_with_its_old_look` fails without it.
3. (5044968382, comment_cover.rs:609) Agreed and fixed: two previews whose boxes meet are not laid, so both show where the page has them until it is drawn again (comment_cover.rs:310); a preview also lays only the page under the place the page's picture has it, not older ones, which could hide what changed there since. No integration test: the test job queue runs the page's redraw before the second comment's tile, so the case can't be ordered there. In a window, on a heavy page with two overlapping squares moved apart then the first pointed at, the previous build showed the second square at both places in 41 and 43 frames of two recordings; this one in 0 of 2 (and 0 of 3 on a lighter page, where neither build shows it).
4. (stamp_preview.rs:275) Confirmed with a file: a comment on a layer turned on in the viewer renders nothing in the one-page copy. A comment with `/OC` now gets no preview copy (stamp_preview.rs:269, `pdfcraft_annot::annotation_on_layer`), and the copy drops the layer overrides; `a_comment_on_a_layer_is_not_copied_to_drag` covers it. Stamps' `comment_layer` on `main` has the same gap; it is not part of this PR.
5. (tool.rs:563-568) Agreed and fixed: a resize keeps the cursor of the handle the press took (tool.rs:398); `a_dragged_comment_keeps_the_cursor_of_what_was_taken` now drags a corner along one side and fails without it.

# Reply for storytold/pdfcraft#10966 (handles, e3715b892)

6. (5044967108, tool.rs:115) Right, the check was lost in bbd545783. Restored in `reached_handle` (tool.rs:251): the press is handed to a handle's point only when the annotation tool takes that same handle there; otherwise the press and the cursor are the tool's own, as on `main`. `a_press_is_handed_to_a_handle_only_where_the_tool_takes_that_handle` (two polygon points 1 pt apart) fails without it.
7. (5044967118, comments.rs:6009) Done: the test now requires the resize cursor within the theme's hit reach (read from the theme the harness runs with), so a narrower cursor with a press to match fails it (checked).

# Description sentences that changed

#10967: "A preview lasts until ... An undo, a change of the comment's own text, other edits, or new reading colors end it. A drag cancelled with Escape shows the comment where the document has it." (new) "Two previews whose boxes meet are not shown: the page under each was rendered with the other where it was. Both comments show where the page has them until it is drawn again." "... during a drag the pointer keeps the grabbing hand, or the resize arrows of the handle taken." Limits: "a comment written inline in `/Annots` can't be left out, and one on a layer isn't copied (the copy numbers its objects anew, so the viewer's layer choices can't be told there); both show as before." Tests list gains the three new tests; the window-check list gains "two drags then Esc, two overlapping comments moved apart then pointed at".

#10966: the first "What changed" bullet adds "if the tool takes that same handle there (two handles closer than the slop, such as a polygon's points, can make it take another; then the press is the tool's own, as on `main`)" and names `reached_handle`. The first test adds "Within the theme's hit reach the pointer shows that handle's resize cursor"; the new unit test is listed.
