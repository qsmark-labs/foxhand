# S04 — Human control without losing state

**Depends on:** S03.

**Status:** NOT STARTED (specification only).

## Inputs
systems/contracts/ownership.md; systems/contracts/stream.md; methods/ui-first.md

## Process
Implement lease transition and single dispatch check first; bounded frames on demand; loopback auth scoped links, view-only and control; real dashboard behind typed seam, coordinate mapping, controller disconnect/revocation. Use separate UI test browser to operate viewport and verify target form independently.

**Scope limit / stop:** 5–9h; cannot prove drain: PAUSED and block takeover; no fake dashboard release.

## Outputs
Real UI screenshots plus actual form-state/nonce/PID evidence; stale lease, wrong origin, scope and slow-viewer tests; no capture after detach.

**Acceptance mapping:** A13,A14,A15,A16,A17,A18,A24,A26; R05.

Record proof in `output/` and update `output/status.md`. Do not mark DONE without observed evidence.
