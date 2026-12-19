# Status files

One file per job: `status/<job>.txt`. Extra files for a job go in `status/<job>/` or `status/<job>-*.md`.

Header lines, in this order:

    STATUS: WORKING|DONE|BLOCKED
    HEAD: <repo> <branch> <sha>
    QUESTION: none|<one line>
    NOTE: <1-2 plain lines>

then one `PASS <check>` or `FAIL <check>` line per check that ran.

Push rules:

- Work in a separate worktree for `claude/status`.
- Before pushing: `git fetch origin claude/status && git rebase origin/claude/status`.
- Push with `git push origin HEAD:claude/status`; on rejection fetch, rebase and retry, up to 5 times.
- Never force-push. Touch only your own job's files.
- After pushing, check with `git ls-remote origin claude/status` that it landed.
- Nothing personal: no names, emails, hardware, OS, time zones, links to chats or sessions, home paths or tokens.
