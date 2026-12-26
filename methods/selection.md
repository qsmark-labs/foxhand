# Route selection — bounded OSS gate

**Input:** P0 [requirements](../PRD.md), [A01–A28](review.md), [needs](../principles/needs.md), [ADR-0004](../principles/decisions/0004-reuse-first.md), [research](../systems/research.md).

## Step 1 — shared local proof
Create a disposable fixture with form/nonce, cookie gate, known attachment/Blob/inline PDF bytes, actual event logging, two origins. Pin versions and licensing. Standard headless Chrome with sandbox and TLS normal. No real credentials, public target scraping, or direct public ports. For each candidate capture actual commands, result, versions, browser PID/tab/document/field evidence, hash and failure status. Do not install untrusted code on valuable host. No Blood execution on this gate.

## Step 2 — candidate order
- PinchTab first: test same live tab and isolated processes, ref actions, actual web viewer input, scoped shares, original files. Exercise handoff across all mutation endpoints, including close/navigation and legacy client APIs. Specifically test timeout, disconnect, stale owner, competing request and in-flight action.
- Standard Chrome with Go CDP: prove the primitive loop, independent of higher-level candidate. Reuse fixture.
- GSD then agent-browser as reference/comparator where available within budget. They do not meet the Go constraint as primary runtime. No mandate to spend hours installing both if first decision has conclusive evidence; record NOT_RUN.
- Measure small equivalent workload, capture idle vs observed; defer full benchmark to S06. Do not equate reported binary sizes with total RAM.

## Step 3 — deterministic branch rule
| Result | Route | Next |
|---|---|---|
| Go-compatible stock passes core and all required contracts (or proves equivalent standard interface with founder acceptance) | A0 stock | Run full A01–A28 and packaging/verification; no speculative build. If equivalent stock interface differs, report precise mapping and ask only if choosing it would alter requested product semantics. |
| PinchTab passes primitives and gaps localized to owning Go paths, license and patch effort manageable | A1 patch/fork locally | U00, map upstream packages and all input routes; reuse completed functions and implement only failures in slices. Do not publish fork. |
| PinchTab fails essential primitives, requires rewriting the owning control plane, cannot securely gate legacy routes, or is impractical to build | C native Go | U00 then S00–S06 with existing contracts and fallback layout. |
| Only Rust stock fits, would require dropping Go | B conditional | Use as reference; continue C or A1 under unchanged Go constraint. Ask founder only if deciding to use Rust instead. |
| Required safe primitive fails on every supported baseline or environment cannot run it | BLOCKED | Record exact failure and unresolved capability; proceed only on independent tasks without inventing success. |

Do not choose solely by star counts or benchmark marketing. A local patch is reversible; major scope, ownership or trust changes need a real approval. A thin gateway with an exposed bypass cannot satisfy exclusive control. A timeout may leave PAUSED, never automatically restore agent mutation ownership.

## Step 4 — route evidence
Write output/selection.md (template in output/selection-template.md). List selected route, actual upstream commit/tag, license/notices, exact commands, test result matrix, package/entry-point correspondence, gaps and next task. A01–A28 still required under any route, and actual test names mapped. Adapt native fallback path checks to actual upstream boundaries in a documented mapping; no fake passing checks. Existing product test suites may count only when they demonstrate the precise acceptance condition with real evidence.

**Timebox:** 2–3 focused hours initially; estimates only. Finish smallest meaningful proof first, report blockers, do not claim unrun tests pass. Do not broaden to multiple production backends.
