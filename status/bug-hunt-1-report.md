# Bug hunt 1: PdfCraft used like a normal person

Build: storytold/pdfcraft `main` at `cb2f9c45c` ("fix(forms): run annotation close actions before page close"), built with `CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_OPT_LEVEL=1 cargo build -p pdfcraft` (a developer build, not a release build).
Setup: Xvfb 1600x1000, and weston (x11 backend, nested in that Xvfb) for Wayland; software drawing (llvmpipe); a fresh throwaway home folder per run; network blocked (`HTTPS_PROXY=http://127.0.0.1:9`). Driven with xdotool and screenshots. Test files were made for this run: a 20-page text file with bookmarks, a 3-page file, a form (text, checkbox, radio, drop-down, multi-line, signature box), a 4-page image file, a 40,000-curve vector page, a scanned-looking page, a password-protected copy and a truncated (broken) copy.
Pictures: `status/bug-hunt-1/` (file names below). Paths of the test folder are grayed out in them.

## Top 10 in plain words

1. **Settings you change can be forgotten.** If PdfCraft is closed by the system (logging out, shutting down, a crash or "kill") soon after you change a setting such as the theme, or while it has been sitting idle since, the change is lost. It is only written to disk when you quit normally or every 30 seconds while the window is busy. Medium: annoying and confusing, no documents lost. Nobody is on it (no pull request found).
2. **A comment you typed but did not post vanishes without a word.** With the sticky-note (or text box) tool, if you click anywhere else on the page before pressing Post, the typed text is thrown away and a new empty note opens. Escape also throws it away. Medium: lost typing. Nobody is on it.
3. **Drop-down lists in PDF forms can't be used with the keyboard when you reach them with Tab.** The list pops open, but the arrow keys and Enter do nothing (on X11 the arrows scroll the page behind it). Keyboard-only users can't pick a value. With a mouse click it works. Nobody is on it.
4. **With a big interface size the document disappears.** At 250-300% (or on a small window) the side panels keep their full width and the page area shrinks to a thin strip. Already being fixed by #10535 (open).
5. **Recognize Text names the wrong "current page".** On page 7 it offers "Current page (8)"; in a 1-page scan it says "Current page (2) of 1". The text is right only in the label: it still processes page 7. Small, misleading. Nobody is on it.
6. **"Save As" files don't show up in Recent.** After saving a copy under a new name and closing it, Home > Recent only lists the original file. Small. Nobody is on it.
7. **Pressing Ctrl and the "+" key turns the page upside down instead of zooming** (on a US keyboard "+" needs Shift, and Ctrl+Shift+"+" is "rotate view"). Twice gives an upside-down page. Same as Acrobat, but surprising. Small. Nobody is on it.
8. **The Print window cuts off its own section titles** ("PAGES TO P...", "PAGE SIZING & HAN...", "COMMENTS & F...") although there is lots of room. Looks broken. Nobody is on it.
9. **The built-in file window (used when the system one is missing) is awkward:** it starts at the top of the disk "/", does not remember the last folder, and typing a full file name into "Folder path" says "folder can't be read". Only seen on computers without the system file dialog; the "/" start may be specific to this test setup. Nobody is on it (the code is in storytold/craft-libs).
10. **After Undo in Organize pages, the selection points at different pages.** "3 pages selected" stays on positions 3-5, which now hold other pages, so a following Delete would remove the wrong pages. Small. Nobody is on it.

Smaller things (details below): "Use system setting" theme is light on first start and dark from the second start on (desktop without theme info); the developer build paints a red "PERF WARNING" over the tab bar; the export list cuts off "Spreadsheet (.xl..."; "Replace" is the default button when saving over a file; a placed signature does not follow the click exactly and a new banner then pushes the page down.

