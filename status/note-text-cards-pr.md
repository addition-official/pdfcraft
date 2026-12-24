REPLY TEXT (385c458c7)

All four are fixed in 385c458c7, each with a test that fails without it.
- Refused card and the queued edit (editing.rs, and the Post button): a card the document refuses stays open and no longer cancels the edit that posts it first, so text already out of its box (a paragraph, a posted comment, a reply) is not lost. Save, Print and the exports still stop. `a_refused_card_does_not_stop_the_comment_posted_in_the_other_pane`
- Paragraph and cross-page markup: a card's own post sets aside the state that belongs to the queued edit. `a_card_posted_first_does_not_lose_a_refused_paragraph`, `a_card_posted_first_leaves_the_queued_markup_its_selection`
- Inline comment: the post of one pane's card no longer counts as a change under the card in the other. `posting_one_card_keeps_the_other_panes_card`

CHANGED DESCRIPTION SENTENCES

Under "What changed", second bullet:
Old: "... post it first, as its own undo step, and stop when the document refuses it. So does closing a second view of the document."
New: "... post it first, as its own undo step. What reads the document stops when the document refuses the card, which stays open; another edit goes on, because its own text can be out of its box already. Closing a second view of the document posts it too."

Under "Tests":
Old: "(20 tests: the ways out, and the cases above) and `a_typed_card ...`"
New: "(21 tests: the ways out, and the cases above), three in `editing.rs` and `tools/edit_text_ui.rs` for what a card posted first must leave to the queued edit, and `a_typed_card ...`"

WHOLE DESCRIPTION

# Comments: keep the text typed in a card unless Cancel is pressed

Text typed in a sticky note's or a text box's card on the page is no longer thrown away when you click elsewhere, press Escape, or do something else first. Only Cancel discards it.

No existing issue; related: #4626, #2737, #4021.

## What the user saw

Pick the sticky note or Text box tool, click the page, type, then click elsewhere on the page: the text was gone. Escape, most commands and a dialog did the same, and closing the document did not ask about the card.

## Cause

Every placement assigned over the open card (`CommentView::composer`), and page changes cleared it. `CommentComposer` reports Cancel, Escape and a command that closes it alike, and the app took all of them for Cancel. The unsaved-work checks did not know about the card.

## What changed

The rule is written above `composer()` in `tools/comments/composer.rs`:

- Leaving the card posts it as one undo step: a click or drag on the pages, the page's menu, Escape, another tool or another tab.
- What reads the document (Save, printing, an export) and any other edit of it (a page moved, a redaction, another comment) post it first, as its own undo step. What reads the document stops when the document refuses the card, which stays open; another edit goes on, because its own text can be out of its box already. Closing a second view of the document posts it too. Closing the document asks, and so do Quit and a reload of a changed file, for a card in any of its tabs.
- Every other command and a dialog leave it open. So do Undo and Redo, while the document holds the same page object and, for an edit, the same comment object in the same place.

"Typed" means the text differs from what the card opened with, so an untouched card never writes over anything.

**Workaround.** `CommentComposerOutput::cancelled` does not say why the card closed, and empties the draft each time. So the app keeps a copy, and takes a close for Cancel only when a button the card drew was pressed in that pass. A close reason on `CommentComposerOutput` in craft-libs would replace this.

The queued drafts of Add text (142bc2a17) are not reused: they guard a `pending_edit`, and the card is applied directly and put back when refused.

## Not covered

- A card whose page or comment goes away by Undo, Redo, a reload or a revert closes, as on `main`. So does the card of a comment written inline in `/Annots`, with any Undo.
- OCR and scripts change the document without the usual edit path, so they do not post a card; it stays while its page and comment do.
- The Comments panel's boxes and a note's pop-up can still lose text, as on `main`.
- A post refused after the card's own Post button: #4626.
- An input method composing when the card is left: the field keeps the composing text as typed, as every text field here does. Not covered by a test.

## Tests

`crates/ui-egui/tests/it/comment_card.rs` (21 tests: the ways out, and the cases above), three in `editing.rs` and `tools/edit_text_ui.rs` for what a card posted first must leave to the queued edit, and `a_typed_card_in_any_view_holds_the_reload_and_closes_with_one_asked_for` in `app/reload.rs`. Three calls of `move_tab_to` in `tab_group.rs` tests gain its new `ctx` argument.

## Verification

- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` for `pdfcraft-ui-egui` and `pdfcraft-engine`, `cargo xtask layers`, `cargo xtask parity`: pass.
- In a real window: a release build on X11 and on Wayland (both under Xvfb), driven with xdotool, then saved and the file read back. 54 checks on each, all pass.
- Not run: `cargo xtask ci` as a whole, macOS, Windows, a real input method, a screen reader.

<<< KWIN 6 RESULTS >>>

## Accessibility

A card posted without its Post button is announced in the polite live region ("Comment saved"), checked in the accessibility tree. Cancel is tested by pointer, by keyboard and by a screen reader's click. Not tested with a screen reader.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
