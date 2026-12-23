Title: fix(prefs): save changed preferences while the window is idle

---

A changed preference is now kept when PdfCraft is ended by a logout, a shutdown, a kill or a crash.

No issue or pull request covers this; I found none when searching.

**What the user saw**

Pick the dark theme, resize a panel or change something in Preferences, leave the window alone, then log out. At the next start the change is gone. It did not matter how long ago the change was made.

**Cause**

Preferences reached the settings store only from `App::save`. eframe calls that on a clean exit and from its 30-second autosave, which runs only when a frame is drawn. An idle window draws none. The store already has a debounced, retrying `tick`, but PdfCraft never called it.

**What changed**

- At the end of a pass, at most every 500 ms, the app looks at its preferences. If one changed it gives it to the store, whose `tick` writes it once the changes pause for 500 ms. A pass is requested only while a look or a write is due, so an idle window stays asleep. This is how the recovery autosave already wakes itself.
- Closing Preferences saves at once.
- The app gives the store only the values that changed in this window. The store merges in what another window saved. Without this, a second save would write this window's old values back over them, and saving more often would have made that common.
- A new place in an open document (page, zoom) does not cause a write by itself, or every pause in reading would sync to disk. It goes along with the next change, eframe's autosave or the close, as before.
- The encoded custom stamps are kept between looks. Encoding one 4 MB stamp took about 100 ms in a debug build and now one look takes about 1 ms.

The fix is in the app, not in egui: eframe's autosave also stores the window and egui's memory, and waking every idle eframe app for that would be the wrong default.

Not changed: writes were already atomic (temporary file, sync, rename). `app.ron`, where eframe keeps the window size, is still written only by eframe, and not atomically.

**Two windows at once**

Different settings changed in two windows are all kept. For the same setting, the last change wins. A window does not show the other window's change until it restarts, as before.

**Tests** (`crates/ui-egui/tests/it/settings_saved.rs`; all five fail without the fix)

- `changes_are_saved_together_while_the_window_is_left_alone`: runs only the passes the app asks for, as the event loop does. Two changes reach the file in one write, then the window goes quiet.
- `closing_preferences_saves_at_once`
- `a_window_keeps_what_another_window_saved`
- `a_save_that_failed_is_tried_again`
- `turning_pages_writes_nothing`

There is no new test for atomic writes, because `main` already passes one; I checked it by killing the app inside a save instead.

**Verification**

Ran, on Linux:

- `cargo fmt --check` and `cargo clippy -p pdfcraft-ui-egui -p pdfcraft -- -D warnings`: clean.
- `cargo test -p pdfcraft-ui-egui`: no failures (681 unit and 1922 integration tests pass). `main` has no failures either.
- `cargo xtask layers`, `cargo xtask parity`, and `cargo check` of the web app for wasm32: pass.
- The release build in Xvfb and in weston, driven with real mouse and keyboard input: 13 changed settings, 2 seconds idle, then SIGTERM and SIGKILL. All 13 were there after a restart, in all four runs. `main` kept 5 to 7, and only because one 30-second autosave fell inside the run.
- Time from the last change to the kill: at 0 s the last change is lost, at 0.5 s it varies, at 1 s it was nearly always kept, from 2 s it was always kept.
- 60 idle seconds after a change: no writes and no wake-ups of the main thread, as on `main`. Three quick changes were one write.
- SIGKILL at each sync and rename inside a save: `config.toml` stayed whole every time. A small temporary file can stay behind.
- Read-only folder and full disk: the app keeps running and logs the failure. The change is saved once there is space again.
- Portable mode and startup options (`--two-paged`, `--mode`, `--zoom`, `--layout`, `--default-mode`): the same settings are stored as by `main` after a clean quit.

Not run: a real GPU, a real desktop logout, Windows, macOS, and the web app in a browser. `cargo clippy` for wasm32 stops on existing warnings in `pdfcraft-render`, which this does not touch.

**Accessibility**

No control, text or focus behavior changes.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
