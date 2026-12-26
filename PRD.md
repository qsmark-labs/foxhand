# FOX — Product requirements and PSMT implementation plan

**Revision:** 2026-12-26 / PSMT v2.0  
**Status:** implementation-ready specification proposal; local full P0 target, first checkpoint prioritized; no implementation or runtime tests yet.  
**Target:** Linux amd64, local-first, single-user workstation, agent-driven browser workflows.  
**Release hypothesis:** personal utility / reproducible open-source demo, not commercial hosting.  
**Planning method:** weekend-product-research + psmt_planning from the supplied Product research project.

The release target is full P0, with a sharply bounded first working checkpoint. Engine selection is conditional on evidence, not preset. A Go main binary and Linux-first are constraints; a later implementation instruction authorizes local reversible work under these defaults. If a stricter weekend deadline is specified, stop at an honestly labeled checkpoint without marking deferred tests green.

## Product thesis

For developers whose coding/research agents need to use real web applications and collect files, FOX gives the agent a persistent terminal-controlled browser and gives the operator an exclusive live takeover in the same tab, without local desktop windows or repeated login. Reliability, low overhead, and predictable ownership beat a large feature list. Existing PinchTab, GSD Browser and agent-browser provide much of the control surface; the possible differentiator is a measurable, locally owned, explicit handoff and artifact contract, not simply having a browser CLI. See [needs](principles/needs.md), [research evidence](systems/research.md) and [selection method](methods/selection.md).

**North-star:** an agent opens a local authenticated fixture, fills an unsaved form, the human takes the same live tab in a web viewport, agent mutations are denied, human edits it, hands back control, agent observes the edit and downloads the original expected PDF bytes. PID, tab ID and document identity are unchanged across handoff. No screenshot production remains after last observer leaves.

### Release scope

| ID | P0 full release outcome | Tests | Slice |
|---|---|---|---|
| R01 | One invisible, sandboxed browser per persistent named session, stable CLI reconnect | A01–A03, A21–A22 | S00, S01 |
| R02 | Independent sessions, tab addressing, retained profile | A04–A06 | S01 |
| R03 | Bounded semantic snapshots, unique locators, safe actions and stable errors | A07–A09, A23, A27–A28 | S02 |
| R04 | Native attachment, authenticated file, Blob and original inline PDF; stored artifacts and limits | A10–A12 | S03 |
| R05 | Real browser viewport, view-only or exclusive controller, explicit return | A13–A18, A24, A26 | S04 |
| R06 | JSON batch/REPL and stdio MCP sharing one dispatcher | A19–A20 | S05 |
| R07 | Reproducible installation, proof of no unbounded growth, measured performance and release evidence | A25 plus `make verify` | S06 |

P1/P2: Blood experimental graphical backend (security and isolation gate), explicit HTTP-only and Lightpanda nonvisual backend, WPE graphical engine experiment, Firefox/BiDi, shell performance certification, browser-context sharing, broader platform support or remote hosting. No P1 implementation before full P0 passes. Detailed non-goals and technology decision in [boundaries](systems/boundaries.md).

### First reward loop / weekend checkpoint

Start with F00 (bounded OSS feasibility and route selection), U00 (domain-first interaction prototype), S00 (walking skeleton; adapt or reuse proven features on route A). Then complete enough of S01–S04 to demonstrate the north-star for one session, one tab, one local fixture, real native attachment and original inline PDF if feasible. No fake handoff or fake download. Ship as a **checkpoint/demo** only if safe and honestly scoped; it does not certify 5 sessions, broad inputs, MCP, all downloads or remote shares until full acceptance. The full product scope is above; see explicit time estimates in [slice plan](methods/slices.md).

### Release-level and market check

Start as a personal utility/OSS demo with one install command sequence, one verified scenario and clear limitations. No payment, SaaS, user acquisition automation or public exposure in P0. Hypothesis: a deterministic handoff plus local artifacts saves enough time to adopt over stock PinchTab, GSD or agent-browser. Validate with 3–5 consenting developers using the same fixture and their own authorized workflow; record task completion time, successful handoffs, error rate and preference versus the baseline. Initial success hypothesis: at least 3 of 5 finish without help and at least 2 choose to keep using FOX. This is a proposed threshold, not measured demand. If stock Go-compatible PinchTab suffices, prefer configuration or a focused upstream contribution over a redundant product. Rust substitutes require explicit permission to relax Go. No outreach without approval.

### Source of truth and route

This directory is the only canonical specification. R01–R07 and A01–A28 are stable IDs. A § reference names a numbered section in [boundaries](systems/boundaries.md), [fitness](systems/fitness.md), [review](methods/review.md) or the [contracts](systems/contracts/README.md). ADR-0004 supersedes ADR-0001 for route selection. Product contracts and acceptance tests apply regardless of the route.

- Principles: [index](principles/README.md), [glossary](principles/glossary.md), [ADRs](principles/decisions/README.md).
- Systems: [domain](systems/domain-sheet.md), [boundaries](systems/boundaries.md), [contract index](systems/contracts/README.md), [fitness](systems/fitness.md), [bottleneck](systems/bottleneck.md), [research](systems/research.md).
- Methods: [grilling](methods/grilling.md), [selection](methods/selection.md), [UI-first](methods/ui-first.md), [slices](methods/slices.md), [review](methods/review.md), [bootstrap](methods/bootstrap.md).
- Tools: [check mapping](tools/README.md), [check contracts](tools/check-contracts.md). Planned Go enforcement, not pre-implemented binaries.
- Evidence: [initial status](output/status.md). All research and tests must be distinguished from actual implementation evidence.

### Implementation prompt

Read `AGENTS.md` and `PRD.md`, then execute F00 and the [selection method](methods/selection.md). When the user instructs implementation, proceed autonomously with the authorized reversible route and ordered vertical slices, reusing passing functions rather than rewriting them. Do not stop after planning. Implement the full P0 or report a concrete blocked requirement; preserve the first complete checkpoint. Inspect the repo, preserve existing work, use one Go-compatible control plane plus the separately installed standard headless browser. Run real locally authorized tests; no mock-only release. Follow mechanical guards and exact task pass/fail tests. Do not auto-modify principles, relax Go or add P1/P2. Report actual results, blocked requirements and measured costs. No push, publish or deploy without authorization. Stop affected work only at a real safety/feasibility or unauthorized material decision; use reasonable reversible defaults without waiting for another planning round.
