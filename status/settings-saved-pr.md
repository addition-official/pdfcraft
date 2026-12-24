Title: fix(prefs): save changed preferences while the window is idle

---

A changed preference is now kept when the PdfCraft process is ended without its window being closed first: by a kill, a crash, or a logout that signals the process.

No issue or pull request covers this; I found none when searching.

**What the user saw**

Pick the dark theme, resize a panel or change something in Preferences, and leave the window alone. If the process then ends without a window close, the change is gone at the next start, even if it was made minutes earlier. If the window is closed first, as some compositors do at logout, `main` already keeps the change.

**Cause**

Apart from two spots that save after one particular choice (the update prompt and Reduce File Size), preferences reached the settings store only from `App::save`. eframe calls that on a clean exit and from its 30-second autosave, which runs only when a frame is drawn. An idle window draws none. The store already has a debounced, retrying `tick`, but PdfCraft never called it.

**What changed**

- At the end of a pass, at most every 500 ms, the app looks at its preferences. If one changed it gives it to the store, whose `tick` writes it once the changes pause for 500 ms. A pass is requested only while a look or a write is due, so an idle window stays asleep. The recovery autosave already wakes itself this way.
- Closing Preferences saves at once.
- The app gives the store only the values that changed in this window. The store merges in what another window saved, and without this a second save would write this window's old values back over them. The store's `take_merged_change()` does not fit here: it says that merged values arrived, and adopting them would switch the theme and move the panels of a window in use.
- A preference that `config.toml` does not hold yet has its default in this window. That no longer counts as a change, so it is not written over what another window has set.
- A merged file keeps no file names its own preferences rule out: no last session when reopening is off, and no more recent files than the limit. Otherwise a window that still had them would write them back.
- A save does not wait while another process holds the settings lock. The store's own files wait up to 2 seconds for it, which froze the window for that long once saves happen during use. `WindowFiles` lets the save fail and the store tries again; while the window is in use it never saves without the lock. Only a save still due at exit waits up to 2 seconds and then goes ahead without it, as the store's own files do. It is logged if it fails.
- A new place in an open document (page, zoom) does not cause a write by itself, or every pause in reading would sync to disk. It goes along with the next change, eframe's autosave or the close, as before.
- The encoded custom stamps are kept between looks, and the comparison copies nothing. A look with one 4 MB stamp went from about 100 ms to about 1 ms in a debug build.

The fix is in the app, not in egui: eframe's autosave also stores the window and egui's memory, and waking every idle eframe app for that would be the wrong default. `WindowFiles` is a small wrapper over craft-libs' `DiskFiles`. A "do not wait" option in craft-libs could replace it later, but that needs a `rev` move of its own.

**Cost of a write**

Writes run on the UI thread, as the autosave's always did, but now after each pause in the changes. In a release build a typical write took 11 to 13 ms, and 72 to 107 ms with a 4 MB custom stamp in the settings. With the lock held by another process for 6 seconds, the longest the window did not answer went from 2050 ms to under 300 ms, in software rendering.

Not changed: writes were already atomic (temporary file, sync, rename). `app.ron`, where eframe keeps the window size, is still written only by eframe, and not atomically.

**Two windows at once**

Different preferences changed in two windows are all kept. For the same one, the last save wins. Some lists are stored as a single value: recent files, the panel layout, custom stamps and comment styles, among others. If both windows change such a list, the later save replaces the whole list. So a file opened in one window can drop out of Recent when the other window opens one, and that now happens at the next save rather than at exit. `main` overwrites the list in the same way. A window does not show the other window's change until it restarts, as before.

**Tests** (`crates/ui-egui/tests/it/settings_saved.rs`)

Without the fix, these fail:

- `changes_are_saved_together_while_the_window_is_left_alone`: runs only the passes the app asks for, as the event loop does. Two changes reach the file in one write, then the window goes quiet.
- `closing_preferences_saves_at_once`
- `a_window_keeps_what_another_window_saved`, and `a_window_that_has_not_saved_yet_keeps_what_another_window_saved` for a window that has not saved once
- `a_save_that_failed_is_tried_again`
- `turning_pages_writes_nothing`
- `files_one_window_stops_keeping_do_not_come_back_from_another`

These guard the lock handling and the exit:

- `a_window_does_not_wait_for_another_that_is_saving`: fails with the store's own waiting files.
- `a_window_in_use_never_saves_past_a_lock_but_its_exit_does`
- `quitting_while_another_window_saves_keeps_the_change`: fails without the save on exit.
- `a_save_that_fails_at_exit_is_reported`
- `another_program_waits_for_a_save_of_this_window`: holds the lock through one of `WindowFiles` and craft-libs' `DiskFiles` and asks through the other.

There is no new test for atomic writes, because `main` already passes one; I checked it by killing the app inside a save instead.

**Verification**

Ran, on Linux:

- `cargo fmt --check` and `cargo clippy -p pdfcraft-ui-egui -p pdfcraft -- -D warnings`: clean.
- `cargo test -p pdfcraft-ui-egui`: 681 unit and 1929 integration tests pass, none fail. Merged with `main` at `f38a5d825`, clippy is clean and the tests of this file pass.
- `cargo xtask layers`, `cargo xtask parity`, and `cargo check` of the web app for wasm32: pass.
- On KWin 6, with the first commit of this branch: the theme, the panel width and two preferences were kept after SIGTERM, after SIGKILL and when the compositor went away. `main` lost them on SIGTERM and SIGKILL, and kept them when the compositor closed the window first.
- The release build in Xvfb and in weston, driven with real mouse and keyboard input: 13 changed settings, 2 seconds idle, then SIGTERM and SIGKILL. All 13 were there after a restart, in all four runs. In three such runs `main` kept 5 to 7, and only because one 30-second autosave fell inside the run.
- Time from the last change to the kill: from 2 s everything was always kept. At 1 s and below the last changes can be lost.
- The lock held by another process for 20 seconds: nothing is written past it and the window keeps answering. The change is saved within a few seconds of the lock being freed, or at exit after the 2 second wait.
- Two windows, one of which turns reopening off and keeps 0 recent files, while the other then opens a file and changes its theme: no file name is left in `last_session` or `recent`, and the theme is saved.
- 60 idle seconds after a change: no writes and no wake-ups of the main thread, as on `main`.
- SIGKILL at each sync and rename inside a save: `config.toml` stayed whole every time. A small temporary file can stay behind.
- Read-only folder and full disk: the app keeps running and logs the failure. The change is saved once there is space again.
- Portable mode and startup options (`--two-paged`, `--mode`, `--zoom`, `--layout`, `--default-mode`): the same settings are stored as by `main` after a clean quit.

Not run: a full desktop logout, Windows, macOS, and the web app in a browser. `cargo clippy` for wasm32 stops on existing warnings in `pdfcraft-render`, which this does not touch. That two windows replace each other's recent files comes from reading the code, not from a run.

**Accessibility**

No control, text or focus behavior changes.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
