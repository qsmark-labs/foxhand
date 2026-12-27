# ADR-0005 — A Rust command on stock agent-browser (supersedes ADR-0004 route choice)

**Status:** approved by the owner on 2026-12-26 (route) and 2026-12-27 (this change of the constraint).

**Context:** F00 measured the candidates, see [selection](../../output/selection.md). Stock agent-browser 0.45.1 passed the owner's tests without a fork. PinchTab, the preferred Go route, downloads by URL only and gives control back after a timeout.

**Decision:**

1. FOX is a small Rust command over the unchanged agent-browser binary. It writes no browser daemon. Reason: the wanted features work already.
2. C01 is Rust or Go, no TypeScript or Bun.
3. The agent picks the engine, Chromium or Lightpanda, also inside a script. Obscura and Blood are left out: two engines are enough.
4. The pointer and typing act like a person by default.
5. Scripts are Rhai files run by `fox run`. Shell use stays.

**Declined:** a fork of PinchTab, a native Go daemon, a Rust library as the script interface.

**Consequences:**

- The product contract is [README](../../README.md). The contracts, slices and checks for an own daemon in `systems/`, `methods/` and `tools/` are not built and not a task list. R01–R07 and A01–A28 keep their meaning, and none of them is certified by the current tests.
- The takeover lock is weaker than [P0003](../0003-exclusive-authority.md) asks for. It stops an agent that uses `fox`. An agent under the same user can call agent-browser directly. A real boundary needs the browser under another user.
- The live page needs no token on loopback, and it accepts input also while the agent has control.

**Confirming test:** `make integration`.
