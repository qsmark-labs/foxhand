# FOX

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

- A script is a shell file with `fox` commands. Every command fails while a human has the page, so a script with `set -e` stops there. With `fox handoff` it asks for the human itself and goes on after `fox return`. [examples/papers.sh](examples/papers.sh) downloads a list of PDFs from many sites this way.
- The pointer moves and text is typed like by a person: about 2 s for a click in Chromium and 0.1 s for a letter. `--input-mode instant` makes one command fast. Text over 200 characters or with more lines goes in at once, like a paste, and so does `fill` or `type` inside `batch` or `find`, or with other flags.
- The agent picks the engine with `--engine`, also inside a script. The login moves along, the open page does not. Every engine must be on `PATH`.
  - `chrome` (default) does everything at about 500 MB.
  - `lightpanda` reads, fills forms and downloads attachments at 27 to 66 MB. It fails on a PDF that opens in the tab and cannot be taken over.
- `--session <name>` keeps logins and pages apart. The default is `default`.
- State is in `~/.local/share/fox/<session>`, saved logins in `~/.agent-browser`, not encrypted unless `AGENT_BROWSER_ENCRYPTION_KEY` is set.
- During a takeover the agent can neither act nor read, so it does not see a password being typed. The lock stops an agent that uses `fox`. An agent that calls agent-browser directly or edits the policy file gets around it.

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
