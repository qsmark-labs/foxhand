# FOX

## Why it exists

Agents drive a browser well until a page needs a login, a file, or the same steps two hundred times. FOX keeps the login, saves the original file from the page that is open, and runs the steps again as a script without an agent. When only a human can go on, it hands over the same live page and waits. It starts no window and uses a light engine where that is enough.

## Use

`fox` is a small Rust command on top of stock [agent-browser](https://github.com/vercel-labs/agent-browser) 0.45.1. The rest of the specification is not built.

It needs `agent-browser` and Chromium on `PATH`. Build it with `make build`, the result is `dist/fox`.

```bash
fox open https://example.com          # any agent-browser command, in a session that keeps its login
fox download "a.invoice" invoice.pdf  # saves the original file, the page stays open
fox take                              # the agent is locked out, a human works in the live page
fox return                            # from a terminal: the agent continues in the same page
fox --engine lightpanda open <url>    # a light engine, until the next close or --engine
fox handoff "Sign in, please"         # in a script: notify a human, take, wait for the return
fox close                             # stops the browser; nothing stops it by itself
```

- Every command exits with 0 or prints the reason and exits with 1, so shell scripts work. Every command fails while a human has the page.
- The pointer moves and text is typed like by a person: about 2 s for a click in Chromium and 0.1 s for a letter. `--input-mode instant` makes one command fast. Text over 200 characters or with more lines goes in at once, like a paste, and so does `fill` or `type` inside `batch` or `find`, or with other flags.
- The agent picks the engine with `--engine`, also inside a script. The login moves along, the open page does not. Every engine must be on `PATH`.
  - `chrome` (default) does everything at about 500 MB.
  - `lightpanda` reads, fills forms and downloads attachments at 27 to 66 MB. It fails on a PDF that opens in the tab and cannot be taken over.
- `--session <name>` keeps logins and pages apart. The default is `default`.
- State is in `~/.local/share/fox/<session>`, saved logins in `~/.agent-browser`, not encrypted unless `AGENT_BROWSER_ENCRYPTION_KEY` is set.
- During a takeover the agent can neither act nor read, so it does not see a password being typed. Other sessions go on, but not with `batch`, `dashboard`, `close --all` or an address on port 4848, which is the live page. The lock stops an agent that uses `fox`. An agent that calls agent-browser directly or edits the policy file gets around it.

## Scripts

`fox run <file.rhai> [argument]...` runs a [Rhai](https://rhai.rs/book) script. With `#!/usr/bin/env -S fox run` in the first line the file runs by itself. [examples/papers.rhai](examples/papers.rhai) downloads a list of PDFs from many sites and asks a human for the logins.

```js
let page = open("https://example.com/login");
page.fill("#user", args[0]);
page.click("#signin");
try { page.download("#invoice", "invoice.pdf"); }
catch (error) { page.handoff(`Sign in, please: ${error}`); }
```

| Call | Does |
|---|---|
| `open(url)`, `open(url, engine)` | opens the page, on `"chrome"` or `"lightpanda"` |
| `page.click(selector)`, `page.fill(selector, text)`, `page.press(key)` | act |
| `page.wait(selector)`, `page.wait(milliseconds)` | wait |
| `page.title()`, `page.url()`, `page.text(selector)`, `page.value(selector)`, `page.snapshot()` | return text |
| `page.js(code)` | runs JavaScript in the page and returns its value |
| `page.download(selector, file)` | clicks and saves the whole file or nothing; a `.pdf` name takes only a PDF |
| `page.screenshot(file)` | saves a picture |
| `page.handoff(message)` | asks a human and waits for the return |
| `page.run(["scroll", "down"])` | any other agent-browser command, returns what it prints |
| `args`, `read_tsv(file)`, `exists(file)` | arguments, a table whose first line names the columns, a check for a file |

- A failed call throws, `catch` gets the reason. A human who runs `fox take` ends the script, past any `catch`.
- A script has its own session named like its file, so its logins are kept for the next run. `--session` picks another one.
- The browser is closed at the end of the script, also after an error or Ctrl-C. Only a human who ran `fox take` keeps it. Ctrl-C ends a handoff and closes its page.
- A `kill` takes effect when the running command is done.
- A download that takes over 30 seconds fails. The limit is agent-browser's.

## Start here

Open this directory in Claude Code or Codex and give the agent this prompt:

> Read AGENTS.md and PRD.md, then carry out the implementation prompt at the end of PRD.md.

## Reading map

- [PRD](PRD.md) — product, P0/acceptance mapping, implementation target.
- [AGENTS.md](AGENTS.md) — local agent entry point and rules.
- [Principles](principles/README.md) — needs, constraints, invariants, ADRs.
- [Systems](systems/README.md) — domain, precise API/engine/ownership/artifact contracts, fitness, research ledger.
- [Methods](methods/README.md) — F00 selection, UI-first contract, vertical tasks and review.
- [Tools](tools/README.md) — mechanical checks and Go enforcement contracts (implementation work, not prebuilt binaries).
- [Status](output/status.md) — current execution status and the measured route selection.

Estimate for a full custom build: 30–56 focused engineering hours, not a promise. The weekend target is a checkpoint, not the full release. PinchTab is the first reuse candidate, GSD Browser and agent-browser are comparisons, and Blood is a deferred experimental engine. See [ADR-0004](principles/decisions/0004-reuse-first.md).

This directory is the only source of truth. R01–R07 and A01–A28 are stable IDs. Runtime findings choose the route; they do not rewrite the principles.
