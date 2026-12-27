# FOX

## Why it exists

Agents drive a browser well until a page needs a login, a file, or the same steps two hundred times. FOX keeps the login, saves the original file from the page that is open, and runs the steps again as a script without an agent. When only a human can go on, it hands over the same live page and waits. It starts no window and uses a light engine where that is enough.

## Use

`fox` is a small Rust command on top of stock [agent-browser](https://github.com/vercel-labs/agent-browser) 0.45.1. The rest of the specification is not built.

```bash
./install.sh                  # fox, agent-browser 0.45.1 and Lightpanda 1.0.11 into ~/.local/bin, the agent skill into ~/.claude/skills/fox
qsm-secrets set fox-logins    # the key for the logins: a long random text, asked once and kept in your keyring
fox doctor                    # tries both engines and names what is missing
```

It runs on Linux x86_64 and needs Chromium, and Rust to build it. The tools are installed only with the checksums in [tools.tsv](tools.tsv).

```bash
fox open https://example.com          # any agent-browser command, in the agent's own session
fox download "a.invoice" invoice.pdf  # saves the original file, the page stays open
fox take                              # the agent is locked out, a human works in the live page
fox return                            # from a terminal: the agent continues in the same page
fox --engine lightpanda open <url>    # a light engine, until the next close or --engine
fox handoff "Sign in, please"         # in a script: notify a human, take, wait for the return
fox status                            # every open browser, its memory, and what waits for a human
fox close                             # stops the browser; nothing stops it by itself
```

- Every command exits with 0 or prints the reason and exits with 1, so shell scripts work. Every command fails while a human has the page.
- The pointer moves and text is typed like by a person: about 2 s for a click in Chromium and 0.1 s for a letter. `--input-mode instant` makes one command fast. Text over 200 characters or with more lines goes in at once, like a paste, and so does `fill` or `type` inside `batch` or `find`, or with other flags.
- The agent picks the engine with `--engine`, also inside a script. The login moves along, the open page does not. Every engine must be on `PATH`.
  - `chrome` (default) does everything at about 500 MB.
  - `lightpanda` reads, fills forms and downloads attachments at 27 to 66 MB. It fails on a PDF that opens in the tab and cannot be taken over.
- Every agent has its own page: the session is named after `CLAUDE_CODE_SESSION_ID`. Another program sets `AGENT_BROWSER_SESSION`. `--session <name>` picks one by hand, and subagents need it, because they share the id of their parent. Without any of these it is `default`.
- All sessions start with the same logins. `fox return` adds what the human signed in to, so one handoff per site is enough for all agents. An agent cannot change or lose them. A login made without a handoff ends with the browser.
- The logins are one encrypted file, `~/.local/share/fox/logins.enc`. Without the key nothing is saved and `fox return` says so. A site that keeps its login only in IndexedDB asks again after every close.
- An open browser has its files in `~/.local/share/fox/<session>` and `~/.agent-browser/sessions`, readable for your user. They are removed when it closes, or after a crash at the next start.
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
| `parallel(list, browsers, \|page, item\| ...)` | calls the function with every item, on that many browsers at once, about 250 MB each; gives the answers in the order of the list |
| `page.open(url)`, `page.open(url, engine)` | the same as `open`, for the `page` of `parallel` |
| `page.wait(selector)`, `page.wait(milliseconds)` | wait |
| `page.title()`, `page.url()`, `page.text(selector)`, `page.value(selector)`, `page.snapshot()` | return text |
| `page.js(code)` | runs JavaScript in the page and returns its value |
| `page.download(selector, file)` | clicks and saves the whole file or nothing; a `.pdf` name takes only a PDF |
| `page.screenshot(file)` | saves a picture |
| `page.handoff(message)` | asks a human and waits for the return |
| `page.run(["scroll", "down"])` | any other agent-browser command, returns what it prints |
| `args`, `read_tsv(file)`, `exists(file)` | arguments, a table whose first line names the columns, a check for a file |

- A failed call throws, `catch` gets the reason. A human who runs `fox take` ends the script, past any `catch`.
- A script has its own session named like its file. `--session` picks another one. The browsers of `parallel` add a number to it.
- The first error inside `parallel` lets the running calls end, starts no other and throws.
- Give `parallel` one item per site. Four browsers on one publisher got "429 Too Many Requests", one browser got all files.
- The browser is closed at the end of the script, also after an error or Ctrl-C. Only a human who ran `fox take` keeps it. Ctrl-C ends a handoff and closes its page.
- A `kill` takes effect when the running command is done.
- A download that takes over 30 seconds fails. The limit is agent-browser's.

## Reading map

- [AGENTS.md](AGENTS.md) — rules for agents that change this repository.
- [Status](output/status.md) and [measurements](output/selection.md).
- [Principles](principles/README.md) and [decisions](principles/decisions/README.md).
- [PRD](PRD.md), [systems](systems/README.md), [methods](methods/README.md), [tools](tools/README.md) — the proposal for a larger daemon, not built.
