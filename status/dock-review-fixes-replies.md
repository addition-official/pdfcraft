# Replies for storytold/craft-libs#9981 (CodeRabbit review)

## 1. crates/ui-panels/src/docking/dock_column.rs:415 (release uses a stale position)

Good catch, fixed in 68aabfbbfe. Letting go now decides by where the pointer was released, not by where the last drag left it, so a pointer that moves back out and lets go in the same pass keeps the column open. A new test (`a_column_moved_back_out_and_let_go_in_one_pass_stays_open`) covers it.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

## 2. crates/ui-panels/src/docking/dock_column.rs:713-714 (stale "about to close" mark while snapping is off)

Fixed in cb8afa60da, in the same spirit as the suggestion: while the edge does not snap, the column clears its "about to close" mark, so turning snapping back on and letting go right away closes nothing. A new test (`a_column_whose_gesture_went_off_while_held_does_not_close_when_it_comes_back`) covers it.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

## 3. crates/ui-patterns/src/patterns/dock/area.rs:3155 (permission check misses hidden panels)

Fixed in 7060b786b5. Collapse is offered only when every panel of the whole column collapses, hidden ones included; otherwise the edge closes the shown panels as before. A new test (`a_hidden_panel_that_does_not_collapse_keeps_the_column_from_offering_to_collapse`) covers it.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

## 4. Review summary (architecture note: hint and action can disagree if the host changes policy mid-drag)

Fixed in d0363a85f5. The column now remembers what its hint announced. If the host changes it while the edge is held, the column shows and announces the new hint, and a release before that closes nothing. The dock acts on the same action it gave the column in that pass. Two new tests (`letting_go_does_only_what_the_hint_said`, `a_held_column_announces_what_its_edge_does_when_the_host_changes_it`) cover it.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

## PR description additions

The PR body itself could not be read from here, so match these to the existing list's wording if needed. Add under "Tests" (all in `crates/ui-patterns/tests/it/docking/edge_close.rs`):

- `a_column_moved_back_out_and_let_go_in_one_pass_stays_open`: a pointer moved back out and let go in one pass keeps the column open.
- `a_column_whose_gesture_went_off_while_held_does_not_close_when_it_comes_back`: a gesture the host turns off and on again while held closes nothing on release.
- `a_hidden_panel_that_does_not_collapse_keeps_the_column_from_offering_to_collapse`: a hidden panel that does not collapse keeps the edge from offering to collapse the column; it closes the shown panel instead.
- `letting_go_does_only_what_the_hint_said`: a host policy change at release does not close a column whose hint said it collapses.
- `a_held_column_announces_what_its_edge_does_when_the_host_changes_it`: a policy change while held shows and announces the new hint, and letting go does what it says.

Add under "Verification":

- `cargo fmt --check`, `cargo clippy -p craft-behavior -p craft-ui-panels -p craft-ui-patterns --all-targets -- -D warnings` and `cargo test -p craft-ui-panels -p craft-ui-patterns -p craft-behavior` pass on d0363a85f5. Each new test was checked to fail with its fix removed.

# Second review (on d0363a85f5)

## 5. crates/ui-patterns/src/patterns/dock/area.rs:3160 (opt-in checked only on shown panels)

Fixed in 42044248c3. The edge now snaps only when every panel of the whole column asks for it, hidden ones included, so a hidden panel that did not opt in turns the gesture off. A new test (`a_hidden_panel_that_does_not_opt_in_or_close_keeps_the_edge_from_closing_the_column`) covers it, and the hidden-panel collapse test now opts its hidden panel in.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

## 6. crates/ui-patterns/src/patterns/dock/area.rs:3390 (hidden panels survive a close)

Fixed in 4580772176. Letting go now closes every panel of the whole column, hidden ones included, so none comes back alone later. Close is offered only when every one of them can close. Covered by `closing_a_column_by_its_edge_closes_its_hidden_panels_too` and a "does not close" case in the test above.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

## PR description additions (second review)

Add under "Tests":

- `a_hidden_panel_that_does_not_opt_in_or_close_keeps_the_edge_from_closing_the_column`: a hidden panel that does not ask for the gesture, or does not close, keeps the edge from closing the column.
- `closing_a_column_by_its_edge_closes_its_hidden_panels_too`: letting go closes the column's hidden panels along with the shown ones.

Replace the "Verification" line with:

- `cargo fmt --check`, `cargo clippy -p craft-behavior -p craft-ui-panels -p craft-ui-patterns --all-targets -- -D warnings` and `cargo test -p craft-ui-panels -p craft-ui-patterns -p craft-behavior` pass on 4580772176. Each new test was checked to fail with its fix removed.
