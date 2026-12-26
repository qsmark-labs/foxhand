# Verification and release review

Cheap → expensive: format/edit check; related unit test; Go vet and deliberate static analyzer; integration and race; five fitness checks; clean-context reproduction; CI full release gate + govulncheck. Hook output goes directly to coding agent, not a prose promise. Local checks can be bypassed, so CI repeats same Go checks. Agent should not invoke a separate reviewer unless available/authorized; fresh-context human review is valid. For UI, screenshot or recording plus real target-browser state tests. For bytes, compare original SHA-256. For benchmark, save actual raw data and sample count. Do not conflate first checkpoint with release.

At closure report R01–R07 -> A IDs -> commands, evidence paths, explicit pass/fail/skip and reason; rejected/deferred features, source versions, known safety limits, performance target misses and reproduction steps. No P0 skip accepted. Failures with unbounded runtime resource growth or authorization/ownership breaches block release. Actual environmental failure is not a product test result.

## 18. Test strategy and release acceptance matrix

Use test-first vertical slices. Core logic unit tests may use small fakes for state transition/time/error injection; the acceptance suite must use the actual browser and actual CLI subprocesses. No mocking core browser behavior in integration tests. Build a deterministic local HTTP fixture in Go with routes for forms, session cookies, SPA route changes, frames, popups, obscured/disabled targets, dialogs, downloads and long-running requests. Serve a valid small PDF fixture with known SHA-256, attachment vs inline variants, authenticated cookie gate, Blob-generated download and over-limit stream. Include a second local origin for cookie/frame tests. Do not rely on public sites or real credentials in CI.

### 18.1 Mandatory scenarios

| ID | Given / When / Then |
|---|---|
| A01 | No daemon; start twice concurrently -> exactly one daemon/socket; status returns live version. |
| A02 | Browser launches with no display variables -> actual page loads; sandbox not disabled. |
| A03 | CLI fills form then exits; new CLI snapshots same session/tab -> value and document nonce unchanged. |
| A04 | Five independent sessions set different cookies/storage on same origin -> no cross-session leakage; operations parallel. |
| A05 | Two tabs, one navigates/closes or popup opens -> correct stable IDs; other tab unchanged. |
| A06 | Close/reopen retained profile -> persistent cookie survives clean shutdown; unsaved form state not promised. |
| A07 | Snapshot then navigation/new snapshot/DOM removal -> old ref fails, never selects newly reused index. |
| A08 | Unique role/name, CSS and ref locators -> click/fill/type/select/check/hover actual targets; ambiguous/covered/disabled elements fail safely. |
| A09 | Back/forward/reload/SPA routes and timeout -> metadata correct, no blind side-effect retry. |
| A10 | Native attachment and authenticated download -> actual file, correct SHA-256 and session directory. |
| A11 | Inline PDF and JS Blob download -> original expected bytes; print PDF is separately valid generated file. |
| A12 | Dangerous filename, collision, symlink, limit, interrupted download -> no arbitrary write, no completed partial artifact. |
| A13 | Viewer attaches/detaches -> real frames only while subscribed; producer stops after last viewer; multiple viewers share source. |
| A14 | Human takeover using actual web UI -> same browser/tab/document, agent mutation rejected, human modifies form, resume requires fresh refs. |
| A15 | Control contention, view-only input, stale epoch, disconnect, lease release during queued input -> no unauthorized mutations. |
| A16 | Slow in-flight action and handoff -> queue drains or PAUSED, no mutation crosses epoch. |
| A17 | Expired/revoked token, wrong origin/host, invalid WS, cross-session path -> denied; active connections revoked. |
| A18 | Slow viewer + high frame count -> bounded queue, latest frame updates, other sessions unaffected. |
| A19 | Batch with successful steps and failing step -> indexed output, no later mutations; takeover stops batch. |
| A20 | MCP stdio initialized through real SDK client -> opens/snapshots/clicks same session as CLI, protocol stdout clean. |
| A21 | Browser crashes -> failed session, pending downloads/streams fail, another session still works. |
| A22 | Daemon shutdown -> owned browser processes exit, metadata persisted, socket removed; safe stale PID handling. |
| A23 | HTTP 401/403/429 fixture -> structured status/restriction, no automatic workaround/retry. |
| A24 | Snapshot contains password field and share token is used -> no sensitive values in snapshots/logs or URLs sent in HTTP requests. |
| A25 | Repeated 100 navigations + 100 stream connect/disconnect cycles -> bounded registry/queue/goroutine growth and cleanup. |
| A26 | Keyboard input, click, wheel and geometry mapping with scaled viewport -> event target and values correct in browser. |
| A27 | JS confirm/prompt fixture -> explicit dialog state and authorized accept/dismiss; takeover remains consistent. |
| A28 | CLI invalid args, no daemon, unsupported engine -> stable exit codes and valid JSON error envelopes. |

