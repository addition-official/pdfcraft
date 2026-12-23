# Title

comments: a press where a handle's resize cursor shows resizes by that handle

# Body

With Select and a comment selected, the pointer shows a handle's resize arrows within a few points of that handle, but a press there only resized when it was within about two points of the handle's centre. A little further inside it moved the comment instead, and a little outside it did nothing. Now a press anywhere the pointer shows a resize cursor resizes by that handle, and anywhere it shows the move cursor moves the comment.

No issue is filed for this; it was found while testing comment drags on a real machine. Measured there on an unfilled rectangle at 77% zoom: pressed 2 to 8 points inside the bottom-middle handle's centre and dragged, it moved, while the cursor showed the up-and-down resize arrows up to 6 points in. Pressed 5 points outside a handle, nothing happened. `main` behaves the same.

**Cause.** The cursor and the press measure "near a handle" with two different distances:

- The cursor over a comment comes from the comment's page part (`bridge::parts`). It asks the annotation tool for the cursor within the theme's hit reach (`Env::hit_reach`, "how far from a handle, point or edge a press still takes it").
- The press goes to craft-libs' `AnnotateTool`, which hits the comment within the tool host's press slop (`ToolContext::slop`, "the least movement that makes a press a drag"). That is narrower.

So between the two distances the cursor promised a resize that the press didn't make. The press with the narrower distance is in craft-libs (`review/src/ui/annotate/tool.rs`, `read`); changing it there would change every app's annotation hit, so this PR leaves it and makes PdfCraft's press match the cursor PdfCraft shows.

**What changed.**

- `CommentsTool` (`tools/comments/tool.rs`) gets the theme's hit reach (`reach`). Under Select, a press within that reach of a handle of the selected comment, or of a comment, that the annotation tool would not take as that is handed to the tool on it: at the handle, or at the nearest point of the comment's box. The rest of the gesture is handed on by the same offset, so the edge follows the pointer exactly from where it was pressed, with no jump. A press the tool already takes the same way is left as it is, and so is one on another comment.
- The tool's own cursor (where no comment part is under the pointer, such as just outside a handle) is that of what a press there takes, within the same reach.
- The offset lives in `CommentView::reach_offset` for the gesture; `PageToolCx::hit_reach` carries the reach from the canvas.

**Tests.**

- `comments::a_press_near_a_handle_does_what_the_cursor_there_shows` (new): every handle of an unfilled rectangle, pressed 0 to 8 points inside and outside its centre and dragged outwards. Where the pointer shows that handle's resize cursor, that handle's edges move by exactly the drag and the others not at all; where it shows the move cursor, the whole box moves with the pointer; elsewhere nothing changes. Within 4 points of a handle the resize cursor must show. It fails on `main` and passes with this change.

**Verification.**

- Ran, all passing: `cargo fmt --check`; `cargo clippy -p pdfcraft-ui-egui --all-targets -- -D warnings`; `cargo test -p pdfcraft-ui-egui` (681 unit and 1909 integration passed, 9 ignored as on `main`).
- In the app, on a test build of this change together with other pending comment changes, on a virtual display (software rendering): a drawn rectangle's bottom-middle and bottom-right handles pressed 6 points outside to 8 points inside, each press dragged 24 points, the cursor before each press and what the drag did read from a per-frame trace of that test build. Without this change, 5 presses at each handle showed the resize cursor and moved the rectangle; with it, every press that showed a resize cursor resized by that handle and every one that showed the move cursor moved it. Drags of comments were checked again on that build (repeated moves, resizes, Esc, focus loss, undo, under X11 and a nested Wayland compositor): no change.
- Not run: `cargo xtask ci`, `cargo xtask wasm`, other crates' tests (none changed), other platforms, a real GPU. `parity/` is unchanged: no feature entry covers resizing comments by their handles.

## Accessibility

No new controls, keys, focus moves or text: a press is taken where the pointer already showed it would be. Nothing in the accessibility tree changes.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
