# S01 — Session isolation and lifecycle

**Depends on:** S00.

**Status:** NOT STARTED (specification only).

## Inputs
systems/contracts/lifecycle.md; systems/contracts/configuration-and-security.md; systems/domain-sheet.md

## Process
Add unique profile, tabs/popups, close/reopen, stable selection and events; process supervision, error cleanup, bounded registry, persistent metadata. Verify two tabs coexist and 5 concurrent isolated cookie sessions.

**Scope limit / stop:** 3–5h; if isolation fails no other session expansion.

## Outputs
Actual browser test suite and deterministic crash/close evidence, safe process cleanup.

**Acceptance mapping:** A04,A05,A06,A21,A22; R01,R02.

Record proof in `output/` and update `output/status.md`. Do not mark DONE without observed evidence.
