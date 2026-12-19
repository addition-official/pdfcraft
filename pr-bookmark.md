A new bookmark goes to the page the page box shows, instead of an earlier page whose bottom strip is left at the window's top, or the page of a text selection that has since scrolled away.

No issue: reported by a PdfCraft user on Ubuntu.

**What the user saw.** With the bottom fifth of page 9 still at the top of the window and page 10 filling the rest, the page box showed 10, but New Bookmark (⌘B) made a bookmark to page 9, near its bottom. Following such a bookmark later showed only that strip of page 9 with the page box at 9; scrolling one line then made it 10. After the first fix, the same thing still happened on some pages: those where text had been selected on page 9 before scrolling down.

**Cause.** `bookmark_position` (`crates/ui-egui/src/canvas/navigation.rs`) took the page crossing the window's top edge, while the page box shows the current page (`view.current`). Any strip of the earlier page over the 1-pixel sliver threshold (#5636) won. And a text selection decided first wherever it was: one left on page 9 sent the bookmark there after the reader had scrolled on to page 10.

**What changed.**
- A new bookmark now goes to the current page, the one the page box shows: at its top when its top shows, else where the window's top crosses it, as before. The page at the top edge stands in only while the current page isn't laid out on screen.
- A selection still decides where the bookmark goes (#3865) when it starts on the current page. A selection that starts on another page no longer takes the bookmark off the page the page box shows.
- The change is limited to `bookmark_position`; the page box's own choice of the current page is unchanged.

Related, not changed here: #9809 and #9656 reuse `bookmark_position` for the reading position, and would follow the page box too; #7273 changes how the current page is chosen in a two-page spread; #5615 names a bookmark made with text selected after the selection (the same selection path, a different change).

**Tests** (`crates/ui-egui/tests/it/bookmark_position.rs`):
- `a_new_bookmark_goes_to_the_page_the_page_box_shows_not_a_strip_left_at_the_top`: with a strip of page 2 at the window's top and page 3 filling the rest, the page box shows page 3 and a new bookmark goes to page 3 at its top. Fails without the change (page 2), passes with it.
- `a_selection_on_another_page_does_not_take_a_new_bookmark_from_the_page_the_page_box_shows`: 20 Letter pages at 178.1%, text selected on page 9, scrolled so a strip of page 9 shows at the top and the page box shows 10; a new bookmark goes to page 10. Fails without the change (page 9), passes with it.

**Verification.**
- `cargo test -p pdfcraft-ui-egui --test it bookmark`: 26 passed (the existing `bookmark_position` tests, including the two-page spread one and the selection ones, unchanged and passing).
- `cargo test -p pdfcraft-ui-egui`: all passed (659 unit, 1866 integration with 9 ignored as on main, and the other targets).
- `cargo clippy -p pdfcraft-ui-egui --all-targets -- -D warnings`: clean. `cargo fmt --check`: clean.
- Manual, in the app on Linux (X11) and by the reporter on Ubuntu: both cases above, and plain bookmarks on several pages at different zooms.
- Not run: other crates' tests; Windows and macOS.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01CQbN3QTe5Zvpz2KvTRWw37
