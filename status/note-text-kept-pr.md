# Comments: keep typed text unless Cancel is pressed

Text typed into a comment is no longer thrown away by a click elsewhere, Escape, another tool, a dialog or a command. Only Cancel discards it.

No existing issue; related: #4626, #2737, #4021, #2137.

## What the user saw

With the sticky note or Text box tool: click the page, type in the card, click elsewhere on the page. The text was gone, with nothing on the page; often a new empty card opened where the click landed. Escape did the same. So did, without a word: choosing another tool from the palette or by key, any menu or keyboard command, a dialog opening, starting another comment from the page menu, and inserting or moving pages. Closing the document or the window did not ask, because an open card did not count as an unsaved change. The Comments panel's reply and inline edit were lost when another comment was picked, and an edit there or in a note's pop-up was lost on Escape.

## Cause

- The card's draft is `CommentView::composer`. Every placement and menu row that opens a card assigned over it.
- `CommentComposer` reports `cancelled` both for Cancel and when its popover closes for another reason (Escape, a command, a modal opening above), and empties the draft either way. The app treated all of them as Cancel.
- `has_unsaved_typing` and `commit_typing_of_tab` covered forms, Fill & Sign and page text, but not comments.
- The panel drops its reply and edit when its lead card changes.

## What changed

- New `tools/comments/drafts.rs` holds the rule in one place: what counts as typed, and posting it as its own undo step.
- **The card:** a click or drag on the pages, Escape, a command, a dialog and another tool post it. The click that leaves the card starts no new one. A card opened over a typed one posts the typed one first. A pan with the Hand tool, a scroll, a page change and a tab switch keep the card open, as #4021 asks for scrolling. When it comes back the caret is after the text; before, the whole text was selected and the next key replaced it.
- **Cancel** is recognized by its button being pressed (pointer, Enter or Space, or a screen reader's click). Anything else that closes the card keeps the text. An empty card, or an edit that changes nothing, closes and creates nothing.
- **Save and close:** typed comment text counts as unsaved work. Save writes it, and closing the tab or the window asks.
- **Page edits and split view:** the card is posted before its page moves, or before an edit in the other pane replaces this tab's state.
- **Undo and Redo** keep the floating card open. If the comment being edited goes with the step, its text stays as a new note's draft.
- **Comments panel:** a reply is posted to its own comment, and an edit saved, when another comment is picked. Escape saves an edit. Clicking an empty part of the page leaves both open, as an existing test requires for the edit (`selecting_text_after_a_highlight_reopens_actions_without_losing_the_comment_draft`).
- **Pop-ups:** Escape saves the text and leaves a typed reply in its box. × keeps an unposted reply for when the window opens again. `NoteDrafts` does not say what it holds, so a reply can't be posted by the app: closing with Save asks the user to post or cancel it first.
- Ctrl+W no longer takes the last typed word away before it closes the tab (a text field reads it as "delete word").
- On a slow frame the last keys can arrive together with the click or Escape after them. What follows the keys waits for the next frame, so the last letter is not lost.

**Undo and Redo still drop unsaved text in the Comments panel's inline editor and in pop-ups.** That is deliberate and unchanged: either step can put another comment in the same place, and the text could then be saved over it. `undo_and_redo_close_a_reply_editor_left_open` and `a_pop_ups_unsaved_work_follows_its_comment_or_is_dropped` (#2137) require it.

It is this wide because each of these is the same loss by another path. `tools/comments/tool.rs` is not touched.

One gap is left: when a pop-up holds both changed text and a typed reply, × saves the text and drops the reply. Telling them apart needs an accessor on craft-libs' `NoteDrafts`.

## Tests

New `crates/ui-egui/tests/it/comment_typing.rs`, 17 tests, one per route. All 17 fail on `main` and pass with the change. No existing test changed.

- `a_click_elsewhere_posts_each_kind_of_card_and_starts_no_other` (note, text box, callout, insert text; pin on and off), `clicking_away_from_an_edit_saves_it`
- `escape_posts_the_card_and_only_cancel_discards_it`, `the_last_letters_count_when_the_click_or_escape_comes_in_their_frame`
- `choosing_another_tool_posts_the_card_and_keeps_that_tool`, `a_command_or_a_dialog_keeps_what_the_card_holds`, `another_page_or_tab_leaves_the_card_as_it_was`, `closing_asks_and_saving_writes_what_the_card_holds` (each with the note and the Text box tool)
- `opening_another_card_posts_the_first`, `a_page_edit_posts_the_card_first`, `an_edit_in_the_other_pane_posts_the_card_first`, `undo_and_redo_keep_the_open_card`
- `a_reply_typed_in_the_panel_is_posted_when_another_comment_is_picked`, `an_edit_typed_in_the_panel_is_kept_by_escape_and_by_another_card`, `a_pop_up_keeps_its_text_and_its_reply`, `the_panel_and_pop_ups_keep_typing_until_closing_asks`
- `a_screen_reader_hears_the_post`

## Verification

- `cargo fmt --check`, `cargo clippy -p pdfcraft-ui-egui --all-targets -- -D warnings`: clean.
- `cargo test -p pdfcraft-ui-egui`: all pass on the final commit (lib 681, tests/it 1,934 with 9 ignored as before, and the other test binaries)
- `cargo xtask layers`, `cargo xtask parity`: pass.
- The new test file against `main`'s code: 17 of 17 fail.
- In a real window: a release build on Xvfb (X11) and under weston nested in Xvfb (Wayland), driven with xdotool, then saved and the file read back. 39 checks on each, all pass: click and Escape right after the last key (5 times each), slow typing, long text, Russian text, Cancel, an empty card, one Undo, editing a comment, another tool from the toolbar and the palette, a menu, the Print dialog, closing the Comments panel, page change, scroll, full screen, tab switch, right-click, Ctrl+W, the tab's × and the window's ×, a panel reply and edit, and a note's pop-up. The Text box tool has its own run of the click, tool, dialog, menu, command, tab and window routes.
- The same checks on a release build of `main`: 35 of 39 fail. The other four pass there because nothing should be kept: Cancel, an empty card, and the two Undo checks. For scroll, page change and tab switch `main` keeps the card open, and what fails is that Save left its text out of the file.
- Not run: `cargo xtask ci` as a whole (`assets`, `wasm`, `i18n-report`), other crates' tests, macOS and Windows, a real GPU, an input method (IME), right-to-left or CJK typing in the real window, split view and page edits by hand (tests only), and any screen reader.

## Accessibility

Text posted without the Post button is announced in the polite live region: "Comment posted", "Comment saved" or "Reply posted" (English keys through `tl!`). `a_screen_reader_hears_the_post` finds the announcement in the accessibility tree. Cancel works by pointer, by keyboard and by a screen reader's click, each tested. No control, focus order or color changed. Not tested with a screen reader.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
