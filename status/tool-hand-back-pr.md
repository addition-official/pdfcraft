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
- `hand_back` (`editing.rs`) does the switch and announces it politely ("Back to the Select tool. The new comment is selected").
- A refused edit clears `tool_done`. Before, a pending hand-back survived the refusal, and the next successful edit switched tools and could say the wrong thing.
- A shape just drawn is painted from its points until its page is drawn again (`CommentView::settling`). The hand-back makes it easy to drag that shape at once, which showed two problems:
  - **Shown twice:** it appeared at its old place and where it was going.
  - **Vanishing:** any other edit (moving another comment, or the move itself) cleared it, so it went off screen until the redraw.

  The fix is `drawings_after`, adapted from the comment-drag work. It records the comment each drawing became, keeps the drawings through edits that leave them alone, and on a move shifts the drawing's points with it. In the overlay, a drawing taken again is painted under its own id, so the live edit carries it. Once main's drag layer is drawn, the drawing steps aside for it (`SignatureDrag::shows_move`).

No other tool's behavior changes, and the pinned behavior is unchanged.

## Tests

New `crates/ui-egui/tests/it/shape_hand_back.rs`:

- `one_shape_hands_back_to_select_with_the_shape_selected`: for each of the seven tools, unpinned, one shape gives Select. It also checks that the shape is selected, the announcement is in the tree, the toolbar's Select is toggled on, and a drag on the shape moves it without drawing another. Fails on `main`.
- `a_refused_edit_leaves_no_hand_back_for_the_next_one`: a refused edit, then an applied one, keeps the tool. Fails on `main`.
- `a_shape_dragged_right_after_it_is_drawn_shows_once` and `a_shape_just_drawn_stays_while_another_comment_is_moved`, with the page's redraw held back: the shape shows once, where it goes, and stays. Both fail with the hand-back alone and pass with `drawings_after` and the overlay change.
- `a_shape_taken_right_after_it_is_drawn_is_drawn_where_it_goes_in_every_frame`: moved by its body and resized from a corner, with the redraw held back and one pass a frame, it shows once, where it goes, with its handles, in every frame of the drag and after the release.
- `the_hand_back_says_the_new_comment_is_selected_only_when_it_is`: a creation applied in a batch leaves nothing selected, and the announcement says only that the tool is Select.
- Unit tests in `tools/comments/tests.rs`: `a_just_drawn_shape_follows_the_edits_of_its_comment` (a move, a resize, a straight stroke centered on its flat axis, a batch), `a_pending_edit_is_painted_where_it_will_put_the_comment` (the frame of a release) and `only_a_shape_that_becomes_an_edit_settles_and_hands_back`.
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
- `cargo test -p pdfcraft-ui-egui` on the final commit: all pass (lib 714; `tests/it` 1940 with 9 ignored as before; the other test binaries pass).
- A slow page in a real window (1.2 million strokes), recorded at 30 frames a second: a rectangle drawn and then moved, or resized from a corner, right away shows once, where it goes, with its handles, in every frame around the release, its frame and handles with it, and stays there until the page is drawn again. Undo and redo take it back and bring it back.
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
