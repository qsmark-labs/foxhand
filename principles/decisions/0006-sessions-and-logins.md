# ADR-0006 — One session per agent, one shared encrypted login

**Status:** approved by the owner on 2026-12-27.

**Context:** Two agents in the session `default` overwrote each other's page. Every session kept its own login as a readable file, and a closed Chromium profile held readable cookies.

**Decision:**

1. An agent gets a session named after itself. Reason: parallel agents must not overwrite the page of each other.
2. All sessions start with one shared login. Only `fox return` adds to it, and only what changed since the browser started. So an agent that is logged out, or clears its cookies, does not take the login from the others. The start of the browser counts, not the takeover, because many sites set their cookie before the login and only the server knows that it now belongs to a user. So a login the agent made earlier in the same browser is kept too.
3. The shared login is encrypted with XChaCha20-Poly1305. The key `fox-logins` is in `qsm-secrets`, and the person stores it. Without a key no login is written.
4. The folder of a session is removed when its browser closes.
5. Scripts run on more browsers at once with `parallel`. Reason: hundreds of pages have to be done in minutes.
6. `fox status` shows what runs, what it takes and what waits for a human.
7. One command installs fox and the tools it was tested with, by checksum, and `fox doctor` checks the result.

**Consequences:**

- A login that a site keeps in IndexedDB is lost at close.
- A login that an agent makes without a handoff, or a cookie that a site renews later, ends with the browser.
- While a browser is open, its profile and the state it started with are readable files of the user, with access for that user only.
- Subagents of one Claude Code session share its id. Each needs its own `--session`.

**Confirming test:** [agents.sh](../../integration/agents.sh).
