# Comments: keep the text typed in a card unless Cancel is pressed

Text typed in a sticky note's or a text box's card on the page is no longer thrown away when you click elsewhere, press Escape, or do something else first. Only Cancel discards it.

No existing issue; related: #4626, #2737, #4021.

## What the user saw

Pick the sticky note or Text box tool, click the page, type, then click elsewhere on the page: the text was gone. Escape, a menu or keyboard command, and a dialog opening did the same, and closing the document did not ask about the open card.

## Cause

- Every placement assigned over the open card (`CommentView::composer`), and page commands cleared it.
- The app read every `cancelled` of the card's `CommentComposer` as Cancel. It also reports Escape, a command and a dialog that way.
- `has_unsaved_typing` and `commit_typing_of_tab` did not know about the card.

## What changed

- `PdfCraftApp::post_card` posts the open card as one undo step. It runs when the card is left: by a click or drag on the pages, the page's menu, Escape, a change of tool or tab, any command (before the command runs), and Save. The click that leaves the card opens no other, in split view's other pane either.
- Typed card text counts as unsaved work, so closing the tab or the window asks.
- Leaving a card never empties a comment: with its text deleted, the comment keeps what it had. The card's Save button can still empty it, as before.
- A card the document refuses stays open with its text. It is posted once per change of tool or tab, not on every pass.
- Escape is decided in the card's own pass, from the Cancel intent delivered to its field, as #10040's follow-up does for Find. Keys sent through automation (`ui.key`) behave like pressed ones.

**A workaround, and what would replace it.** `CommentComposerOutput::cancelled` does not say why the card closed, and it empties the draft each time. The app keeps a copy of the text and treats a close as Cancel only when a button the card drew was pressed in that pass (by pointer, by key, or by a screen reader). A close reason on `CommentComposerOutput` in craft-libs, with the draft left alone unless it is Cancel, would replace all of that.

**The queued drafts of Add text (142bc2a17) are not reused.** They tie a `TextDraft` to one `pending_edit` and restore it when that edit is lost or refused. The card is applied directly, so there is no queue to lose it from, and it is put back when the document refuses it.

**An input method composing when the card is left:** the field keeps the composing text as typed text when it loses the focus, as every text field here does, so the comment has what the card showed.

## Not covered

- Text typed in the Comments panel (a reply, an inline edit) and in a note's pop-up can still be lost, as on `main`.
- A card scrolled out of view comes back with its text selected (#4021 keeps it open), so the next key replaces it, as on `main`.
- Undo and Redo from the menu or toolbar post the card first, as they do for page text. Undo then takes that comment back, and Redo brings it back.
- A post refused after pressing the card's own Post button: #4626.

## Tests

New `crates/ui-egui/tests/it/comment_card.rs` (12 tests) and `control_keys_post_and_cancel_a_comment_card` in `control.rs`. All 13 fail without the fix, run on `main` at fa0281a6c, and pass with it. No existing test changed.

- `a_click_elsewhere_posts_the_card_and_starts_no_other`, `a_click_in_the_other_pane_posts_the_card_and_starts_no_other`, `clicking_away_from_an_edit_saves_it_unless_it_is_empty`, `clicking_away_while_composing_posts_what_the_card_shows`
- `escape_posts_the_card_and_only_cancel_discards_it`, `the_last_letter_counts_when_the_click_or_escape_comes_in_its_frame`
- `choosing_another_tool_posts_the_card_and_keeps_that_tool`, `a_command_or_a_dialog_posts_the_card`, `another_tab_posts_the_card_to_its_own_document`
- `closing_asks_and_saving_writes_the_card`, `a_refused_card_is_posted_once_and_kept`, `a_screen_reader_hears_the_post`

## Verification

- `cargo fmt --check`, `cargo clippy -p pdfcraft-ui-egui --all-targets -- -D warnings`, `cargo xtask layers` and `cargo xtask parity`: clean.
- `cargo test -p pdfcraft-ui-egui`: all pass (lib 711, `tests/it` 1,945 with 9 ignored as before, and the other test binaries).
- In a real window: a release build on X11 (Xvfb) and on Wayland (weston nested in Xvfb), driven with xdotool, then saved and the file read back. 39 checks on each, all pass: every way out of a card above, for the sticky note and the Text box tool, with fast, slow, long and Russian typing, copy and paste inside the card, and split view. On a release build of `main` at fa0281a6c, 31 of the 39 fail; the other eight have nothing to keep (Cancel, an empty card, Undo) or press Post.
- Not run: `cargo xtask ci` as a whole (`assets`, `wasm`, `i18n-report`), macOS, Windows, a real input method (the test sends a synthetic preedit), and any screen reader.

<<< KWIN 6 RESULTS >>>

## Accessibility

A card posted without its Post button is announced in the polite live region ("Comment saved", an English key through `tl!`); `a_screen_reader_hears_the_post` finds it in the accessibility tree. Cancel is tested by pointer, by keyboard and by a screen reader's click. No control, focus order or color changed. Not tested with a screen reader.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
