# F00 route selection

Date: 2026-12-26. Arch Linux amd64, Chromium 159.0.8154.112, Go 1.27.5.
Fixture: `integration/fixture` (login, form with a per-load nonce, attachment, blob and inline PDF). All downloads are compared with the SHA-256 the fixture prints.

The owner relaxed C01 on 2026-12-26: Go or Rust, no TypeScript or Bun to write.

**Route: B, stock agent-browser without a fork**, plus a small Rust command for take, return and profile setup. Decision 1, approved by the owner on 2026-12-26: "features work", so FOX does not write its own browser daemon.

| Test | agent-browser 0.45.1 (Rust, Apache-2.0) | GSD Browser 0.2.4 (Rust, Apache-2.0) | PinchTab 0.15.2 (Go, MIT) |
|---|---|---|---|
| Invisible by default | PASS | FAIL, `headless` defaults to false | PASS |
| Same tab across CLI calls | PASS | PASS | PASS |
| Download by clicking in the page | PASS, attachment and blob | UNSUPPORTED, no download command | UNSUPPORTED, takes a URL only |
| Inline PDF, original bytes | FAIL stock; PASS with the profile preference below, also from another origin | NOT_RUN | NOT_RUN |
| Saved script, run twice | PASS, about 1 s each | NOT_RUN | NOT_RUN |
| Agent locked out during takeover | PASS through the policy file | FAIL, `type`, `eval`, `navigate` and `batch` all ran | PASS for `fill`, `eval`, `nav`, `reload` |
| Takeover while a script runs | PASS, the script stopped with exit 1 at its next action | NOT_RUN | NOT_RUN |
| Login survives a browser restart | PASS with `--restore`; `--profile` alone loses session cookies | NOT_RUN | NOT_RUN |
| Lock never returns to the agent by itself | PASS, a file has no timeout | NOT_RUN | FAIL when a timeout is set, `fill` ran after it |
| Human edits the locked tab in the live view | PASS, same nonce | NOT_RUN | NOT_RUN |

## How the lock works

agent-browser re-reads its `--action-policy` file before every command, and the live view does not pass through that policy.

- Human takes over: `{"default":"deny","allow":["snapshot","get"]}`
- Human returns: `{"default":"allow"}`

Refused while locked: `fill`, `eval`, `open`, `reload`, `tab new`, `press`, `find ... fill`, `download`, `batch`, `close`. `snapshot` and `get` still worked.

An action already running when the lock is written still finishes. Commands of one session run one after another: a `get url` sent after the lock returned only when that action was done. The take command must wait for it before it says the human has control.

## Inline PDF

Stock agent-browser times out on a PDF that opens in the tab. The fix is a preference in the profile, written before the first launch: `{"plugins":{"always_open_pdf_externally":true}}` in `<profile>/Default/Preferences`. The click then downloads the original bytes, and neither the page nor the link changes.

## Known gaps

- The lock stops an agent that follows the rules. An agent under the same user can rewrite the file or pass another policy.
- The live view accepts input at any time, so a human can also type while the agent holds control.
- `--restore` saves cookies and localStorage to disk, unencrypted unless `AGENT_BROWSER_ENCRYPTION_KEY` is set. They are kept until `AGENT_BROWSER_STATE_EXPIRE_DAYS` is set, and `fox` removes that variable.
- The dashboard on loopback needs no token.
- `keyboard type` into the live view once moved focus to the dashboard's chat box. Single key presses worked. Cause unknown.
- Not tested: capture stopping after the last viewer leaves, memory.
