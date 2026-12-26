# S02 — Reliable agent commands

**Depends on:** S01.

**Status:** NOT STARTED (specification only).

## Inputs
systems/contracts/commands.md; systems/contracts/engine-and-observation.md

## Process
Implement bounded AX/DOM snapshots and refs, CSS/role resolution, actionability, wait/nav, normal input, explicit dialog handling, structured errors. Test detached ref, covered/disabled and ambiguous target, timeout unknown outcome, no replay, denied 401/403/429.

**Scope limit / stop:** 3–6h; unsupported frame features clear errors; mandatory main-frame behavior cannot be skipped.

## Outputs
Actual fixture assertions and CLI JSON output, stale ref test, input events.

**Acceptance mapping:** A07,A08,A09,A23,A27,A28; R03.

Record proof in `output/` and update `output/status.md`. Do not mark DONE without observed evidence.
