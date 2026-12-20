# Escape and dock drags: what was found

Short version: there is no Escape bug in the dock. Both failures seen so far come from how the tests sent the key, not
from the app.

## 1. The "about one Escape in five" seen in the seeded chaos runs

Cause: the tests pressed Escape and never let it up. The key stage
(`crates/ui-contract/src/runtime/keys/input.rs`, the `KeyEvent::Press` arm: "a key already down is a repeat, as egui
reads it, whatever the platform said") then read the next Escape of the run as a repeat of a key still held down. A
repeat cancels nothing (`route_escapes` counts only presses that are not repeats). A focus loss clears the held keys,
which is why it depended on the earlier drags of the run.

How it was pinned down: a temporary trace in the Escape gate of `crates/ui-contract/src/runtime/frame.rs` showed, for
the failing drag (seed 50051, salt 5), a running session, not delivering, with a captured press, and
`cancels_press == false`. A trace in the key stage then showed that Escape classified as `repeat: true`, although the
test sent `repeat: false`.

Fix (tests only, on the PR branch): the chaos test and the live drag tests now send Escape down and up, and the chaos
test asserts that every Escape ends the drag while the button is held. With that, every Escape in the runs cancels
(6 shapes, 60 and 315 drags per shape).

A real keyboard always sends the key-up, so people do not hit this. Whether the key stage should trust the platform's
`repeat` flag over its own held-key table is a separate question for the key stage, not the dock.

## 2. Escape not cancelling in a manual run under Xvfb

Cause: under Xvfb with no window manager, clicking the app does not give it keyboard focus, so no key reaches it at all
(checked: Ctrl+K opens nothing either). The drag then runs on, and the release makes the drop. After
`xdotool windowfocus --sync <window>` both work: Escape restored the layout in 6 of 6 tries of that exact sequence
(press on the "All tools" title, drag to the middle of the page, hold 1.5 s, Escape, release).

To reproduce the failure: start the app under Xvfb, do not call `windowfocus`, then run the sequence above.

## Test added

`escape_while_held_then_the_release_changes_nothing` (crates/ui-patterns/tests/it/docking/live_drag.rs): a tab and a
group by its bar, lifted over the canvas (where a release floats) and over a spot (where a release docks); Escape while
the button is held ends the drag, and the release after it changes nothing.
