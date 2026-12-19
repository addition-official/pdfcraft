# Drawing tools go back to Select after one shape unless "Keep tool selected" is on

After drawing one rectangle, oval, line, arrow, polygon, set of connected lines, cloud or freehand stroke, the tool goes back to Select with the new shape selected, so the next press on it moves it. That is what the quick bar's "Keep tool selected" pin promises when it is off.

No existing issue; related: #4276 and #4904 (the pin), #10551 (Escape leaves the tool), #4234, #9860.

## What the user saw

With the pin off, the drawing tools stayed on after a shape; only Note and Text box handed back to Select. A press on the rectangle just drawn drew a second one, or resized it from a handle, instead of moving it. To move it you had to find the Select arrow in the left toolbar. Separately, a freehand drawing could not be dragged by its stroke even with Select, because the comment model held no stroke points.

## Cause

- `tools/comments/composer.rs` set `CommentView::tool_done` (which `editing.rs` turns into the hand-back when unpinned) only for comments made through the composer. Shapes made by the annotation tool's gestures never set it.
- `bridge::marked` gave the framework every ink drawing with no strokes, and the framework hit-tests ink by its strokes. `pdfcraft_render::Annotation` and `pdfcraft_annot::Summary` never read `/InkList`.

## What changed

- `CommentTool::one_shape` names the drawing tools (Ink, Line, Arrow, Rectangle, Oval, Polygon, PolyLine, Cloud). `take_edits` sets `tool_done` when one of them creates a comment: a drag's shape on release, one Draw stroke on its release, a clicked-out shape when it closes or Enter ends it.
- `editing.rs` hands back before the selection follows the edit. That way a Draw stroke is selected like any other new comment; it stays unselected only while the pen is pinned, as before (#429). The hand-back is announced politely ("Back to the Select tool. The new comment is selected").
- With the pin on, the tool stays. `CommentsTool::grab_at` decides whether a press takes hold of an existing comment instead of drawing:
  - **Grabs:** a resize handle of the selected comment, or a comment's outline (a rectangle's or oval's edge, any part of a line, polygon, note or box).
  - **Still draws:** a press inside a rectangle or oval, so boxes nest. Also a line's end or a polygon's corner (a new line starts there, the rule `line_ends_are_dragged_to_change_length_and_angle` already guards), any text markup, any locked comment, and Draw over an earlier stroke, since handwriting crosses itself.
  - The grab runs the framework's own Select press for that gesture. Over a comment it would grab, the cursor is Select's move or resize cursor; elsewhere it is the tool's crosshair.
- `/InkList` is read into a new `strokes` field. It is read in both `pdfcraft_render::inspect` (file open) and `pdfcraft_annot::summaries` (after an edit), and the inspector counts it in its memory budget. `bridge::marked` passes it on, so an ink drawing is pressed and dragged by its stroke.

The change goes no wider: other tools (stamps, Add text, fields) already hand back on their own paths, and markup tools are unchanged.

## Tests

New `crates/ui-egui/tests/it/shape_hand_back.rs`:

- `one_shape_hands_back_to_select_with_the_shape_selected`: for each drawing tool with the pin off, one shape gives Select. It also checks that the shape is selected, the announcement is in the tree, the toolbar's Select is toggled on, and a drag on the shape moves it without drawing another. Fails on `main`.
- `a_pinned_drawing_tool_grabs_the_comment_under_the_press`: with the pin on, the cursor over a shape's outline is Move (not over empty page), and a drag there moves it while the tool stays. Fails on `main`.
- `the_pin_keeps_the_drawing_tool`, `a_pinned_rectangle_draws_inside_a_rectangle_and_resizes_from_its_handle`, `a_pinned_pen_draws_across_an_earlier_stroke`: guard the pinned behavior that must not change (pass on `main` too).
- `crates/engine/src/tests.rs::ink_strokes_are_listed_when_opened_and_after_an_edit`: both readers list `/InkList` the same way.

Changed (their checks are unchanged; they now set the pin, since each draws several shapes in a row with one tool or restyles the shape just drawn from the tool's quick bar, and the tool now stays only while pinned): in `crates/ui-egui/tests/it/comments.rs`, `a_shape_just_drawn_resizes_from_its_handles_without_the_select_tool` (#2338), `arrow_keys_nudge_all_selected_comments_as_one_undo_step`, `arrow_nudge_skips_locked_comments_and_duplicate_selection_entries`, `ctrl_selected_lines_nudge_together_and_undo`, `ctrl_click_selects_several_comments_and_delete_removes_them_all`, `dragging_any_selected_comment_moves_the_whole_selection`, `line_ends_are_dragged_to_change_length_and_angle`, `pen_strokes_stay_unselected_so_writing_continues`, `shift_holds_new_lines_and_sides_level_or_plumb`, `the_quick_bar_colour_changes_the_selected_arrow`, and through `selected_red_rectangle` the three quick-bar fill tests. Unit-test fixtures that build `pdfcraft_render::Annotation` gain `strokes: Vec::new()`.

Known consequence, not changed here: with the pin off, the tool's quick-bar footer (colour, fill, pin) goes away with the tool, as it already did after a note or text box. Restyling the shape just drawn is then done from Properties. A footer for the selected comment under Select would be a separate change.

## Verification

- `cargo fmt --check`: clean.
- `cargo clippy -p pdfcraft-annot -p pdfcraft-render -p pdfcraft-engine -p pdfcraft-ui-egui --all-targets -- -D warnings`: clean (run again on `pdfcraft-ui-egui` after the last code change).
- `cargo test -p pdfcraft-annot`, `-p pdfcraft-render`, `-p pdfcraft-engine`: all pass (run on the first code commit; the later commits change only `pdfcraft-ui-egui`, docs and parity).
- `cargo test -p pdfcraft-ui-egui`: all pass on the final code (lib 667, `tests/it` 1881 with 9 ignored as before, and the other test binaries).
- The two failing-first tests were run against `main`'s code with the new tests in place: both fail there and pass with the change.
- `cargo xtask parity`: passes.
- In a real window, a release build on Xvfb (X11) and under weston nested in Xvfb (Wayland), driven with xdotool like a person. Pin off: Rectangle, Oval, Line and Draw each hand back to Select with the shape selected, and a drag on it moves it. Pin on: the tool stays; the cursor is Move on an outline, diagonal resize on a corner handle, and crosshair inside a box and on empty page (read from the X cursor); an outline drag moves the shape; a drag inside a box draws a nested one; the pen draws crossing strokes; a line drawn from a line's end chains. Polygon was checked in the tests only, not by hand.
- Not run: `cargo xtask ci` as a whole (`assets`, `layers`, `wasm`, `i18n-report`), the other crates' tests, and any screen reader.

## Accessibility

The hand-back changes the active tool away from the pointer, so it is announced through the live region (polite, translated English key). `one_shape_hands_back_to_select_with_the_shape_selected` checks that the status node is in the tree and that the toolbar's Select button reports toggled. Focus does not move: it stays on the page canvas, and keyboard use of the tools is unchanged. The cursor change is visual only and backs up the move/draw choice; it is not the only signal, since the selected shape's handles show too. No new colors. Not tested with a screen reader.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
