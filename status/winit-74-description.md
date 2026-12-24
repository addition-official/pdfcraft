Title: Wayland: let a window that draws its own frame keep a band for its shadow

On Wayland, an app that draws its own title bar can now have a window shadow, and the compositor still snaps, tiles and maximizes the window by its visible edge.

### What users saw

A window without decorations gets no shadow from the compositor, so an app with its own title bar was a flat rectangle next to windows with a shadow. An app could not add one itself: winit told the compositor that the whole surface is the window, so any room left for a shadow counted as window when snapping, tiling and maximizing.

### Cause

`xdg_surface.set_window_geometry` exists to tell the compositor where the visible window lies inside its surface. winit always set it to the whole surface.

### What changed

- `WindowExtWayland::set_client_inset(inset)` keeps a band of that many logical pixels around the window for its shadow, and `client_inset()` returns the band in effect. The default is 0; X11 ignores it. The window has to be transparent.
- Window state: the window geometry leaves the band out, the sizes the compositor asks for get it added back, and the minimum and maximum sizes and the suggested bounds are for the window without it. The size limits are sent again whenever the band in effect changes. A length of 0 stays 0 (no limit), and with no band the size limits are sent as before.
- The band is off while the window is maximized, fullscreen, tiled on any edge, or decorated by winit's frame or by the compositor.
- Pointer and touch: when the band comes or goes, the content moves on its surface, but a compositor may send no motion for a pointer or finger that stays still, so the next click landed one band off. winit now moves those positions with the window's edge and reports them as `CursorMoved` and `Touch` with `TouchPhase::Moved`. The event loop owns the pointers and touch points, so it applies each move, once: after a configure, before it takes in pointer or touch input, and before it delivers events.
- A seat that loses its touch capability forgets the fingers that were down.
- `set_client_inset` and `set_decorations` ask for a redraw when they move the window geometry, as it applies with the next commit.
- Changelog entry, API docs and a `PATCHES.md` row (W61).

Between a change of the band and the commit that applies it, a position from the compositor may still be for the old geometry. It is reported as it came, and the next one is right again; a comment in the code says so.

### Tests

`seat/tests.rs` drives the real event handlers through a socket pair with a small compositor written in the test, with no new dependency. These tests skip where libwayland-client is missing, and a panic in the compositor thread fails the test instead of hanging it.

- Touch and pointer: `touch_points_and_the_pointer_follow_a_band_the_application_changes`, `a_configure_after_a_setter_moves_a_touch_point_by_its_own_change_only`, `touch_points_follow_a_band_that_winits_frame_takes_off_and_gives_back`, `a_touch_screen_that_goes_away_takes_its_points_along`
- Size limits, redraw and decorations: `the_size_limits_leave_out_the_band_in_effect`, `a_size_without_a_limit_stays_without_one`, `a_setter_that_moves_the_window_geometry_asks_for_a_redraw`, `a_window_the_compositor_decorates_has_no_band`

`seat/pointer/mod.rs`: `a_resting_pointer_follows_the_window_when_the_band_goes_and_comes_back`, `a_position_from_the_compositor_replaces_the_moved_one`, `nothing_moves_without_a_pointer_or_a_change`, `the_move_is_in_logical_pixels`.

`window/state.rs`: `the_window_edge_lies_inside_the_band`, `without_a_band_the_geometry_is_the_surface`, `the_geometry_stays_inside_any_surface_with_at_least_a_pixel`, `configured_sizes_limits_and_the_geometry_agree`, `suggested_bounds_get_the_band_as_sizes_do`, `bounds_arithmetic_does_not_overflow`, `a_window_tiled_on_any_edge_has_no_band`, `band_arithmetic_does_not_overflow`.

### Verification

On 4c946113, in a Linux container:

- `cargo test --lib`: 239 passed. The `seat/tests.rs` tests repeated 100 times: no failure.
- `cargo test --lib --target i686-unknown-linux-gnu`: 239 passed. There is no 32-bit libwayland-client in the container, so the `seat/tests.rs` tests skipped themselves there.
- `cargo clippy --all-targets -- -D warnings` with all features, with Wayland only and with X11 only: passed.
- `cargo doc` with warnings denied, `cargo +nightly fmt --check` and `typos`: passed.
- Merged locally with `craft/0.30.13` at fc469f9b: no conflicts, 256 tests passed, clippy with all features passed.
- A test window on KWin 5.27 (nested, software drawing), at scale 1 and 2, with KWin's fake touch input: with a finger down, `set_decorations(true)`, `set_decorations(false)` and a new band each report one move by the change, and the size limits follow in the protocol log. Under KWin's own title bar the band stays off.
- The same window on KWin 5.27 at scale 1 and 1.5 with a mouse that stays still: 8 of 8 double-clicks on the title bar maximize and restore it; also a button held while the band changes, and fullscreen.

On earlier commits of this branch, in PdfCraft: maximize, restore, resize and move on weston and nested KWin 5.27, and tiling to a half on labwc (square, no shadow, exactly half).

<<< KWIN 6 RESULTS >>>

Not tested: a physical touch screen, GNOME, Sway and other tiling compositors, Windows and macOS (no code changes there).

🤖 Generated with [Claude Code](https://claude.com/claude-code)
