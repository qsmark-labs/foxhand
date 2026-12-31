# ADR-0008 — A file adds a browser (changes ADR-0005 point 3)

**Status:** approved by the owner on 2026-12-31.

**Context:** Two engines were fixed in the code. The owner wants to add most browsers easily. agent-browser already starts Chrome, Firefox and Lightpanda and attaches to anything that speaks the Chrome DevTools Protocol, and all of them take the same commands.

**Decision:**

1. An engine is data: a file `~/.config/fox/engines/<name>.toml` names the driver, the program and what it can do. Reason: a user or an agent adds a browser without a new version of fox.
2. Built in are one full engine, `chrome`, which is the default, and one light worker for scraping, `lightpanda`.
3. The driver `cdp` starts a browser agent-browser does not know and ends it with the session. Reason: only so Blood and most new engines fit.
4. `fox doctor <engine>` finds out what a browser can do. What it cannot do is refused at once, with the engines that can.

**Declined:** a Rust trait with one driver per browser, because the commands are the same for all. Own drivers for Obscura, because `cdp` starts it as well.

**Consequences:**

- Downloads do not work through `cdp`. That is a limit of agent-browser.
- An open browser keeps the definition it started with, also when its file changes.
- An engine file runs a program as the user.

**Confirming test:** [engines.sh](../../integration/engines.sh).
