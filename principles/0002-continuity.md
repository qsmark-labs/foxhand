# Same session is a real contract

Status: proposed baseline awaiting founder confirmation.

**Trigger:** Every command, reconnect, or handoff.

**Rule:** Daemon owns browser process and document lifetime. CLI exit or a lease transition never restarts/reloads it. A crash is explicit, never simulated recovery.

**Why:** User needs a persistent normal browser, not stateless fetch.

**Violation:** The same tab ID is presented after a silent restart, or unsaved form state disappears.

**Enforced by:** F01 continuity/isolation; A02–A06, A14, A21–A22.
