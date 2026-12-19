# Escape sometimes does not cancel a dock drag (pre-existing, craft-libs)

Not caused by `DockConfig::live_drag`: it happens at about the same rate with the option off. Not fixed in the live
drag PR; this note is for a fix of its own.

## What happens

During a tab drag (`PanelDrag`) or a group drag (`GroupDrag`) in a `DockArea`, Escape is pressed while the mouse
button is still held. Usually the drag ends and nothing changes. Sometimes the drag keeps running after the Escape,
and letting go of the button then makes the drop: the panel moves although the person cancelled.

## How often

Seeded runs of the chaos test, 315 drags per layout shape, each ending with a release (80%), Escape then release
(10%) or focus loss then release (10%). Drags still running after the Escape frame:

| Shape (salt) | `live_drag` off | `live_drag` on |
| --- | --- | --- |
| six runs, per run | 5, 19, 14, 12 of about 60 | 12, 13, 15, 16, 18 of about 60 |

So roughly one Escape in five, independent of the option. A fresh fixture with the same layout and the same pointer
path cancels correctly: the state that leads to it builds up over earlier drags.

## Reproduce

Branch `claude/live-panel-drag` of addition-official/craft-libs (the test exists there; nothing in it is needed for
the bug itself, which also shows with the option off).

1. In `crates/ui-patterns/tests/it/docking/live_chaos.rs`, in `run`, use `DockConfig::default()` instead of `live()`
   for the bed, and skip the "release makes what the drag showed" checks (they need a preview).
2. Just after the Escape frame of `End::Escape`, check `drag::active::<PanelDrag>(ctx)` / `drag::active::<GroupDrag<usize>>(ctx)`.
3. Run `CRAFT_LIVE_CHAOS_DRAGS=60 cargo test -p craft-ui-patterns --test it -- docking::live_chaos::chaos_on_two_columns`.
4. Seed 50051 (salt 5, the "two columns and an empty dock" shape, drag 52) is the first case: a tab drag of panel 3
   from (743.7, 344.0), moved in 4 steps toward (323, 65) with a 0.2 s pause there, then in 2 steps toward (300, 369),
   then Escape. The drag is still active after the Escape frame; the release that follows moves panel 3 out of its
   group. Layout before that drag: start dock empty; end dock with one column of `[1]` over `[2, 3]`; canvas `[9]`;
   one floating window `[4]` at (163.9, 168.3)-(503.9, 237.3).
5. Replaying only that drag on a fresh fixture (`probe` test with the same layout and path) cancels correctly, so
   keep the earlier drags of the run.

## Suspected cause

Escape cancels a drag only in `crates/ui-contract/src/runtime/frame.rs`:

    let dragging = drag::running(&ctx) && !drag::delivering(&ctx);
    let escapes = keys::begin(&ctx, pointer::press_captured(&ctx) || dragging);
    if escapes.cancels_press { pointer::cancel_press(..); if dragging { drag::cancel(&ctx, CancelReason::Escape); } }

So the Escape is lost when, at that moment, `dragging` is false and no press is captured, while the session still
lives. The likely way there is a session the runtime already counts as released or waiting for delivery
(`Session::released`, `local_release` in `crates/ui-contract/src/runtime/drag.rs`, set in `end_pass` when it reads the
button as up), or a press arena that lost the press (`sweep_undrawn` in `crates/ui-contract/src/primitives/sensing.rs`)
while the drag session itself runs on. Earlier drags in the run each end with a release, an Escape plus release, or a
focus loss plus release, which is the history that seems to matter. Worth checking first: what `drag::running`,
`drag::delivering` and `pointer::press_captured` return in the Escape frame of seed 50051.

A fix should come with that seed (or a reduced replay of the drags before it) as a test that fails without it.
