# FOX

A headless browser for AI agents that keeps your logins, saves original files, and hands you the live page when only a human can go on.

## Why it exists

Agents drive a browser well until a page needs a login, a file, or the same steps two hundred times. FOX keeps the login, saves the original file from the page that is open, and runs the steps again as a script without an agent. When only a human can go on, it hands over the same live page and waits. It starts no window and uses a light engine where that is enough.

`fox` is a small Rust command on top of stock [agent-browser](https://github.com/vercel-labs/agent-browser), which already clicks, types and takes snapshots well. Use agent-browser alone when that is all you need. fox adds:

- **Takeover.** You work in the page the agent has open, and the agent is locked out until you give it back.
- **One login for all.** Sign in once per site. Every agent and script that starts later has it, from one encrypted file.
- **Scripts.** A file that downloads, fills and asks a human by itself, on several browsers at once, with no agent and no tokens.
- **Checked downloads.** The whole original file or nothing, and a `.pdf` is really a PDF.

## Install

It runs on Linux x86_64 and needs Google Chrome or Chromium. On Ubuntu take [Google's .deb](https://www.google.com/chrome/), because the Chromium there is a snap.

Download `fox-linux-x64.tar.gz` from the releases of this repository (`gh attestation verify fox-linux-x64.tar.gz --repo qsmark-labs/foxhand` proves where it was built), then:

```bash
tar -xzf fox-linux-x64.tar.gz && cd fox-linux-x64
./install.sh
```

Or clone the repository and run `./install.sh` there. That needs Rust 1.89 and a C linker.

| What | Where |
|---|---|
| `fox` | `~/.local/bin/fox` |
| agent-browser 0.45.1 (Apache-2.0) and Lightpanda 1.0.11 (AGPL-3.0), by the checksums in [tools.tsv](tools.tsv) | `~/.local/lib/fox` |
| the skill that teaches Claude Code to use fox, when `~/.claude` exists | `~/.claude/skills/fox` |
| the encrypted logins, and the key to them | `~/.local/share/fox/logins.enc`, `~/.config/fox/key` |

At its end `fox doctor` opens a page in both engines and names what is missing. Run `./install.sh` of a newer release to upgrade. To uninstall, run `fox close --all` and delete these paths. What agent-browser itself keeps is in `~/.agent-browser`.

## Use

```bash
fox open https://example.com          # any agent-browser command, in the agent's own session
fox snapshot -i                       # the controls of the page
fox click "a"
fox download "a.pdf" paper.pdf        # clicks it and saves the original file, the page stays open
fox download-url <url> paper.pdf      # the same for a direct address, with the login of the browser; open a page of that site first
fox take                              # the agent is locked out, a human works in the live page
fox return                            # the agent continues in the same page; Done on the live page does the same
fox handoff "Sign in, please" 30      # notify a human, take, wait up to 30 minutes for the return
fox --engine lightpanda open <url>    # a light engine, until the next close or --engine
fox doctor firefox                    # find out what a browser can do
fox status                            # every open browser, its memory, and what waits for a human
fox forget example.com                # from a terminal: remove the kept login of a site
fox close                             # stops the browser; nothing stops it by itself
```

- Every command exits with 0 or prints the reason and exits with another code, so shell scripts work.
- A command without an open page fails and says so. fox never replaces a browser that ended with an empty one.
- The pointer moves and text is typed like by a person: about 2 s for a click in Chrome and 0.1 s for a letter. `--input-mode instant` makes one command fast. Text over 200 characters or with more lines goes in at once, like a paste, and so does `fill` or `type` inside `batch` or `find`, or with other flags.

### Engines

The agent picks one with `--engine`, also inside a script. The login moves along, the open page does not.

- `chrome` (default) does everything at about 300 to 500 MB.
- `lightpanda` is the light worker for reading and scraping. It reads, fills forms and downloads attachments at 27 to 66 MB. It fails on a PDF that opens in the tab and cannot be taken over. fox turns its telemetry off.

**A file adds any other browser**, without a change of fox: `~/.config/fox/engines/<name>.toml`. After that `--engine <name>` and `open(url, "<name>")` know it. These are ready in [examples/engines](examples/engines):

| File | Login | Download | PDF in the tab | Takeover | Memory |
|---|---|---|---|---|---|
| [firefox.toml](examples/engines/firefox.toml) | yes | yes | no | yes | 580 MB |
| [blood.toml](examples/engines/blood.toml) | yes | no | no | yes | 110 MB |
| [obscura.toml](examples/engines/obscura.toml) | yes | no | no | yes | 50 MB |
| [brave.toml](examples/engines/brave.toml), and any other browser made from Chromium | like Chrome, not tried | | | | |

```toml
driver = "cdp"                                   # chrome, firefox, lightpanda or cdp
program = "blood-browser"                        # on PATH, or a full path
args = ["serve", "--cdp", "--port", "{port}"]    # only for cdp; {profile} is an empty folder of the session
can = ["login", "takeover"]                      # login, download, pdf, takeover; without it what the driver usually does
```

- `cdp` is for every browser that speaks the Chrome DevTools Protocol on a port. fox starts it and ends it with the session. agent-browser cannot download through it.
- `fox doctor <name>` tries the browser on a small local site and says what to write into `can`.
- A command an engine cannot do is refused at once and names the engines that can. Only a PDF in the tab shows itself after the wait for the file.
- `fox doctor` never gives a browser your kept logins. `--engine <name>` does, so try a new one with `fox doctor` first.
- You install these browsers yourself. A file runs a program as you, so use only files you trust.

### Sessions

Every agent has its own page. The session is named after `CLAUDE_CODE_SESSION_ID`. Another program sets `AGENT_BROWSER_SESSION`. `--session <name>` picks one by hand, and subagents need it, because they share the id of their parent. Without any of these it is `default`.

### Takeover

- The live page is the browser the agent uses, shown in yours. You click, scroll, type, go back, open an address and change tabs. **Done** gives it back.
- `fox take` and `fox handoff` print its address, `http://localhost:4848/<secret>/`. The secret is new for every takeover and ends with it.
- For another machine or a phone, redirect the port and keep the path: `tailscale serve --bg 4848` for your tailnet, or `ssh -L 4848:localhost:4848 <machine>`. Use HTTPS or a tunnel, because what you type goes through it.
- `fox handoff` shows a desktop notification. Set `FOX_NOTIFY` to a shell command to be told elsewhere. It gets the message as `$1` and the instructions as `$2`: `export FOX_NOTIFY='curl -s -d "$1" https://ntfy.sh/<your topic>'`.
- During a takeover the agent can neither act nor read, so it does not see a password being typed. Other sessions go on, but not with `batch`, `dashboard`, `close --all` or an address on port 4848.
- The lock is against mistakes, not against an agent that wants around it. An agent with a shell can call agent-browser itself or pretend to be a terminal. [SECURITY.md](SECURITY.md) says what fox protects and what not.

### Logins

- All sessions start with the same logins. `fox return` adds what is new in that browser and names the sites, so one takeover per site is enough. When you sign out during a takeover, that counts for all too.
- A browser that is already open does not get a new login. It has it after `fox close` and `fox open`.
- A login made without a takeover ends with the browser. So does a cookie that a site renews later: such a site asks again when the kept one is too old.
- A site that keeps its login only in IndexedDB asks again after every close.

## Scripts

`fox run <file.rhai> [argument]...` runs a [Rhai](https://rhai.rs/book) script. With `#!/usr/bin/env -S fox run` in the first line the file runs by itself.

```js
let page = open("https://example.com/login");
page.fill("#user", args[0]);
page.click("#signin");
try { page.download("#invoice", "invoice.pdf"); }
catch (error) { page.handoff(`Sign in, please: ${error}`, 30); }
```

[examples/papers.rhai](examples/papers.rhai) downloads a list of PDFs from many sites. It skips what is there, asks a human once per site that failed, and names what is missing. From cron, `papers.rhai <list.tsv> <directory> 0` asks nobody.

| Call | Does |
|---|---|
| `open(url)`, `open(url, engine)` | opens the page, on `"chrome"`, `"lightpanda"` or an engine with a file |
| `page.click(selector)`, `page.fill(selector, text)`, `page.press(key)` | act |
| `page.wait(selector)`, `page.wait(milliseconds)` | wait |
| `page.title()`, `page.url()`, `page.text(selector)`, `page.value(selector)`, `page.snapshot()` | return text |
| `page.js(code)` | runs JavaScript in the page and returns its value |
| `page.download(selector, file)` | clicks and saves the whole file or nothing; a `.pdf` name takes only a PDF |
| `page.download_url(url, file)` | the same for a direct address; what the browser shows itself, such as text or a picture, is a page and no file |
| `page.screenshot(file)` | saves a picture |
| `page.handoff(message)`, `page.handoff(message, minutes)` | asks a human and waits for the return; after the minutes it closes the page and throws |
| `page.run(["scroll", "down"])` | any other agent-browser command, returns what it prints |
| `parallel(list, browsers, \|page, item\| ...)` | calls the function with every item, on that many browsers at once, about 250 MB each; gives the answers in the order of the list |
| `page.open(url)`, `page.open(url, engine)` | the same as `open`, for the `page` of `parallel` |
| `append(file, line)` | adds a line to a file, also from `parallel` |
| `args`, `read_tsv(file)`, `exists(file)` | arguments, a table whose first line names the columns, a check for a file |

- A failed call throws, `catch` gets the reason. A human who runs `fox take` ends the script, past any `catch`.
- An error inside `parallel` does not stop the other items. At the end it throws the list of what failed, and then there are no answers. So save each result with `append`, or `catch` inside the function.
- Give `parallel` one item per site. Four browsers on one publisher got "429 Too Many Requests", one browser got all files.
- A script has its own session named like its file. `--session` picks another one. The browsers of `parallel` add a number to it.
- The browser is closed at the end of the script, also after an error or Ctrl-C. Only a human who ran `fox take` keeps it. After `kill -9` the next start of any browser closes it.
- A `kill` takes effect when the running command is done.
- A download that takes over 30 seconds to start and finish fails. The limit is agent-browser's.

## Reading map

- [SECURITY.md](SECURITY.md) — what fox protects and what not.
- [AGENTS.md](AGENTS.md) — rules for agents that change this repository.
- [Status](output/status.md) and [measurements](output/selection.md).
- [Principles](principles/README.md) and [decisions](principles/decisions/README.md).

Licence: [Apache-2.0](LICENSE).
