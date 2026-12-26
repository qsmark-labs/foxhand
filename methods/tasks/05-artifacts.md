# S03 — Original files and safe artifacts

**Depends on:** S02.

**Status:** NOT STARTED (specification only).

## Inputs
systems/contracts/artifacts.md; systems/contracts/configuration-and-security.md

## Process
Actual attachment, authenticated file, Blob and original inline PDF using authorized browser context; capture events before input; finalize securely within staging directory and validate. Print and screenshot separate artifact type. Test limits and failed downloads.

**Scope limit / stop:** 3–6h; inline original unavailable is explicit blocker not print fallback.

## Outputs
Actual SHA-256 and metadata, artifact paths, limit/path escape negative tests.

**Acceptance mapping:** A10,A11,A12; R04.

Record proof in `output/` and update `output/status.md`. Do not mark DONE without observed evidence.
