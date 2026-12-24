# Shape tools go back to Select after one shape unless "Keep tool selected" is on

After drawing one rectangle, oval, line, arrow, polygon, set of connected lines or cloud, the tool goes back to Select with the new shape selected, so the next press on it moves it. That's what the quick bar's "Keep tool selected" pin promises when it is off, and what Note and Text box already do.

No issue asks for this (searched open and closed issues). Related: #4253 and #4863 (the pin), #429 (the pen keeps writing).

**This changes the default.** Unpinned, these seven tools now stop after one shape. Turning on "Keep tool selected" in the quick bar keeps the old behavior: the tool stays for the next shape.

Newly hands back, unpinned: Rectangle, Oval, Line, Arrow, Polygon, Connected lines, Cloud. Note, Text box, Callout, Caret and Replace text already hand back once their card is posted, unchanged.
Stays, unpinned, as before: Draw freehand (the pen) and the freehand highlighter, so handwriting goes on stroke after stroke (#429); the eraser; the text markup tools (Highlight, Underline, Strikethrough, Squiggly).

## What the user saw

With the pin off, the shape tools stayed on after a shape. A press on the rectangle just drawn drew a second one, or resized it from a handle, instead of moving it. To move it you had to find the Select arrow in the left toolbar.

## Cause

`editing.rs` hands back to Select when `CommentView::tool_done` is set and the pin is off. Only the composer set it (notes, text boxes, callouts). Shapes made by the annotation tool's gestures never did.

## What changed

- `CommentTool::one_shape` names the seven tools above. `take_edits` sets `tool_done` when one of them creates a comment: a dragged shape on release, a clicked-out one when it closes or Enter ends it.
- `hand_back` (`editing.rs`) does the switch and announces it politely: "Back to the Select tool. The new comment is selected", or "Back to the Select tool" when nothing ends up selected.
- `tool_done` is set only when the shape's creation becomes an edit, and a refused edit clears it. Before, a pending hand-back could survive and switch tools after the next, unrelated edit.
- A shape just drawn is painted from its points until its page is drawn again (`CommentView::settling`). The hand-back makes it easy to drag that shape at once, which showed two problems:
  - **Shown twice:** it appeared at its old place and where it was going.
  - **Vanishing:** a move (of another comment, or of the shape itself) cleared it, so it went off screen until the redraw.

  The fix is `drawings_after`, adapted from the comment-drag work and kept to a single move. It records the comment each drawing became, matched to a creation of its own tool's kind (a note posted from the Comments panel in the same pass is not it). A move of that comment shifts the drawing's points with it, and a move of another comment leaves it. Any other edit clears the drawings, as on `main`. In the overlay, a drawing being moved is painted as a body only, under its own id, with the move applied, and its comment keeps its own frame and handles. In the frame of the release, the move made but not yet applied is painted as a move in flight (`bridge::pending_move`). Once main's drag layer is drawn, the drawing steps aside for it (`SignatureDrag::shows_move`).

  A resize, a reshape, or a move of several comments at once, of a just-drawn shape behaves as on `main` for any comment. The comment-drag work (#9534) replaces this area for every comment.

No other tool's behavior changes, and the pinned behavior is unchanged.

## Tests

New `crates/ui-egui/tests/it/shape_hand_back.rs`:

- `one_shape_hands_back_to_select_with_the_shape_selected`: for each of the seven tools, unpinned, one shape gives Select. It also checks that the shape is selected, the announcement is in the tree, the toolbar's Select is toggled on, and a drag on the shape moves it without drawing another. Fails on `main`.
- `a_refused_edit_leaves_no_hand_back_for_the_next_one`: a refused edit, then an applied one, keeps the tool. Fails on `main`.
- `a_shape_just_drawn_stays_while_another_comment_is_moved`, with the page's redraw held back: the shape stays. Fails with the hand-back alone.
- `a_shape_moved_right_after_it_is_drawn_shows_once_with_its_handles`, with the redraw held back and one pass a frame: the shape shows once, where it goes, with its comment's handles, in every frame of the drag, after the release and once the page is drawn again.
- `the_hand_back_says_the_new_comment_is_selected_only_when_it_is`: a creation applied in a batch leaves nothing selected, and the announcement says only that the tool is Select.
- Unit tests in `tools/comments/tests.rs`: `a_just_drawn_shape_follows_the_moves_of_its_comment` (its own creation, not a note's; a move; another comment's move; a resize or a batch drops it as on `main`), `a_pending_move_is_painted_where_it_will_put_the_comment` (the frame of a release) and `only_a_shape_that_becomes_an_edit_settles_and_hands_back`.
- `the_pin_keeps_the_shape_tool` and `the_pen_and_the_freehand_highlighter_stay_without_the_pin` guard what must not change (pass on `main` too).
- `comments.rs::pen_strokes_stay_unselected_so_writing_continues` is unchanged and passes.

Changed tests, because the default changes. Their checks are unchanged:

- 8 tests in `comments.rs` draw several shapes in a row with one tool, which is what the pin is for now, so they set the pin:
  - `a_shape_just_drawn_resizes_from_its_handles_without_the_select_tool` (#2338)
  - `arrow_keys_nudge_all_selected_comments_as_one_undo_step`
  - `arrow_nudge_skips_locked_comments_and_duplicate_selection_entries`
  - `ctrl_selected_lines_nudge_together_and_undo`
  - `ctrl_click_selects_several_comments_and_delete_removes_them_all`
  - `dragging_any_selected_comment_moves_the_whole_selection`
  - `line_ends_are_dragged_to_change_length_and_angle`
  - `shift_holds_new_lines_and_sides_level_or_plumb`
- 4 tests restyle the shape just drawn from the tool's quick bar, so after the hand-back they pick the tool again, as a person would:
  - `the_quick_bar_colour_changes_the_selected_arrow`
  - through `selected_red_rectangle`: `the_quick_bar_fill_changes_the_selected_shape`, `the_quick_bar_no_fill_empties_the_selected_shape`, `the_quick_bar_no_fill_empties_the_selected_shape_when_the_default_is_no_fill`
- `pen_strokes_stay_unselected_so_writing_continues` is as on `main`, untouched.

The unpinned default for each tool that hands back has its own check in `one_shape_hands_back_to_select_with_the_shape_selected`.

Known consequence, not changed here: unpinned, the tool's quick-bar footer (colour, fill, pin) goes away with the tool after a shape, as it already did after a note or text box. Restyling the shape just drawn is then done from Properties.

## Verification

- `cargo fmt --check`: clean.
- `cargo clippy -p pdfcraft-ui-egui --all-targets -- -D warnings`: clean. Only this crate changed.
- `cargo test -p pdfcraft-ui-egui` on the final commit: all pass (lib 714; `tests/it` 1939 with 9 ignored as before; the other test binaries pass).
- A slow page in a real window (1.2 million strokes), recorded at 30 frames a second: a rectangle drawn and then moved right away shows once, where it goes, with its handles, in every frame around the release, and stays there until the page is drawn again. Drawn and then resized right away, it behaves as on `main`: the old size during the drag, and the new size once the page is drawn again.
- Tests run against `main`'s source with the new tests in place:
  - The hand-back test and the refused-edit test fail on `main`.
  - The two drawn-shape tests fail with the hand-back alone (the earlier preview code restored), and pass with the full change.
- `cargo xtask parity`: passes.
- Real window, release build, driven with xdotool on Xvfb (X11) and under weston nested in Xvfb (Wayland):
  - Pin off: Rectangle, Oval, Line, Arrow, Polygon, Connected lines and Cloud each hand back to Select with the shape selected, and a drag moves it.
  - Draw a rectangle then drag it at once: after the drop it stays where it went, with no gap before the page redraws. During the drag the original also shows at its old place. That is `main`'s behavior for any comment drag (it happens the same with a rectangle drawn long before), not this change, and the comment-drag work on its own branch addresses it.
  - Handwriting: five pen strokes, one crossing the others; the pen stays picked.
  - Pin on: Rectangle, Line, Polygon and Oval each stay through two shapes.
  - Undo three steps and redo three steps from the keyboard: each step goes and comes back.
- The packaged test build was run as shipped: pen strokes, then a rectangle that hands back and moves.
- Not run: `cargo xtask ci` as a whole (`assets`, `layers`, `wasm`, `i18n-report`), other crates' tests (none changed), any screen reader, and KWin.

<<< KWIN 6 RESULTS >>>

## Accessibility

The hand-back changes the active tool away from the pointer, so it is announced through the live region (polite, translated English key). `one_shape_hands_back_to_select_with_the_shape_selected` checks that the status node carries the text and that the toolbar's Select button reports toggled. Focus does not move: it stays on the page, and keyboard use of the tools is unchanged. No new colors or controls. Not tested with a screen reader.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
