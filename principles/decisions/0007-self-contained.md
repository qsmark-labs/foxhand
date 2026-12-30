# ADR-0007 — Self-contained, and usable without a person (changes ADR-0006 points 2, 3 and 7)

**Status:** approved by the owner on 2026-12-31.

**Context:** Three independent reviews before the first public release. The key of the logins came from a private tool, so a stranger could keep no login. The installer wrote over an agent-browser the user already had. A script could not save a file by its address or a result, one error stopped all of `parallel`, and a login at night waited without an end.

**Decision:**

1. fox needs no tool of its owner. It makes the key itself, 32 random bytes in `~/.config/fox/key`, for this user only, not next to the logins. Reason: fox must be self-contained.
2. The pinned tools live in `~/.local/lib/fox`, where fox looks first. Nothing the user installed is replaced.
3. Scripts get `download_url` and `append`, and `parallel` runs every item and reports all errors at the end.
4. A handoff takes a limit in minutes, and `FOX_NOTIFY` is a command that tells a human who is not at the desktop.
5. `fox forget <site>` removes a kept login. Signing out during a takeover counts for all sessions, on the site where the human was last.
6. The documents of the larger daemon are deleted. The numbered principles stay.

**Declined:** the system keyring, because it is locked for cron and missing on a server. A command that supplies the key, because one path is enough.

**Consequences:**

- A copy of the whole home directory holds the key and the logins. A copy of `~/.local/share/fox` alone opens nothing.
- When the limit of a handoff passes while the human still works, the page is closed.
- The takeover lock stays cooperative, see ADR-0005. fox now says so, refuses `connect`, and checks that the live page on port 4848 is its own.

**Confirming test:** `make integration`.
