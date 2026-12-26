# S06 — Verification, diagnostics and release

**Depends on:** S05.

**Status:** NOT STARTED (specification only).

## Inputs
methods/review.md; systems/fitness.md; tools/check-contracts.md; methods/bootstrap.md

## Process
Run full acceptance, race checks, Go guards, vulnerability scan, clean-context verification on fresh fixture, benchmark actual 1/5/10 sessions and attach/detach. Release notes and install demo; evidence every A ID and issue. No deployment/publications.

**Scope limit / stop:** 3–5h; no required skipped tests; missing measurement reported, not invented; functional failures block release.

## Outputs
dist/fox, all test logs and actual benchmark JSON/summary, screenshot evidence, implementation report, no placeholder.

**Acceptance mapping:** A25 + all A01–A28; R07.

Record proof in `output/` and update `output/status.md`. Do not mark DONE without observed evidence.
