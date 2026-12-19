# Title

ui-panels, ui-patterns: a dragged dock panel moves itself and the layout shows the drop live (opt-in)

# Body

Dragging a panel, a tab group, a dock column or a floating window now moves the thing itself, and the dock shows the layout the drop will make before the button goes up. Off by default: an app turns it on with `DockConfig::live_drag(true)`.

**What users saw.** While a panel was dragged by its tab, a group by its bar, or a floating window by its title row, the panel stayed where it was and only an outline ghost marked where it would land. Whether neighbours would shrink, whether a column would close or an empty dock open, showed only after the release.

**What changed.** With `DockConfig::live_drag` on:

1. The dragged unit lifts out with its real contents, at its size, as a floating window (the theme's floating-window shadow and corners) above everything. The point pressed stays under the pointer, as far from the unit's top-left as it was pressed, so a column grabbed by its title lifts with its title under the pointer although the window is far shorter than the column (a press lower than the lifted unit reaches takes the title row). It takes neither the pointer nor a drop, so the spots under it work as under a moving window.
2. The layout closes up where it was, as without the unit.
3. Over a spot where a release docks it (a side of a group, a seam, a column edge, a layout edge, the band that opens a new dock, a tab strip), the area shows the layout that drop makes: the drop target's own dry run of the drop's `Action`, applied to a copy and shown instead of the workspace. The unit eases into the exact rect it will take. Leaving the spot takes the preview back. The spots stay those of the layout without the unit, kept from the pass that showed it lifted, so a preview never moves the spot it shows.
4. While a unit is lifted, a side with no dock catches the drop from half a dock column's width (`size.dock.column`), not only the standard band at the very edge.
5. A release makes exactly what the last pass showed (the drop target reads the shown value; it never works the drop out again): the drop shown, a float where the unit showed, or nothing over the place it came from. This holds for a release outside the window too.
6. Escape, focus loss and a replaced workspace change nothing; the passes of a drag write nothing to the workspace.
7. Motion uses the theme's move token and snaps with reduced motion. Where a release would put the unit is announced politely (new `DockWords::drag_*`, English only). Keyboard dock commands are unchanged.

A drag out of a collapsed column's icons, of a unit that may not move, or of a unit in an OS window keeps today's ghost. Tearing a unit out of the app window into an OS window of its own is not part of this. Document tabs inside a panel (#7251) are untouched.

Where it lives: `docking::live` (ui-panels) is the model side (lift, spot preview, release action) and `DockDropTarget::live` makes the shown drop; `DockArea` (ui-patterns) shows the preview workspace, the lifted window and the eased unit, and reports the layout a release makes in `DockAreaOutput::previewed`; ui-contract gains `DropMark::Shown`, a mark the ghost does not paint. Everything new is additive; nothing public changed shape. With the option off the area takes no new path: the existing docking tests pass unchanged.

**For hosts.** A host that places surfaces of its own from `DockAreaOutput::columns` (a tool strip beside the page, say) sees the previewed columns during a preview. To place them the way the release will, it reads which side a panel is on from `DockAreaOutput::previewed` when that is `Some`, not from its own workspace; otherwise a surface placed by the real layout's sides can stand over a previewed column until the release.

**Cost of a preview.** A held preview, lifted or over a spot, runs one pass a frame and asks for no repaint (`a_held_preview_runs_one_pass_a_frame_and_asks_for_no_repaint`, full and reduced motion). The frame on which the preview changes (entering or leaving a spot) runs a second pass, as any layout change does: the dock's kept layout transcripts no longer match their extents. Easing frames repaint until the unit is in place.

**Tests.**

- `ui-patterns/tests/it/docking/live_drag.rs`, one behavior test per point above: lift and follow, close up (`a_dragged_tab_lifts_follows_the_pointer_and_the_column_closes_up`), group bar and title row, with the press keeping its place on a group far shorter lifted than docked (`a_group_by_its_bar_and_a_window_by_its_title_row_lift_and_follow_the_pointer`; that check fails without the fix), preview equals result (`over_a_spot_the_dock_shows_the_drop_and_the_release_makes_exactly_it`), leaving a spot, easing and reduced motion, the empty dock band (fails with the band at its old width), release off every spot and outside the window, Escape, focus loss and release at home, reorder in its own strip, announcements, and the option off.
- Chaos, model side (`ui-panels/tests/it/live_chaos.rs`): 10,000 seeded runs of random lifts, spots and releases on six layout shapes (splits of tab groups, a dock of stacked groups beside a canvas, two docks of several columns, floating windows, an empty dock, windows only) under four permission sets, walking each layout through the drops it makes. After every step: every panel exactly once, `Layout::validate`, the drop shown equals the action applied to the real layout, and home means no change.
- Chaos, through the area (`ui-patterns/tests/it/docking/live_chaos.rs`): seeded random drags from tabs, group bars and floating title rows on five layout shapes and one run with full motion, along random paths with pauses, ending with a release anywhere (also outside the window), Escape or focus loss, then the button let go. After every drag: no drag runs on, every panel once, a valid layout, a cancel leaves the layout as it was, and a release makes the layout the last pass showed with every docked panel where that pass showed it. CI runs 40 drags per shape (a drag through the area costs about a second in a debug build); `CRAFT_LIVE_CHAOS_DRAGS` runs more. It found three bugs while this was written, fixed here: a drop on a floating window lost during the preview, a stale preview workspace after "home", and a release outside the window that ignored the preview. It found no crash, so nothing went into a hostile-input sweep. It also shows a dock behaviour this PR does not change: some drags outlive an Escape (5 to 19 of about 60 Escapes per shape over 315 drags, the same with `live_drag` off; first case: seed 50051 on the two-column shape). The test then treats the release as the drag's release. Worth an issue of its own.
- `an_area_on_a_layer_of_its_own_shows_the_drop_live`: an area an app shows inside a layer of its own previews too (found in a real window; fails without the fix).
- `a_held_preview_runs_one_pass_a_frame_and_asks_for_no_repaint`: a held preview settles in one pass a frame and stays settled.
- `a_title_row_drag_ends_when_the_window_loses_focus`, `escape_ends_a_title_row_drag`: a floating window's title-row drag, whose window the live drag stops drawing, still ends on focus loss and on Escape, live or not.

**Verification.**

- `cargo fmt --check`, and `cargo clippy -p <crate> --all-targets -- -D warnings` for craft-ui-contract, craft-ui-panels and craft-ui-patterns: clean.
- `cargo test -p craft-ui-panels`: 629 passed (628 existing, unchanged, and the model chaos test).
- `cargo test -p craft-ui-patterns`: 1221 passed (1198 existing, unchanged, and 23 new).
- `cargo test -p craft-ui-contract`: the `it` binary aborts with a stack overflow in `body::nesting::sixteen_nested_containers_show_on_a_440_kib_stack_on_linux`, on unchanged `main` too (debug build). With that test skipped, both `main` and this branch pass the same 1609.
- A long local chaos run, `CRAFT_LIVE_CHAOS_DRAGS=400`: 2,400 drags through the area on the six runs, all checks passed.
- A real window, X11 (Xvfb) and Wayland (weston), light and dark themes: PdfCraft `main` built against this change ported to the craft-libs revision PdfCraft pins, with `live_drag` turned on and the tool strip placed from `previewed` (both local changes to PdfCraft, not part of this PR). That build also carries #9729 (a titled dock header drags its group), so a panel drags by its title there; the two work together. Dragging "All tools" by its title: it lifts with its title under the pointer and the left side closes up; at the edge of the Comments column the page narrows and "All tools" settles beside Comments; the release puts it exactly there; dragged back, the empty left side catches it about half a column in from the edge; Esc during a preview puts everything back. Every frame of a held preview was compared with the frame after the release, pixel by pixel: identical but for the mouse pointer and a tooltip, with nothing overlapping. egui's "request_discard" warning never showed during a drag; in PdfCraft it shows after any layout change, with or without a drag (opening Comments, switching the theme).
- Not run: a screen reader, Windows, macOS, and other apps' docks.

## Accessibility

The lifted unit is a floating window of the same controls, so its nodes keep their roles and names; it takes no pointer while it moves. Where a release would put the unit is announced through the polite live region whenever that changes (`where_a_release_would_put_the_unit_is_said_when_it_changes` checks the announcements). Keyboard docking (the dock commands) is unchanged. The motion snaps with reduced motion (`the_unit_eases_into_its_place_and_is_there_at_once_with_reduced_motion`). No screen-reader run was made.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
