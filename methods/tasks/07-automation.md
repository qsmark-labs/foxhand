# S05 — Shared CLI workflows and MCP

**Depends on:** S04.

**Status:** NOT STARTED (specification only).

## Inputs
systems/contracts/automation.md; systems/contracts/commands.md; systems/contracts/ownership.md

## Process
Implement JSON batch fail-fast, REPL and official stdio MCP. Use same dispatcher and scopes; no operator bypass via MCP; actual separate SDK client sees same session as CLI. Verify stdout framing and takeover blocks batch.

**Scope limit / stop:** 2–4h; SDK incompatibility is blocker with reproducer.

## Outputs
MCP protocol transcript with redacted secrets, batch results, tests, reusable agent workflow instructions.

**Acceptance mapping:** A19,A20; R06.

Record proof in `output/` and update `output/status.md`. Do not mark DONE without observed evidence.
