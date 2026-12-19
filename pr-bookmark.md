# Bookmark PR: copy and paste

## Title

```text
ui: a new bookmark goes to the page the page box shows
```

## Description

````markdown
A new bookmark goes to the page the page box shows, instead of an earlier page whose bottom strip is left at the window's top.

No issue: reported by a PdfCraft user on Ubuntu.

**What the user saw.** With the bottom fifth of page 9 still at the top of the window and page 10 filling the rest, the page box showed 10, but New Bookmark (⌘B) made a bookmark to page 9, near its bottom. Following such a bookmark later showed only that strip of page 9 with the page box at 9; scrolling one line then made it 10.

**Cause.** `bookmark_position` (`crates/ui-egui/src/canvas/navigation.rs`) took the page crossing the window's top edge, while the page box shows the current page (`view.current`). Any strip of the earlier page over the 1-pixel sliver threshold (#5636) won.

**What changed.** A new bookmark now goes to the current page, the one the page box shows: at its top when its top shows, else where the window's top crosses it, as before. The page at the top edge stands in only while the current page isn't laid out on screen. A selection still decides first, as before. The change is limited to `bookmark_position`; the page box's own choice of the current page is unchanged.

Related, not changed here: #9809 and #9656 reuse `bookmark_position` for the reading position, and would follow the page box too; #7273 changes how the current page is chosen in a two-page spread.

**Test.** `bookmark_position::a_new_bookmark_goes_to_the_page_the_page_box_shows_not_a_strip_left_at_the_top` (`crates/ui-egui/tests/it/bookmark_position.rs`): with a strip of page 2 at the window's top and page 3 filling the rest, the page box shows page 3 and a new bookmark goes to page 3 at its top. It fails without the change (the bookmark goes to page 2) and passes with it.

**Verification.**
- `cargo test -p pdfcraft-ui-egui --test it bookmark`: 25 passed (the five existing `bookmark_position` tests, including the two-page spread one, unchanged and passing).
- `cargo fmt --check -p pdfcraft-ui-egui`: clean.
- `cargo test -p pdfcraft-ui-egui`: all passed (659 unit, 1865 integration with 9 ignored as on main, and the other targets).
- `cargo clippy -p pdfcraft-ui-egui --all-targets -- -D warnings`: clean.
- Not run: other crates' tests; Windows and macOS; a manual check in the app.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01CQbN3QTe5Zvpz2KvTRWw37
````
