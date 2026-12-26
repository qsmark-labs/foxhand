# FOX — implementation handoff

This repository is a **specification only**. It contains no browser executable and claims no runtime proof. The product, its tests and the Go enforcement binaries are to be built by the implementing agent, or reused and certified.

## Start here

Open this directory in Claude Code or Codex and give the agent this prompt:

> Read AGENTS.md and PRD.md, then carry out the implementation prompt at the end of PRD.md.

## Reading map

- [PRD](PRD.md) — product, P0/acceptance mapping, implementation target.
- [AGENTS.md](AGENTS.md) — local agent entry point and rules.
- [Principles](principles/README.md) — needs, constraints, invariants, ADRs.
- [Systems](systems/README.md) — domain, precise API/engine/ownership/artifact contracts, fitness, research ledger.
- [Methods](methods/README.md) — F00 selection, UI-first contract, vertical tasks and review.
- [Tools](tools/README.md) — mechanical checks and Go enforcement contracts (implementation work, not prebuilt binaries).
- [Status](output/status.md) — current execution status (all NOT_STARTED), selection template.

Estimate for a full custom build: 30–56 focused engineering hours, not a promise. The weekend target is a checkpoint, not the full release. PinchTab is the first reuse candidate, GSD Browser and agent-browser are comparisons, and Blood is a deferred experimental engine. See [ADR-0004](principles/decisions/0004-reuse-first.md).

This directory is the only source of truth. R01–R07 and A01–A28 are stable IDs. Runtime findings choose the route; they do not rewrite the principles.
