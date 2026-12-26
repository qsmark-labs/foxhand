# Requirements traceability

Canonical IDs are defined in [PRD](../PRD.md) and [review](../methods/review.md). These are a crosswalk, not new requirements.

| Need | Canonical R | Acceptance |
|---|---|---|
| Live persistence and hidden runtime | R01 | A01–A03, A21–A22 |
| Concurrent sessions and tabs | R02 | A04–A06 |
| Semantic interaction | R03 | A07–A09, A23, A27–A28 |
| Original file artifacts | R04 | A10–A12 |
| View/control and exclusive takeover | R05 | A13–A18, A24, A26 |
| CLI/batch/REPL/MCP | R06 | A19–A20 |
| Distribution, resource economy and verification | R07 | A25 plus full verify |
| Security/authorization | all applicable R | A02, A04, A12, A14–A17, A23–A24 |
| Alternative engines, additional platforms | P1/P2 | explicitly not full P0 acceptance |

Actual acceptance evidence is stored under output/ and mapped to test names and results.
