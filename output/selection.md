# F00 route selection

Date: 2026-12-26. Arch Linux amd64, Chromium 159.0.8154.112, Go 1.27.5.
Fixture: `integration/fixture` (login, form with a per-load nonce, attachment, blob and inline PDF). All downloads are compared with the SHA-256 the fixture prints.

The owner relaxed C01 on 2026-12-26: Go or Rust, no TypeScript or Bun to write.

**Proposed route: B, stock agent-browser without a fork**, plus a thin command for take and return. Awaiting the owner's approval.

| Test | agent-browser 0.45.1 (Rust, Apache-2.0) | GSD Browser 0.2.4 (Rust, Apache-2.0) | PinchTab 0.15.2 (Go, MIT) |
|---|---|---|---|
| Invisible by default | PASS | FAIL, `headless` defaults to false | PASS |
| Same tab across CLI calls | PASS | PASS | PASS |
| Download by clicking in the page | PASS, attachment and blob | UNSUPPORTED, no download command | UNSUPPORTED, takes a URL only |
| Inline PDF, original bytes | FAIL stock; PASS after setting the link's `download` attribute | NOT_RUN | NOT_RUN |
| Saved script, run twice | PASS, about 1 s each | NOT_RUN | NOT_RUN |
| Agent locked out during takeover | PASS through the policy file | FAIL, `type`, `eval`, `navigate` and `batch` all ran | PASS for `fill`, `eval`, `nav`, `reload` |
| Lock never returns to the agent by itself | PASS, a file has no timeout | NOT_RUN | FAIL when a timeout is set, `fill` ran after it |
| Human edits the locked tab in the live view | PASS, same nonce | NOT_RUN | NOT_RUN |

## How the lock works

agent-browser re-reads its `--action-policy` file before every command, and the live view does not pass through that policy.

- Human takes over: `{"default":"deny","allow":["snapshot","get"]}`
- Human returns: `{"default":"allow"}`

Refused while locked: `fill`, `eval`, `open`, `reload`, `tab new`, `press`, `find ... fill`, `download`, `batch`, `close`. `snapshot` and `get` still worked.

## Known gaps

- The lock stops an agent that follows the rules. An agent under the same user can rewrite the file or pass another policy.
- The live view accepts input at any time, so a human can also type while the agent holds control.
- The `download` attribute works for links on the page's own origin only. A PDF from another origin is untested.
- The dashboard on loopback needs no token.
- `keyboard type` into the live view once moved focus to the dashboard's chat box. Single key presses worked. Cause unknown.
- Not tested: an action still running when the human takes over, capture stopping after the last viewer leaves, memory, persistent profile.