What worked well (no problems found): opening, scrolling, zooming (Ctrl+=, keypad +, Ctrl+-), Find, selecting and copying text, highlight, sticky notes, text boxes, editing and deleting comments, undo/redo of comments and of page changes, Save, Save As, reopening with all changes kept, the "save changes?" prompts (Ctrl+W, window X, several tabs), filling a form by Tab (text, checkbox, radio, multi-line) and saving the values, drawing a signature and locking it into the page, rotate/reorder/delete/insert pages with bookmarks kept correct, Combine files including a password-protected file, Export to Word, the repaired broken file, the password prompt (wrong and right password), the heavy vector page (UI stayed responsive, 0% CPU when idle), dark theme, panel resizing, the "file changed on disk" banner (keeps unsaved work), the overwrite warning, and adding a bookmark (Ctrl+B).

## Full details

Issues could not be searched (see "How existing reports were checked" at the end). "No existing report" below means no pull request mentions it.

### 1. Setting changes lost when the app is closed by the system (category 1: data loss, settings only)

- Steps (fresh start):
  1. Start PdfCraft with a new, empty settings folder and open any PDF.
  2. Ctrl+K, type "Dark gray", Enter. The window turns dark.
  3. Leave the window alone for 40 seconds or more.
  4. End the app the way a logout, shutdown or task manager does: `kill -TERM <pid>`.
  5. Start PdfCraft again.
- Expected: dark theme. Actual: light theme; the settings folder (`~/.config/PdfCraft/`) is still empty after step 3, so nothing was saved.
- More: with the window kept busy (scrolling) the files are written after about 30 seconds. In a longer earlier session, theme and interface-size changes made through Preferences (closed with OK) several minutes before the app was ended were also not on disk, so closing Preferences does not save them right away either. Code: preferences are written only by `save()` (`crates/ui-egui/src/app.rs:796`), which eframe calls on a clean exit and on its 30-second autosave, and that autosave only runs when a frame is drawn. An idle window draws no frames.
- How often: every time. X11: yes. Wayland: not tried with a signal (same code path).
- Picture: `01-settings-lost.png`.
- Existing report: no existing report. (Not the in-flight "#76 settings lost" work, which is about a font setting in code.)

### 2. Typed but unposted comment text is silently discarded (category 1-2: lost typing)

- Steps:
  1. Open a PDF. Ctrl+K, "sticky note", Enter.
  2. Click on the page. A "Sticky note" card opens. Type "important text I typed". Do not press Post.
  3. Click somewhere else on the page.
- Expected: the typed note is kept (posted), or the app asks first. Actual: the card and its text vanish, a new empty card opens at the new spot, and the Comments panel still says 0.
- Also: pressing Escape in a card with typed text discards it without asking (same for the Text box tool). Many people press Escape to "get out" of the card.
- Code: the card closes only on Post or Cancel (`ComposerClose::OnPostOrCancel`, `crates/ui-egui/src/tools/comments/composer.rs:57`); a second click with the tool starts a new card, which replaces the old one and its text.
- How often: every time. X11: yes. Wayland: Escape case yes; click-away not tried.
- Pictures: `02-unposted-note-discarded.png`, `16-escape-discards-textbox.png`.
- Existing report: no existing report. Related but different: #4626 ("give back every unposted draft when an edit is refused", not merged) and #2737.

### 3. Form drop-down can't be used by keyboard when reached with Tab (category 2)

- Steps:
  1. Open a PDF form with a drop-down (combo box) field after other fields.
  2. Click the first text field, then press Tab until the drop-down gets focus. Its list opens by itself, with the current value outlined.
  3. Press Down, Down, Enter.
- Expected: the highlight moves and Enter picks the value, as it does when the list was opened with a mouse click. Actual: nothing moves, nothing is picked, the list stays open. On X11 the Down key scrolls the document behind the list. Escape closes the list; the value is unchanged.
- Opened with a mouse click instead, Down/Down/Enter works (shown in the same picture), and the app's own drop-downs (Preferences) work by keyboard too.
- Code: `crates/ui-egui/src/tools/forms_ui/choice_list.rs:58` notes that "the framework routes the field's list keys (arrows, End, Enter) to a named list only"; the list opened by Tab focus (`open_focus`, `forms_ui.rs:328`) apparently does not receive them.
- How often: every time. X11: yes. Wayland: yes.
- Picture: `03-form-dropdown-keyboard.png`.
- Existing report: no existing report.

