**Title:** ui: moving the pointer and an open Comments panel lay the window out once a frame

Moving the pointer, dragging and resizing no longer lay the whole window out twice in about every second frame, and an open Comments panel no longer does it while nothing happens.

Part of no issue; found through egui's "PERF WARNING: request_discard has been called N frames in a row" while resizing a rectangle comment.

## What the user saw

A debug build painted the warning while the pointer moved. A release build paints nothing, but does the same work. Measured in a release build of `main` (49dcfc2a1), one page open, pointer moving:

| Pointer | `main`: frames laid out twice | With this PR |
|---|---|---|
| over the page | 50% | 0% |
| over the page's lower left quarter | 50% | 1 frame, the first |
| over the whole window, a rectangle selected | 53%, up to 7 in a row | 0% |
| dragging the rectangle's corner | 50% | 0% |

The second layout added 6.6 to 7.8 ms (median), so such a frame took 14 to 16 ms instead of 7 to 8, about a whole frame at 60 Hz. (Software rendering; the numbers are egui's passes only, without painting.)

## Cause

The framework measures the window's panels, keeps the result, and runs the frame again when the real run differs from it. Three places in PdfCraft always differed:

1. The Comments panel's header pushes its buttons to the end with a space that it left out when measured. The widths never agreed.
2. The page size badge is an egui `Area` of its own, but its card counted as new content of the page's panel.
3. The outline of the comment (or added text) under the pointer was shown as a widget in the flow. It takes no room there, so it was also never drawn.

## What changed

1. The header adds the same space when it is measured. It is offered the same room in both runs.
2. The badge's card runs in a `HostStyle` scope, which is outside the panel's measure. egui hides a new `Area` in the pass that finds its size, so that one frame asks for its second run itself, and the badge still shows in its first frame. On `main` it did so only by accident.
3. The two outline calls are removed, with the code that only fed them. Nothing on screen changes, since they never drew anything. Showing the outline instead (`show_at` the page area's rect) was tried: it blinks on a click, because it hides while the button is down, and added text gets it beside the thin frame it already has. If the outline is wanted, it is a change of its own.

No reruns are suppressed: a frame in which something really changes size still runs twice. craft-libs needs no change.

## Tests

- `comments::an_open_comments_panel_lays_the_window_out_once_a_frame`: one layout a frame at rest; the header's buttons are in their final places in the panel's first frame and in the first frame of each window width.
- `comments::moving_the_pointer_over_a_page_lays_the_window_out_once_a_frame`: one layout a frame beside a comment and over it.
- `content::moving_the_pointer_over_added_text_lays_the_window_out_once_a_frame`: the same for added text.
- `ui::page_size_hint_shows_in_place_at_once_and_lays_the_window_out_once_a_frame`: one layout a frame; the badge shows in the first frame, where it stays.

All four fail without the fix.

Three existing tests counted frames against the test clock, which moves on with every extra run, so they had come to depend on the extra runs. They check the same things and pass with and without the fix:

- `xfa_enter_and_exit_scripts_run_whenever_the_focus_moves` lets the earlier cards run out first, so the card it finds is the one it caused.
- `the_progress_card_shows_the_stage_and_cancels` gives the card's new text four frames instead of two.
- `reduce_file_size_doesnt_ask_while_a_run_is_going` finds its announcement in the status text when the one before it is still held there.

## Verification

@@VERIFY@@

## Accessibility

The Comments header's buttons, their names and order do not change. The badge still takes no pointer input or focus. No announcement is lost.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
