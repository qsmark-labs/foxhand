# ADR-0003 — Scope and PSMT repository layout

Status: historical scope decision, retained; v2 defaults in PRD.md and ADR-0004 govern a later implementation instruction.

Decision: full prior FOX P0 with first small checkpoint and explicit larger effort estimate. PSMT plans bottom-up, code implements vertical use cases. Keep idiomatic root Go module (`cmd/`, `internal/`) and separate Go tools module (`tools/`), instead of adding a meaningless `src/` layer. Planning is files only (no MCP/database); product MCP is a user-facing adapter, not the planning harness. Canonical modular spec; the older flattened alternative is historical, not a simultaneous source of truth.

Correction to prior plan: perform F00 capability spike and U00 typed UI prototype before S00 real walking skeleton. A handoff request without connected controller lands in PAUSED with pending reason; DRAINING is transient only. Only one authenticated controller can transition into HUMAN. Detailed corrections in systems/contracts/ownership.md. ADRs live here, not duplicated in docs/adr. Old §19/20/23 are superseded by methods/slices, review and PRD prompt.

Consequences: first reward loop is small, but full verification takes longer than one weekend. No implicit deferral of P0. Human gates at material scope/safety changes; reversible details autonomously handled.

Confirmation: walk test, every requirement mapped to acceptance and slice, explicit owner approval, `make verify` evidence.
