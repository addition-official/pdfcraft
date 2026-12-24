**Title:** ui: moving the pointer and an open Comments panel lay the window out once a frame

Moving the pointer, dragging and resizing no longer lay the whole window out twice in about every second frame, and an open Comments panel no longer does it while nothing happens.

Part of no issue; found through egui's "PERF WARNING: request_discard has been called N frames in a row" while resizing a rectangle comment.

## What the user saw

A debug build painted the warning while the pointer moved. A release build paints nothing, but does the same work. Measured in a release build of `main` (49dcfc2a1), one page open, pointer moving:

| Pointer | `main`: frames laid out twice | With this PR |
|---|---|---|
| over the page | 50% | 0% |
| over the page's lower left quarter | 50% | 1 frame, the first |
| over the whole window, a rectangle selected | 53 to 54%, up to 9 in a row | 0% |
| dragging the rectangle's corner | 50 to 51% | 0% |

Three runs of each, on the last commit. On `main` the second layout added 4.7 to 5.9 ms (median), so a frame laid out twice took 9 to 12 ms instead of 5 to 6. (Software rendering; the numbers are egui's passes only, without painting.)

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

Three existing tests counted frames against the test clock, which moves on with every extra run, so they had come to depend on the extra runs. They check the same things, as strictly, and pass with and without the fix:

- `xfa_enter_and_exit_scripts_run_whenever_the_focus_moves` lets the earlier cards run out first, so the card it finds is the one it caused.
- `the_progress_card_shows_the_stage_and_cancels` takes one more frame. Cancel ends the card, and the run's new one shows a frame after it is posted, as on `main` when a frame runs once.
- `reduce_file_size_doesnt_ask_while_a_run_is_going` lets the run's own announcement end first, then steps until the refusal is announced, by its exact text.

## Verification

Ran, on Linux:

- `cargo fmt --check`, `cargo clippy -p pdfcraft-ui-egui --all-targets -- -D warnings`.
- `cargo test -p pdfcraft-ui-egui`: 711 unit and 1928 integration tests, and the crate's other test programs, pass (1 and 9 ignored).
- A release build in a real window under Xvfb and under weston: fast sweeps, a slow line, small jiggles and a corner drag, on a plain and a busy page, at 100% and 200%, light and dark. 16 recordings, 12,261 frames, the whole window checked by script: nothing changed away from the pointer except the dragged rectangle. One layout rerun is logged per session; four of the same sessions on `main` log 290 to 401.
- 14 screenshots compared with `main` (the ends of those sessions, hovering a comment, hovering added text, a floating Comments panel, undo and redo, a resized window, switched tabs): identical pixel for pixel.

- On KWin 6 with GPU rendering: 25 s of the same pointer movement logged 5 reruns instead of 61, on a plain and on a heavy page, with the same picture and no panic.
- Merged with `main` at fa0281a6c: it compiles, clippy is clean, and the crate's tests pass (711 unit, 1936 integration).

The window recordings, the screenshots and the KWin run used a build from before the last two commits, which change only tests and a lint attribute.

Did not run: Windows, macOS, a screen reader, and `cargo xtask` beyond `parity` and `layers`, which pass.

To count reruns: `RUST_LOG=info,craft_ui::rerun=debug`, then count the lines with "asks for a rerun".

## Accessibility

The Comments header's buttons, their names and order do not change. The badge still takes no pointer input or focus. No announcement is lost.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