### 18.2 Test execution

The `make` targets are defined in [AGENTS.md](../AGENTS.md). Benchmarks report measured values only.

CI must install a compatible browser explicitly and run integration tests with an unprivileged user, headless and sandbox enabled. Local missing browser may be reported as a skipped integration lane, but release verification must fail if mandatory integration tests were skipped. Use ephemeral per-test home/socket dirs and loopback ports. Set test deadlines and cleanup with `t.Cleanup`. No flaky sleeps; wait on events/conditions with time bounds. Add UI end-to-end test via a separate browser instance driving the FOX dashboard, verifying the target browser independently. Race tests must cover registry, lease epoch, queue and stream fanout. Avoid hiding failures behind retries or broad test skips.

## 20. Deliverables and Definition of Done

- Selected Linux amd64 Go executable (for custom FOX build `dist/fox`; stock route must document executable and exact command equivalence); browser separately installed, one control plane.
- Embedded web dashboard with real live viewport, session/tab selection, authenticated view/control sharing and explicit human lease.
- Persistent session workflows, typed locator commands, file artifacts, JSON scripts, REPL and MCP tools.
- Source, pinned dependencies, Makefile, CI workflow, deterministic local fixtures and acceptance tests A01–A28.
- `README.md`: installation, exact verified smoke commands, XDG paths, troubleshooting, limitations, MCP configuration, dashboard sharing.
- `AGENTS.md`: repository rules and shortest repeatable verification loop; `docs/agent-usage.md`: CLI/MCP workflow guidance.
- `docs/protocol.md`: generated usage/wire reference linking canonical systems/contracts (no competing spec); `docs/security.md`: trust model, limits and safe deployment.
- `principles/decisions/`: reasons for selected engine, process-per-session vs shared process, streaming, leases, download implementation, and any deviation.
- `docs/implementation-report.md`: feature-to-test traceability, commands actually run, test counts/pass/fail/skipped, browser/Go versions, remaining blockers, measurements, security limitations, and deferred P1/P2 items. Include benchmark JSON/summary (or explicit reason measurement unavailable).

A release is done only when all mandatory P0 features and acceptance scenarios pass with actual browser evidence, no placeholder handlers or fake success, no critical known ownership/security flaws, and instructions reproduce the workflow on a clean supported Linux machine. A missing performance target is reported with measurements, not silently changed. A missing P0 capability is a blocker, not a successful release. Do not create a speculative multi-engine platform at the expense of the first real vertical workflow.

## 21. Post-P0 roadmap (not part of initial release gate)

1. Benchmark `chrome-headless-shell` against full Chromium. Certify lower-footprint mode only for capabilities actually supported, including download/print/visual tests.
2. Add explicit Go HTTP backend for authorized static resources. Maintain a distinct per-session cookie jar and artifact rules; no visual takeover, JS or browser-specific locator claims. Consider a DOM parser only if needed. No automatic switching from a blocked browser to HTTP.
3. Evaluate Blood Browser only in a disposable isolated test environment without secrets; sandbox/security audit is a blocker for trusted production use. Verify every graphical/byte/ownership capability before proposing release. Evaluate separately installed Lightpanda with supported CDP APIs on a controlled fixture matrix. Confirm licensing, downloads, snapshots, JS compatibility and memory. Mark faithful live view/remote human control unsupported; no pretending schematic images are normal rendering.
4. Evaluate standard Firefox/BiDi adapter, preserving same command and lease semantics. If a custom Firefox-derived engine is explicitly requested later, evaluate only standard supported capabilities and security updates.
5. Prototype WPE WebKit 2.54+ WPEPlatform headless integration with a small C sidecar. Validate actual WPE API signatures (do not assume WebKitGTK APIs identical), snapshot delivery, input, downloads, and ownership before implementing a production adapter. Benchmark x86-64 PSS; embedded ARM results are not equivalent. Cog is a reference, not a new production dependency.
6. Consider shared Chromium browser contexts for trusted same-user sessions if memory benchmarks justify it; retain process-per-session isolation mode. Test cookies, downloads, crashes, permissions and cross-context targeting. Do not advertise process-equivalent isolation for shared contexts.