### 4. Large interface size: the page area shrinks to a sliver (category 3, sometimes 2)

- Steps: Preferences > Interface size > 300% (or 250%) with the default panels open, in a 1560x1000 window.
- Expected: panels shrink or fold away so the page stays visible. Actual: the side panels keep their width; the page area is a thin strip and document tabs collapse into "...". Going back to 150% leaves the page zoom stuck at 28%.
- How often: every time. X11: yes. Wayland: not tried.
- Picture: `04-large-interface-size.png`.
- Existing report: **#10535 "Keep the pages usable when panels fill a small window"** (open, not merged, Dec 19) describes exactly this and fixes it.

### 5. Recognize Text: "Current page (N)" is one too high (category 2-3)

- Steps: open a 20-page file, go to page 7 (Ctrl+Shift+N, 7, Enter), Scan & OCR > In this file.
- Expected: "Current page (7)". Actual: "Current page (8)". In a 1-page file: "Current page (2)" next to "of 1".
- Only the label is wrong; choosing it processes the right page (`ocr_ui.rs:557` uses the 0-based page).
- Code: `crates/ui-egui/src/workflows/ocr_ui.rs:502` passes `current() + 1` to `PageRangeOptions::param`, which expects a 0-based page and adds 1 itself. The same `+ 1` is in `crates/ui-egui/src/workflows/a11y_ui.rs:182` (no "Current page" row there, so probably not visible). The other dialogs pass the 0-based page.
- How often: every time. X11: yes. Wayland: not tried (not window-system related).
- Picture: `05-ocr-current-page.png`. (OCR itself could not run: the model files are not in a developer build.)
- Existing report: no existing report.

### 6. "Save As" file not added to Recent (category 2)

- Steps: open `text.pdf`, add a comment, Save As `out1.pdf`, close the tab (Ctrl+W), look at Home > Recent.
- Expected: `out1.pdf` listed (it is the file you were just working on). Actual: only `text.pdf`. Recent is updated only when a file is opened (`crates/ui-egui/src/app/files.rs:500-503`).
- How often: every time. X11: yes. Wayland: not tried.
- Picture: `06-save-as-not-in-recent.png`.
- Existing report: no existing report.

### 7. Ctrl and "+" rotates the page instead of zooming (category 2, minor)

- Steps: on a US keyboard press Ctrl and the "+" key (which is Shift+=) twice.
- Expected (most apps and browsers): zoom in. Actual: "Rotate view clockwise" (Ctrl+Shift++), so the page ends upside down; zoom unchanged. Ctrl+= and keypad + zoom correctly.
- This copies Acrobat's shortcut, so it may be intended; reporting because it surprised a normal user flow.
- How often: every time. X11: yes. Wayland: not tried.
- Picture: `10-ctrl-plus-rotates.png`.
- Existing report: no existing report.

### 8. Print window section titles cut off (category 3)

- Steps: open a PDF, Ctrl+P.
- Expected: full titles. Actual: "PAGES TO P...", "PAGE SIZING & HAN...", "COMMENTS & F..." while the column has plenty of space.
- Also: with "Current page" picked, the Pages field still shows "1-20".
- How often: every time. X11: yes (light and dark). Wayland: not tried.
- Picture: `07-print-headings-cut.png`.
- Existing report: no existing report.

### 9. Built-in file window (when no system file dialog is available) (category 2, setup-dependent)

- Seen with no xdg-desktop-portal and no zenity, where PdfCraft shows its own file window.
- Steps and results:
  - Ctrl+O: starts at "/" (top of the disk), both times, even after browsing to a folder before. Save As of a new (combined) file also starts at "/". Save As of an opened file starts in its folder (good).
  - Typing a full file path (folder plus file name) into "Folder path" and Enter: "This folder can't be read" instead of opening the file.
  - The window also changes height when the folder changes, so a button can move under the pointer.
