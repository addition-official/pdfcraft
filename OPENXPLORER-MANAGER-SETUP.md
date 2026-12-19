# How the "PC manager workflow" worked (OpenXplorer), and how to copy it for PdfCraft

Sources: 12 archived sessions titled "PC manager workflow" (Nov 10 to Dec 4, 2026). I read the newest page of each, all of the oldest (session_01CQbN3PzF4ULkVjUdzLjKg5, 17 pages, back to Nov 10 02:45), and the five newest pages of the last one (session_01CQbN3Q3yXscLtkxWwEfGU6). Raw pages and parsed logs are next to this file (`*_pN.txt`, `*.log`, `all.log`).

**Big caveat:** the oldest transcript starts in the middle of the work. Its first event is an already-open PR (#320), not a setup message, and the user says the oldest messages were archived. The original setup prompt, the exact launch command and the full MEMORY.md were **not** in any transcript I read. Everything below comes from what the manager did and wrote later.

## 1. How the manager ran

- **Where:** a local Claude Code session in the **Claude desktop app, Code tab**, on the user's Linux PC (KDE Plasma 6 Wayland). The project folder was `~/openxplorer`, so its memory folder was `~/.claude/projects/-home-<user>-openxplorer/memory/`. On claude.ai it showed up as a bridge (Remote Control) session with origin `claude_code_cli`, using the fork as its source repo. Model claude-opus-5-5, effort medium, 1M context.
- **A new local session for each stretch of work:** each archived copy has its own local transcript id (156240cc, 10b3c426, 4e18b6b1, 6226e5bd, fa5fefb7, 961d9fa3, ...). Continuity lived in the memory files, not in the chat. One session opened with the user's "hi what happened in the past 2 days anything merged", and the manager rebuilt the picture from memory and GitHub.
- **Launch command:** not found in the transcripts. The app-only tools (`mcp__ccd_session__start_session`, `SendMessage`, `mark_chapter`, the "sidebar") show it was the desktop app, not a bare `claude` CLI.
- **Other tools it used:** Claude in Chrome (the user's logged-in browser) for everything on GitHub that needs a login, `mcp__terminal__read_terminal`, background Bash tasks for watchers, `TaskStop`, `SendUserFile`.
- **Memory files** (auto-loaded; an index line for each goes in `MEMORY.md`, and each file has front matter `name / description / metadata.type`):
  - `status-YYYY-MM-DD.md`: a running log of state, appended with `cat >> ... <<'EOF'` at every milestone: what was requested, branch heads, deb contents, test results, TODOs for the next session. A new file was started every week or so (`status-2026-11-09`, `-11-17`, `-11-21`, `-11-22`, `-12-03`).
  - `reference-pr-table.md`: one row per upstream PR, `| #321 | ✅ | branch: summary (deb 32) |`. ✅ means open and the user tested it; 🟣 means merged.
  - `reference-windows-vm.md`: how to drive the Windows VM, and facts found there.
  - `reference-claude-ai-fallback.md`: tricks for fetching things from job sessions through claude.ai in Chrome.
  - `project-owner-direction.md`: what the upstream owner wants (for example, the "Pure Windows mode" rule #464).
  - `feedback-*.md`, one rule each, written when the user complained: `feedback-reliability-before-looks` (top line: "crashes/hangs/data loss and everyday actions before any icon/pixel/looks work"), `feedback-reviews-must-cover-media`, `feedback-prune-fork-branches`, `feedback-no-machine-translations`, `feedback-fix-windows-diffs-without-asking`, `feedback-owner-default-windows-toggle`, `feedback-no-microsoft-art-on-fork`, `feedback-chase-missing-deliverables`, `feedback-command-bar-menu-switch`, plus `feedback-review-pr-text` and `feedback-ui-job-checklist` (named in links; I did not see their contents).
- **Keeping the PC awake while the user is away** (the user's own words): `systemd-run --user --unit=ox-awake systemd-inhibit --what=sleep:idle --why="..." sleep 12h`. The manager checked it with `systemctl --user is-active ox-awake` and stopped it with `systemctl --user stop ox-awake` once the work was verified. Rule: "Don't stop or restart that unit, the VM, or yourself while working."

## 2. Starting cloud job sessions

- **Tool:** the desktop app's `mcp__ccd_session__start_session`, not `create_session`. Typical arguments:
  ```
  target: "cloud", environment: "OpenXplorer", initiation: "user_asked",
  name: "<branch-name>", title: "<plain English title, e.g. '1 Network folders deep pass'>",
  effort: "high" (overnight jobs), context: "fresh" (later), background: "<2-4 sentence project context>",
  prompt: "<full brief>"
  ```
  The result reads: "Requested a cloud session ... The app creates it while this conversation is open in the app (within ~10 minutes)". So the user had to keep the chat **open on screen in the Code tab** until the jobs showed up in the sidebar. Otherwise it failed with "could not read the user's cloud environments right now (this conversation must be open in the Code tab ...)".
- **Cloud environment "OpenXplorer":** GTK, Xvfb/weston, a `tester` user and Rust 1.92.0 preinstalled. Briefs say "don't reinstall them".
- **How many:** usually 4 to 6 by day. Overnight it was 9, then 12 ("all 12 are in the sidebar, shutting down now"). Jobs were numbered for overlap: each job merges only **lower-numbered** jobs' branches that touch the same files ("a merge, never rebase").
- **Naming:** branch name = job name (`top-bugs`, `network-deep`, `pass-5-...`, `claude/windows-mode-switch`), always "never used before". Titles are plain English. Long-lived jobs were reused by **SendMessage to their title** (`to: "Pass 5: address bar"`, `recipient_kind: "name"`) for follow-ups, Codex findings and user bug reports.
- **Permission:** once the auto mode classifier blocked `start_session` ("judged this action dangerous"). The user switched the permission mode to manual and said "try starting it again". There was no allow-rule for `create_session` in what I read.
- **Brief template** (from the 9-job overnight batch; later briefs are shorter, same rules):
  - Job name, number, branch; "cut from the NEWEST upstream main, pushed to the fork. No PR, no deb."
  - AREA with concrete cases; Skip list; OVERLAP RULE.
  - Facts about the target product only from official docs, with cited URLs; anything else goes in a "NOT CONFIRMED, check in the VM" list.
  - RULES: follow AGENTS.md/CONTRIBUTING.md; fictional files; American spelling; ask through QUESTION before adding any dependency.
  - TEST FIRST: "a failing test per fix (must fail on main), then the fix".
  - CHECKLIST: one PASS/FAIL line per case; real input (xdotool under Xvfb and weston); 1x/2x, light/dark; no crash, no GTK criticals; rank by what a user would notice.
  - CAPTURES pushed as PNGs to the status branch: `<job>-<scale>-<theme>-<case>.png`.
  - CHECKS: the repo's check scripts, rustfmt, clippy. "Report only tests you ran; compare failures with unchanged main by test name."
  - PR TEXT file, STATUS BRANCH rules, IDENTITY rule (see below). "You have the whole night: be thorough."

## 3. How jobs reported back: the status branch

- An **orphan branch `status`** on the fork. Each job owns only its own files. Early layout was at the root: `<job>.txt`, `<job>-pr.md`, PNGs. Later it moved into `status/`: `status/<job>.txt`, `status/pr-<topic>.md`, and folders like `ours-address-clear-x/after.png`.
- **Status file format:** `STATUS: WORKING | DONE | BLOCKED` (the deb builder also wrote `PR-READY`), `HEAD: <branch> <sha>`, `QUESTION: none | ...`, `NOTE: one or two lines`, then PASS/FAIL lines, NOT CONFIRMED, CHANGED OWNER DECISIONS, and a VM CHECK section if needed.
- **Push discipline for jobs:** "fetch, rebase onto origin/status, push; retry on rejection; never force-push". Before each push, check that the work branch is based on upstream main (`git merge-base --is-ancestor`). Security problems: `STATUS: BLOCKED`, "QUESTION: needs the manager (private)", with no details anywhere public.
- **Watching on the PC:**
  - A systemd user service **`ox-status-watch.service`** ("Log changes on the OpenXplorer fork's status branch") kept a clone at `~/.local/state/ox-status/repo` and appended changes to `~/.local/state/ox-status/changes.log`. Its script was in `~/.local/bin/ox-status-watch`; I did not see its contents or its timer.
  - The manager armed a **background Bash watcher** after nearly every turn. It polled the log size every 60 s and exited on `^STATUS: (DONE|BLOCKED|PR-READY)|^QUESTION: [^n]`, which wakes the manager with a task notification. Later it polled `git fetch origin status` directly every 90 to 240 s, with a ~1 hour timeout, waiting for a given file or PNG.
  - Then it read the files with `git show origin/status:<file>`, using `grep -E '^(---|STATUS|HEAD|QUESTION|NOTE)'`.
  - It checked jobs through GitHub (`git ls-remote` branch heads), not through session APIs. Once it read a job's chat on claude.ai in Chrome. It used `list_sessions` once.
- **Chasing:** if a promised output (a screenshot, say) didn't arrive, re-request it at once and keep a watcher armed. Never just apologize (`feedback-chase-missing-deliverables`). When a job kept a capture only in its chat, the fallback was claude.ai → session → Outputs panel → save the PNG → `SendUserFile`.

## 4. How test builds reached the user

- **Combined test deb number NN:** one long-lived cloud session titled **"Combined test deb 13"** got a SendMessage such as "Please build combined test deb 66 ... start from UPSTREAM main <sha> ... Merge: 1. <branch> <sha> ...". It merged the exact heads into `test-combined-NN` and set version `<upstream version>+testNN`.
  - At first it compiled by hand (25+ minutes). The user complained ("40% time is doing the actual coding 60% waiting for deb") and turned down a local Rust install ("i dont want allat rust"). A job ("GitHub build that makes test debs automatically", branch `ci-deb-build`) then added **`.github/workflows/fork-test-deb.yml`** on the fork's main. The manager turned Actions on in Chrome and switched off the owner's workflows on the fork. After that the builder merges, the Action builds, and the deb is committed alone to **`claude/test-combined-NN-deb`**. The status file `test-combined-NN.txt` gives the DEB path, SHA256, Actions RUN URL, MERGES, SKIPPED, a CRASH RUN summary and the CHECKS.
- **Fetching on the PC (no `gh`, no token there):** `git fetch origin claude/test-combined-NN-deb`, then `git show <sha>:<file>.deb > ~/Downloads/ox-test/combinedNN/<pkg>_<ver>+testNN_all.deb`.
- **Checks before handing it over:** sha256 matches; every expected head `merge-base --is-ancestor` the build; `dpkg-deb -R` and grep for personal names; no third-party files (`*.dll`, `*.mun`, `*.ttf`); no passwordless polkit rule. Then delete the previous deb folder.
- **Install:** the **user** runs `sudo apt install ~/Downloads/ox-test/combinedNN/..._all.deb` in the session with the `!` bash prefix, because it needs the password. The manager waits with `dpkg-query -W -f='${Version}'`, then gives a short numbered test list. The user answers "1 fine 2 fine 3 fine".

## 5. Rules the user gave

- **Test before PR:** PRs go upstream only after the user tested them in a deb. When the manager opened 5 PRs untested, the user said "drafts. test." It converted them to drafts and marked them ready only after "1 fine ... 5 fine". If the user tested everything, just open the PRs; don't ask ("if i tested all of them then of course you should").
- **PR text:** jobs write `<job>-pr.md` with `# Title` (conventional style, e.g. `fix(network): Plain sentence`) and `# Body` that begins `Model: claude-opus-5-5` and `CLA: I agree`. It has a plain summary, a before/after table, CHANGED OWNER DECISIONS, NOT CONFIRMED and how it was tested. Early briefs ended with the Claude Code line. Neutral wording: "no mention of jobs, managers, sessions, VMs, reviews or status files". The manager linted each file before opening: CLA line, Model line, personal names, `claude.ai`/`session_` links, British spellings. Then it opened the PR in Chrome on the GitHub compare page (`upstream/compare/main...fork:branch?expand=1`), filling the title and body with JavaScript.
- **Identity:** commit only as the fork account's noreply address, with no Co-Authored-By or other trailers; grep diffs and status files for other names before each push.
- **Translations:** never let jobs fill translation catalogs (the user was angry at 599 machine-translated zh_CN strings).
- **Priorities:** crashes, hangs and data loss first, then everyday actions, then target-product differences, then looks. Review briefs must use real-world files (media, PDF, huge or corrupt files) and act on the previewed or selected file.
- **Decide by the rules; don't ask:** "why are u asking me instead of matching windows?" Ask only when no rule covers the case, and say why.
- **Branch hygiene:** offer early to delete merged and old `test-combined-*` branches ("WHY IN THE WORLD WOULD I NEED TEST COMBINED 29"). Deletion was done in Chrome by capturing the branch page's DELETE request and replaying it. Never touch the user's own branches.
- **Overnight:** before shutting down, the user lists the jobs. The manager starts them, the user waits until all are "in the sidebar" and then turns the PC off. Jobs keep going in the cloud; next morning the manager reviews the results.
- **Style:** plain, short answers; no jargon; say what to do next ("ok so what now"). The user replies to specific lines with `<!-- reply N -->` quote blocks.
- **Codex loop:** post `@codex review` on each upstream PR (in Chrome). Read the result from the `codex-review-state:v1` JSON in PR comments (via the public API with curl). Send each finding to the owning job ("fix it test-first ... push ... set STATUS: DONE").
- **Read-only third-party material:** the user's Windows drive is mounted `ro`. Facts go to jobs as text only, never as copied files.

## 6. Problems and fixes

- **Jobs didn't start while the chat wasn't on screen.** Fix: the user brings the Code tab to the front, then the manager retries.
- **The auto mode classifier denied `start_session`.** Fix: the user switched to manual mode.
- **Deb wait was the bottleneck.** Fix: a GitHub Actions workflow on the fork (see 4).
- **The PC has no GitHub write access** (`gh` not signed in, no token). Reads use public `git`/`curl`; writes (PRs, comments, branch deletes, Actions settings) go through Chrome. For a different project the manager suggested a deploy key with write access to a single repo, added by the user.
- **Missed crash in real use.** Fix: new review rules, plus a crash watcher: a background `journalctl --user -f` filtered for the app name and `critical|panicked|dumped|SIGSEGV|SIGABRT|Bail out`, re-armed after each hit and after compaction.
- **Fork branches piling up; machine translations; the manager asking too much; promised screenshots never arriving.** Each became a `feedback-*.md` rule.
- **Context:** the sessions reached 700k to 830k of 1M tokens. The fix was a fresh local session plus the memory files.
- **Duplicate sessions, deploy keys for pushing, and cache misses:** I found nothing specific on these in the pages I read.

## 7. Replicating it for PdfCraft

1. **Desktop app:** open `~/pdfcraft` (a clone of `addition-official/pdfcraft`) in the Claude desktop app's Code tab, with Claude in Chrome connected and signed in to the fork account.
2. **Cloud environment, e.g. "PdfCraft":** Rust toolchain, plus the sibling checkouts `craft-fonts` and `craft-libs` if builds need them (`CRAFT_FONTS_DIR` defaults to `../craft-fonts`). Repos: `addition-official/pdfcraft`, `addition-official/craft-libs`. Upstreams: `storytold/pdfcraft`, `storytold/craft-libs`. Note that AGENTS.md rule 9 puts reusable code in craft-libs and rule 10 wants storytold-only git deps at one merged rev, so a job that changes craft-libs needs its own craft-libs PR first.
3. **Fork setup:**
   - an orphan `status` branch;
   - `ox-status-watch`-style user service, e.g. `~/.local/bin/pc-status-watch` plus a systemd user unit/timer that fetches `status` and appends changes to `~/.local/state/pc-status/changes.log`;
   - optionally an Actions workflow that builds a test package from `test-combined-NN` into `claude/test-combined-NN-pkg`. Note that PdfCraft's AGENTS.md rule 17 says CI changes go in their own PR; this one lives only on the fork's main.
4. **Seed the memory folder** `~/.claude/projects/-home-<user>-pdfcraft/memory/` with `MEMORY.md`, `status-<date>.md`, `reference-pr-table.md`, `project-owner-direction.md`, and the generic `feedback-*` rules above: test-before-PR, reliability before looks, prune branches, no translations (in PdfCraft they belong in storytold/craft-i18n), decide by the rules, chase missing deliverables.
5. **Brief template:** reuse section 2 and swap in PdfCraft's checks (`cargo fmt --check`, `cargo clippy -p <crate> -- -D warnings`, `cargo test -p <crate>`, `cargo xtask parity/layers/assets/wasm`, or `cargo xtask ci`). Add AGENTS.md's own rules: one issue per PR, test that fails without the fix, hostile-input sweep for crash fixes, clean room (no GPL source, no copying other products), translations via craft-i18n, screenshots via `cargo xtask screenshots` with the accessibility tree.
   - **PR body:** the old OpenXplorer body began with `Model:` and `CLA: I agree`. For PdfCraft, check standards/pull-requests.md in storytold/craft-contrib before copying those lines, and end with the Claude Code attribution.
6. **Keep awake:** `systemd-run --user --unit=pc-awake systemd-inhibit --what=sleep:idle --why="PdfCraft jobs" sleep 12h`.
7. **Ask for one permission:** expect the auto mode classifier to block session starts. Either run the manager in manual mode or approve those calls once.
