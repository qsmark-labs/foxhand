# Exactly one mutation authority

Status: proposed baseline awaiting founder confirmation.

**Trigger:** Every browser mutation and ownership transition.

**Rule:** All agent/human adapters pass one typed dispatcher and session actor; current epoch and role are checked immediately before mutation. Transfer only after prior mutations drain; disconnect pauses.

**Why:** The human must trust takeover and know who controls the browser.

**Violation:** Concurrent actor input or stale epoch mutates after takeover.

**Enforced by:** F02 authority; A14–A17, A19–A20, A26.
