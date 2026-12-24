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

The rule, written once above `composer()` in `tools/comments/composer.rs`:

- **Leaving the card posts it** as one undo step: a click or drag on the pages, the page's menu, Escape, another tool or tab, or a command that only moves the view. The click that leaves the card opens no other, in split view's other pane either.
- **What reads the document** (Save, Print, an export, a form script) posts it first, and stops when the document refuses it.
- **Undo, Redo and other changes of the document leave it open**, at the page and comment it is for. So does a dialog, which covers it, and a document that refuses it. The history is not touched.
- **Closing asks before anything is posted.** Typed card text counts as unsaved work, also in one of two views of a document. Don't Save drops only the card.

Also: leaving a card never empties a comment. A card that comes back on the screen has its caret after the text. Escape is decided in the card's own pass, from the Cancel intent delivered to its field, so keys sent through automation (`ui.key`) behave like pressed ones.

**A workaround, and what would replace it.** `CommentComposerOutput::cancelled` does not say why the card closed, and it empties the draft each time. The app keeps a copy of the text and treats a close as Cancel only when a button the card drew was pressed in that pass (by pointer, by key, or by a screen reader). It shows the card again after a command closed it. A close reason on `CommentComposerOutput` in craft-libs, with the draft left alone unless it is Cancel, would replace all of that.

**The queued drafts of Add text (142bc2a17) are not reused.** They tie a `TextDraft` to one `pending_edit` and restore it when that edit is lost or refused. The card is applied directly, so there is no queue to lose it from, and it is put back when the document refuses it.

**An input method composing when the card is left:** the field keeps the composing text as typed text when it loses the focus, as every text field here does, so the comment has what the card showed.

## Not covered

- Text typed in the Comments panel (a reply, an inline edit) and in a note's pop-up can still be lost, as on `main`.
- A post refused after pressing the card's own Post button: #4626.

## Tests

New `crates/ui-egui/tests/it/comment_card.rs` (22 tests), `control_keys_post_and_cancel_a_comment_card` in `control.rs`, and `an_edited_cards_typing_outlives_its_comment_and_page` in `tools/comments/tests.rs`. The 13 of the first version fail on `main` at fa0281a6c. Those added for the review fail on 8e86af999, except three that guard against new gaps in this change (`ending_split_view_posts_the_card_of_the_pane_that_closes`, `escape_on_the_cards_button_posts_it` and the unit test). No existing test changed.

- Leaving: `a_click_elsewhere_posts_the_card_and_starts_no_other`, `a_click_in_the_other_pane_posts_the_card_and_starts_no_other`, `escape_posts_the_card_and_only_cancel_discards_it`, `escape_posts_the_card_of_its_own_pane`, `escape_on_the_cards_button_posts_it`, `choosing_another_tool_posts_the_card_and_keeps_that_tool`, `another_tab_posts_the_card_to_its_own_document`, `a_command_posts_the_card`, `ending_split_view_posts_the_card_of_the_pane_that_closes`
- What is posted: `clicking_away_from_an_edit_saves_it_unless_it_is_empty`, `clicking_away_while_composing_posts_what_the_card_shows`, `the_last_letter_counts_when_the_click_or_escape_comes_in_its_frame`, `a_letter_in_the_frame_of_escape_goes_in_at_the_caret`
- Staying open: `undo_and_redo_leave_the_card_open`, `the_card_follows_its_page_and_its_comment`, `a_dialog_leaves_the_card_open`, `a_refused_card_is_posted_once_and_kept`, `a_refused_card_stops_save_and_is_kept`, `a_save_for_another_tab_does_not_post_the_card`
- Closing: `closing_asks_and_saving_writes_the_card`, `closing_one_view_of_two_asks_before_posting`
- `a_screen_reader_hears_the_post`

## Verification

- `cargo fmt --check`, `cargo clippy -p pdfcraft-ui-egui --all-targets -- -D warnings`, `cargo xtask layers` and `cargo xtask parity`: clean.
- `cargo test -p pdfcraft-ui-egui`: all pass (lib 712, `tests/it` 1,955 with 9 ignored as before, and the other test binaries).
- In a real window: a release build on X11 (Xvfb) and on Wayland (weston nested in Xvfb), driven with xdotool, then saved and the file read back. 47 checks on each, all pass: every way out of a card above, for the sticky note and the Text box tool, with fast, slow, long and Russian typing, copy and paste inside the card, Undo and Redo with a card open, Preferences, Find, scrolling, split view, and closing one of two views with Save, Cancel and Don't Save. The refused post and Save are in the tests only.
- Not run: `cargo xtask ci` as a whole (`assets`, `wasm`, `i18n-report`), macOS, Windows, a real input method (the test sends a synthetic preedit), and any screen reader.

<<< KWIN 6 RESULTS >>>

## Accessibility

A card posted without its Post button is announced in the polite live region ("Comment saved", an English key through `tl!`); `a_screen_reader_hears_the_post` finds it in the accessibility tree. Cancel is tested by pointer, by keyboard and by a screen reader's click. No control, focus order or color changed. Not tested with a screen reader.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