- Expected: start in Home or the last folder, and accept a full file path.
- Note: the code (storytold/craft-libs `crates/dialogs/src/ui/chooser.rs:171`) says it starts in Home; the throwaway home folder here had no standard folders, so the "/" start may be specific to this test setup.
- How often: every time in this setup. X11: yes. Wayland: not tried.
- Picture: `08-fallback-chooser.png`.
- Existing report: no existing report.

### 10. Organize pages: selection after Undo points at other pages (category 2, minor)

- Steps: Organize pages, insert 3 pages from another file after page 2 (they are selected, "3 pages selected", 3-5), press Ctrl+Z.
- Expected: the selection is cleared or follows the pages. Actual: positions 3-5 stay selected, now holding the original pages 3-5; Delete would remove those.
- How often: every time. X11: yes. Wayland: not tried.
- Picture: `11-organize-undo-selection.png`. Page drag-reorder frames (works): `rec-organize-drag-frames.png`.
- Existing report: no existing report.

### 11. "Use system setting" theme: light on first start, dark afterwards (category 3)

- Steps: new empty settings folder, start PdfCraft (light), quit, start again (dark), with no desktop theme information available.
- Cause: egui saves `fallback_theme: Dark` in `app.ron` and uses it from the second start.
- How often: every time in this setup. X11: yes.
- Picture: `13-system-theme-flips.png`.
- Existing report: no existing report.

### 12. Red "egui PERF WARNING" over the tab bar (category 3, developer builds only)

- "egui PERF WARNING: request_discard has been called 232 frames in a row" painted over the Home button and first tab while opening several files and zooming. Release builds do not show it, but it means the layout was thrown away and redone for many frames. Idle CPU stays at 0%.
- Picture: `12-perf-warning-overlay.png`.
- Existing report: no existing report.

### 13. Export list label cut by its badge (category 3)

- "Spreadsheet (.xl..." is cut off by the "Coming soon" badge in Export a PDF.
- Picture: `09-export-label-cut.png`. Existing report: no existing report.

### 14. "Replace" is the default button when saving over a file (category 2, minor)

- Save As onto an existing name: the "Replace file" question has the red Replace button focused, so Enter overwrites. Many apps make Cancel the default for a destructive choice.
- Picture: `14-replace-default.png`. Existing report: no existing report.

### 15. Placing a signature (category 3)

- No preview follows the pointer while placing; the signature's left edge lands at the click rather than centered on it; then the new "Signature added" banner pushes the whole page down about 55 pixels, so everything jumps.
- Picture: `15-signature-placement.png`. Existing report: no existing report.

### Checked and not bugs (my input, not the app)

- On weston, `xdotool key ctrl+Return` was too fast and did not post a note; with slower key events it works. Likewise, a click with no pointer movement before it was sometimes ignored after choosing a tool. Not reported.
- Closing with "Don't Save" on the first of two prompts and Cancel on the second closes the first tab without its changes: this is what "Don't Save" says.
- The page counter once showed 3 while page 1 was on screen after Organize pages; I could not make it happen again, so it is not reported.

## What I could NOT test

- A real graphics card (only software drawing, llvmpipe), real HiDPI screens, touch, pens.
- Real desktops: KDE, GNOME, their file dialogs (xdg-desktop-portal) and theme settings. The built-in fallback file window was used throughout.
- Printing to paper or to a real printer (no printers installed); only the Print window and its preview.
- Text recognition (OCR): the model files are not in a developer build.
- Copy and paste between PdfCraft and other apps (no clipboard tool could be installed); copy was checked by pasting inside PdfCraft.
- Drag and drop from a file manager, IME / non-Latin typing, screen readers.
- A release build (only a developer build at optimization level 1), macOS and Windows.
- Wayland was tested for the main flows only (open, form, notes, save, panel resize), not every item.

## How existing reports were checked

- This session could not read storytold/pdfcraft issues or pull requests through the GitHub API (the session's GitHub access is limited to the fork). Instead I fetched every pull request's head commit (5,809 PRs, numbers up to #10610) with git and searched their commit messages, and compared each head with `main` to see whether it was merged. A PR shown as "open" here is only "not merged into main"; it could have been closed.
- Issues were not searched at all. Before acting on "no existing report", someone with issue access should search for each title above.
