# Title

comments: a press where a handle's resize cursor shows resizes by that handle

# Body

With Select and a comment selected, the pointer shows a handle's resize arrows a few points around that handle, but a press there only resized within about two points of its centre: a little further inside it moved the comment, and a little outside it did nothing. Now a press wherever a handle's resize cursor shows resizes by that handle. `main` behaves the same as before this change.

**Cause.** The cursor and the press measure "near a handle" with different distances. The cursor over a comment comes from its page part (`bridge::parts`), which asks for it within the theme's hit reach (`Env::hit_reach`, "how far from a handle, point or edge a press still takes it"). The press goes to craft-libs' `AnnotateTool`, which takes a handle within the tool host's press slop (`ToolContext::slop`, the movement that makes a press a drag), which is narrower. The narrower distance is in craft-libs (`review/src/ui/annotate/tool.rs`, `read`); changing it there would change every app's annotation hits, so this change makes PdfCraft's press match the cursor PdfCraft shows.

**What changed.**

- Under the Select tool, a press within the reach of a handle of the selected comment, that the annotation tool wouldn't take as that handle, is handed to the tool on the handle, if the tool takes that same handle there (two handles closer than the slop, such as a polygon's points, can make it take another; then the press is the tool's own, as on `main`). The rest of the drag is handed on by the same offset, so the edge follows the pointer from where it was pressed, with no jump (`reached_handle`, `tool.rs`).
- The reach is the theme's hit reach, but no more than a quarter of the shorter side of the comment's box, and never less than the press slop (`handle_reach`). So the middle of a small comment still moves it.
- The cursor uses the same reach: the page part's (`select_cursor`) and the tool's own where no part is under the pointer, such as just outside a handle.
- Only handles. A press near a comment's body is taken as before (on `main` the cursor doesn't show the move cursor outside a comment either), and so is every press under the Fill & Sign tools.
- `PageToolCx::hit_reach` carries the reach from the canvas; `CommentView::reach_offset` keeps the offset for the drag.

**Tests.** In `crates/ui-egui/tests/it/comments.rs`:

- `a_press_near_a_handle_does_what_the_cursor_there_shows` (new): every handle of an unfilled rectangle, pressed from 8 points outside to 8 points inside its centre and dragged outwards. Within the theme's hit reach the pointer shows that handle's resize cursor; where it does, that handle's edges move with the pointer and the others don't; where it shows the move cursor, the whole box moves; elsewhere nothing changes. It fails on `main`.
- `a_press_is_handed_to_a_handle_only_where_the_tool_takes_that_handle` (new, unit): two polygon points closer than the slop; a press within the reach of the second isn't handed to it.
- `a_small_comment_moves_by_its_middle_and_resizes_by_its_handles` (new): a small box moves by a press in its middle, as its cursor shows, and resizes by a press on each handle. It fails on the earlier version of this branch.

**Verification.**

- Ran: `cargo fmt --check`; `cargo clippy -p pdfcraft-ui-egui --all-targets -- -D warnings`; `cargo test -p pdfcraft-ui-egui`. All passed. On this branch merged with the current `main` and #10967: clippy, the comments integration tests and the `pdfcraft-ui-egui` unit tests passed.
- In a real window, on a test build of this change with the current `main` (release profile): with Select, the bottom-middle and bottom-right handles pressed from 6 points outside to 8 points inside and dragged; from 6 outside to 6 inside each resized by that handle, its other edges still, and further in the press moved the box. A small box pressed in its middle moved. An earlier test build with a per-frame trace showed the cursor before each press matching what the drag did.
- <<< KWIN 6 RESULTS >>>
- Not run: `cargo xtask ci`, `cargo xtask wasm`, other crates' tests (none changed), other platforms. `parity/` is unchanged: no feature entry covers resizing comments by their handles.

## Accessibility

No new controls, keys, focus moves or text: a press is taken where the pointer already showed it would be. Nothing in the accessibility tree changes.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
