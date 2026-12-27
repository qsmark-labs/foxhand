# ADR-0004 — Reuse before constructing FOX (supersedes ADR-0001 stack choice)

**Status:** superseded for the route by [ADR-0005](0005-rust-on-agent-browser.md). Was: proposed v2 implementation policy; founder still owns changes to durable scope/constraints. This package is a planning artifact. A later instruction to implement it authorizes the reversible local decision tree below, not publication or constraint relaxation.

**Context:** PinchTab already provides Go orchestration, semantic refs and documented tab handoff; GSD provides explicit collaboration and agent-browser provides a mature CLI/stream. Blood is promising but externally unaudited; its workers are not a security sandbox. See [research](../../systems/research.md).

**Decision:** choose exactly one production control plane at F00 from (A) verified stock or narrowly patched PinchTab (preferred Go route), (C) own minimal Go/Rod/standard headless Chromium (fallback), or (B) existing Rust CLI (only if founder explicitly relaxes Go). In all cases the unchanged P0 acceptance matrix is authoritative. Existing commands need not use our proposed names if a stock substitute is explicitly accepted; document equivalent mapping rather than inventing adapters. For a FOX-branded implementation, preserve external contracts or record explicit approval of behavioral deviations. Use no second privileged daemon or bypassable lease proxy.

**Reversible routing:** run the local fixture spike, then use [selection method](../../methods/selection.md). Implement against existing Go code if gaps are local and invariants can truly be enforced; otherwise use the detailed native-Go fallback. The selected engine remains standard Chrome initially. Do not select Blood/Lightpanda to satisfy full P0; no running Blood on a valuable host. No automatic fallback across live engines or website denials.

**Tradeoff:** upstream reuse saves implementation time but may introduce difficult-to-audit legacy routes or mismatched contracts. No-build can be optimal, but Go and actual user outcomes remain requirements. The proposed full native build estimate is not a weekend promise.

**Evidence gate:** F00 matrix records pinned versions, tests, PASS/FAIL/UNSUPPORTED/BLOCKED/NOT_RUN, route selection and reason. No unknown is a pass. Existing product claims do not certify P0; full A01–A28 required for release.

**Consequences:** no changes to R01–R07, A01–A28, lease/security/artifact invariants, or engine-independent first principles. Approval needed if dropping Go, widening remote trust or weakening scope; not for reversible authorized route selection under these constraints.
