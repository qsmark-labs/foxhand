# Research and evidence ledger — 2026-12-26

Current decision: [ADR-0004](../principles/decisions/0004-reuse-first.md), executed by [F00](../methods/tasks/00-feasibility.md). The S-series is the current research; the E-series is earlier evidence that the principles and ADRs cite.

## OSS landscape

Research was verified against retrieved upstream documentation on 2026-12-26. Feature statements are documented, not locally tested. No ranking is a benchmark. Separate control-plane alternatives (which still need Chrome) from browser engines (which render or execute pages).

### Direct substitutes (test these before writing FOX)

| Project | Verified documented fit | Important missing evidence / downside | Suggestion |
|---|---|---|---|
| [PinchTab](https://github.com/pinchtab/pinchtab) — Go, MIT | ~30 MB Go control plane + installed Chrome; CLI/HTTP, daemon, parallel processes/profiles, AX refs, dashboard, previews, tab lock and handoff/resume. Docs: paused_handoff blocks action endpoints (409) until resume or optional timeout. [S1–S3] | Not 30 MB total browser RAM. Tab-scoped vs FOX session-wide lease. Docs indicate preview tiles, not proof of exclusive interactive headless browser control. Timeout may resume actions. Check input drain, every mutation path, original downloads, scoped share, capture stop. | **First choice for reuse/fork**. Keep the Go requirement. If gaps are small, contribute/fork rather than write full automation stack. |
| [GSD Browser](https://github.com/open-gsd/gsd-browser) — Rust, MIT/Apache-2.0 | Persistent daemon, isolated named sessions, versioned refs, JSON, batch, MCP, authenticated local workbench, live input, takeover/release/pause/step/sensitive mode, viewer capability and expiry. [S4] | Main implementation not Go. PDF export is not proof of original PDF/Blob download; security/lease coverage and idle costs untested. Large feature surface, verify pinned release. | **Strongest human-collaboration reference / possible no-build substitute** if Go can be relaxed. |
| [Vercel agent-browser](https://github.com/vercel-labs/agent-browser) — native Rust CLI | Namespaced persistent browser sessions, snapshots, scriptable command surface, WebSocket viewport/input, dashboard, latest-frame strategy, optional ack pacing; macOS PiP supports control/return. [S5–S7] | Not Go; live pair browsing is not proof of exclusive lease across CLI/MCP. Dashboard access isn't necessarily a session-scoped share. Check exact downloads and frame-stop behavior. | **Baseline for agent UX and streaming**; test stock first if language relaxable. |
| [browser-harness](https://github.com/browser-use/browser-harness) / [Browser Use](https://github.com/browser-use/browser-use) | MIT, existing logged-in Chrome integration, persistent REPL/programmatic CDP helpers; Browser Use adds model-driven agent layer. [S8] | Existing personal profile extends trust and secret exposure, not default FOX isolation; Python/agent runtime not needed. | Borrow REPL/workflow ideas, not extra model loop. |
| [BeatBrowser](https://github.com/BeatAPI/BeatBrowser) | MIT extension/bridge/CLI/MCP, existing Chrome login, background windows, pause/takeover. [S9] | Extension and personal Chrome paradigm; background window not guaranteed invisible or isolated. | Useful alternate product hypothesis if user prefers their existing interactive browser. |
| [Steel Browser](https://github.com/steel-dev/steel-browser) | Apache-2.0 Node/Puppeteer browser service, session state, live/replay UI, local Docker. [S10] | Local API/CDP documented unauthenticated; historic self-hosted one-session limitation needs current validation; hosted plan features not necessarily OSS. More supporting infrastructure. | Reference if eventual remote infrastructure needed, not weekend local baseline. |
| [Browserless MCP](https://github.com/browserless/browserless-mcp) | Self-hosted agent endpoint and MCP adaptor. [S11] | Upstream states OSS agent liveURL/cloud options unavailable; hosted capabilities differ. | Not first choice for required takeover. |
| [BrowserOS](https://github.com/browseros-ai/BrowserOS) | Agentic Chromium distribution, CLI/MCP endpoints. [S12] | A Chromium fork, not a small headless control plane; upstream build docs mention private patch store. Check reproducibility and license before considering. | Don't build/fork a browser distribution for this project. |

### Engine candidates (different axis)

| Engine | Capability and evidence | Decision |
|---|---|---|
| Standard Chromium / Chrome headless | Complete mature visual renderer and standard CDP. Current headless creates but does not show platform windows. [S13] | Safe familiar compatibility baseline; no mandatory virtual display. Test sandbox and actual profile/download support. |
| chrome-headless-shell | Separate old-headless binary, potentially lower overhead, same protocol family, feature differences. [S13] | First low-effort engine variant; test equivalent functional workload, especially PDF. |
| [Blood Browser](https://github.com/context-dot-dev/blood-browser) | MIT; ~26.4 MB measured binary; new engine with rendering/JS, CDP accessibility/inputs/downloads and documented screencast module. [S14–S16] | **High-upside experimental graphical candidate**. Worker process is not a security sandbox, unaudited; only disposable isolated test environment with no secrets. No production/authenticated default. Verify attachment/Blob/inline PDF, correct rendering, screencast and reconnect. |
| [Lightpanda](https://github.com/lightpanda-io/browser) | Zig JS/DOM engine; CDP/MCP/semantic extraction; current docs describe text-only PNG/PDF and no graphical rendering. AGPL-3.0 default. [S17–S18] | Optional explicitly nonvisual research session. Not a faithful human takeover engine; never silently upgrade/reload into Chrome. License review before distribution. |
| [WPE WebKit 2.54](https://wpewebkit.org/about/architecture.html) | Mature WebKit port, stable WPEPlatform and headless rendering output; requires custom native platform/input integration, not drop-in CDP. [S19] | Most interesting alternative if mature graphical engine and footprint become bottleneck. C sidecar spike later; no benchmark proving advantage. |
| Firefox / standard BiDi | Different mature engine/protocol. Prior PRD researched Go controllers for Firefox-derived browsers. | Compatibility option only after core is proven. Camoufox not required. No optimization around evading access restrictions. |
| Go HTTP client | Lowest overhead for explicitly static files/APIs, independent sessions/cookies. | Optional nonvisual API workload; not a browser or replacement for same-page state. |

Blood author benchmark v0.1.1 (25 Dec, offline, headless shell comparator): 933-page sequential crawl 3.77s / 27.9 MiB PSS vs 14.49s / 964 MiB; small-page startup to screenshot 20 vs 144ms. In a separate replay of 240 real pages, eight at once, HTML mode 8.6 vs 4.67 pages/s and 2.1 vs 2.7 GB peak memory. Those recordings aren't public, and some lab pages were excluded on visual grounds. Thus the savings depend heavily on workload and are not measurements of persistent sessions, interactive streaming, or security-equivalent engines. Lightpanda's author benchmark reports 123 MB versus 2 GB on a 100-page workload; nonvisual comparison is not equivalent to full FOX. [S15, S17]

## Source ledger — December 26

Accessed 2026-12-26; current README/docs may move. Pin actual revisions and license notices before implementation. No independent reproduction or installation was performed.

- S1 — [PinchTab repository](https://github.com/pinchtab/pinchtab), [overview](https://pinchtab.com/docs/index): Go runtime and deployment architecture, CLI/HTTP, profiles; MIT; binary size author claim.
- S2 — [PinchTab tabs](https://pinchtab.com/docs/tabs/): human handoff, paused_handoff rejection and optional timeout, tab lock. Direct evidence of semantics and gap, not complete lease audit.
- S3 — [PinchTab dashboard](https://pinchtab.com/docs/dashboard/), [trust](https://github.com/pinchtab/pinchtab/blob/main/skills/pinchtab/TRUST.md): live preview, admin surface, gated downloads/security-sensitive tools.
- S4 — [GSD Browser](https://github.com/open-gsd/gsd-browser), [command docs](https://www.opengsd.net/docs/v5/commands): named sessions, authenticated viewer, control-state, batch/MCP, versioned refs, PDF export. README release status may lag; pin actual release.
- S5 — [agent-browser skill](https://github.com/vercel-labs/agent-browser/blob/main/skill-data/core/SKILL.md): sessions, snapshots, PiP.
- S6 — [agent-browser streaming](https://github.com/vercel-labs/agent-browser/blob/main/docs/content/docs/streaming.mdx): latest frame/pacing and input.
- S7 — [agent-browser commands](https://github.com/vercel-labs/agent-browser/blob/main/skill-data/core/references/commands.md): dashboard origin controls and PiP takeover behavior.
- S8 — [browser-harness](https://github.com/browser-use/browser-harness), [Browser Use](https://github.com/browser-use/browser-use): existing browser/REPL agent paradigm.
- S9 — [BeatBrowser](https://github.com/BeatAPI/BeatBrowser): background task workflow and extension bridge.
- S10 — [Steel Browser](https://github.com/steel-dev/steel-browser), [historical embed issue #72](https://github.com/steel-dev/steel-browser/issues/72): self-hosted server/auth caveat; old single-session discussion not proof of current constraint.
- S11 — [Browserless MCP](https://github.com/browserless/browserless-mcp): explicit OSS/hosted capability differences.
- S12 — [BrowserOS build](https://github.com/browseros-ai/BrowserOS/blob/main/tools/build/README.md): Chromium fork and build prerequisites; verify current license.
- S13 — [Chrome Headless](https://developer.chrome.com/docs/automation-and-testing/headless), [headless shell](https://developer.chrome.com/docs/automation-and-testing/headless-chrome-shell): headless mode and distinct shell.
- S14 — [Blood](https://github.com/context-dot-dev/blood-browser), [CDP](https://github.com/context-dot-dev/blood-browser/blob/main/docs/CDP.md): protocol support, input/AX/download/screencast code mapping, not parity.
- S15 — [Blood benchmarks](https://github.com/context-dot-dev/blood-browser/blob/main/docs/BENCHMARKS.md): author measurements, methodology and caveats.
- S16 — [Blood security](https://github.com/context-dot-dev/blood-browser/blob/main/SECURITY.md): no audit, worker not security sandbox, trusted ports.
- S17 — [Lightpanda README](https://github.com/lightpanda-io/browser), [official site](https://lightpanda.io/): JS/DOM, text-only rendering and author comparison.
- S18 — [Lightpanda licensing](https://github.com/lightpanda-io/browser/blob/main/LICENSING.md): AGPL-3.0-only default; obtain license review for proposed distribution.
- S19 — [WPE architecture](https://wpewebkit.org/about/architecture.html), [2.54 release](https://wpewebkit.org/blog/2026-09-16-wpewebkit-2.54.html), [headless hardware note](https://wpewebkit.org/about/supported-hardware.html): platform integration, compositor, headless.
- S20 — [Rod](https://github.com/go-rod/rod), [chromedp](https://github.com/chromedp/chromedp), [CDP protocol](https://chromedevtools.github.io/devtools-protocol/): Go driver options and protocol reference.
- Internal — existing FOX_PSMT_PRD.md; project weekend-product-research and psmt_planning SKILL.md. User need vs proposed design explicitly separated.

## Prior evidence ledger (December 25; retained references)

| ID | Source (accessed Dec 25 2026 unless noted) | Evidence type / supports | Caveat or next action |
|---|---|---|---|
| E01 | [agent-browser README](https://github.com/vercel-labs/agent-browser/blob/main/README.md) | upstream; native Rust CLI, session daemon, snapshots, files, MCP, dashboard; Apache-2.0 in README | test exact installed release; not proof of FOX differentiation |
| E02 | [Sessions](https://agent-browser.dev/sessions) | upstream; named isolated browser instances and selection | compare profile/task state and tab mapping |
| E03 | [Streaming](https://agent-browser.dev/streaming), [Dashboard](https://agent-browser.dev/dashboard) | upstream; live frames + remote input, embedded dashboard | does not establish exclusive lease or share isolation for FOX; test F00, not public deployment |
| E04 | [Chrome Headless](https://developer.chrome.com/docs/automation-and-testing/headless), [headless shell](https://developer.chrome.com/docs/automation-and-testing/headless-chrome-shell) | official; unified headless and standalone old headless shell | shell parity and installed version not tested |
| E05 | [Rod](https://github.com/go-rod/rod), [custom launch](https://github.com/go-rod/go-rod.github.io/blob/main/custom-launch.md) | upstream; Go CDP driver, MIT, explicit launch config | inspect defaults and retain sandbox; pin actual Go version/library |
| E06 | [CDP Accessibility](https://chromedevtools.github.io/devtools-protocol/tot/Accessibility/), [CDP DOM](https://chromedevtools.github.io/devtools-protocol/tot/DOM/) | primary protocol; semantic trees/backend node IDs | experimental and incomplete nodes possible; test stale ref semantics |
| E07 | [CDP Browser](https://chromedevtools.github.io/devtools-protocol/tot/Browser/) | primary; download events/progress/GUID; file path not guaranteed | verify actual staged file, original PDF body, no false-complete |
| E08 | [CDP Page](https://chromedevtools.github.io/devtools-protocol/tot/Page/) | primary; screenshot, print and screencast/ack | exact installed method support unknown; bounded polling only if needed |
| E09 | [WPE architecture](https://wpewebkit.org/about/architecture.html), [FAQ](https://wpewebkit.org/about/faq.html) | upstream; stable WPEPlatform integration since 2.54, headless output; Cog legacy | future spike, not proven lower x86 memory |
| E10 | [Lightpanda README](https://github.com/lightpanda-io/browser), [maintainer issue on graphical rendering](https://github.com/lightpanda-io/browser/issues/2019) | maker benchmark: 123 MB versus 2 GB peak on a 100-page workload; AGPL-3.0 repository; no full rendering according to maintainer | not same feature set/workload as FOX, not per-session idle memory; verify license and functionality |
| E11 | [go-camoufox](https://github.com/brainplusplus/go-camoufox), [gomoufox](https://github.com/ehmo/gomoufox), [camofox-browser release](https://github.com/jo-inc/camofox-browser/blob/master/changelog/1.4.0.md) | upstream; Go BiDi/alternate controller and session/download references | not tested in chosen build; not production dependencies |
| E12 | [MCP Go SDK design](https://github.com/modelcontextprotocol/go-sdk/blob/main/design/design.md) | upstream; stdio transport concepts | pin and verify SDK client/server API with A20 |
| E13 | [Linux cgroup v2](https://docs.kernel.org/admin-guide/cgroup-v2.html), [proc filesystem](https://docs.kernel.org/filesystems/proc.html) | primary; memory.current subtree accounting and per-process smaps_rollup | cgroup and PSS different metrics; include actual workload, permissions |
| E14 | [Donella Meadows, Leverage Points](https://donellameadows.org/archives/leverage-points-places-to-intervene-in-a-system/) | primary essay on systems interventions | conceptual rationale, not FOX benchmark |
| E15 | [Van Clief and McDermott, arXiv:2603.16021v2](https://arxiv.org/abs/2603.16021), [ICM architect repository](https://github.com/RinDig/icm-architect) | preprint and project; folder routing, human-reviewable stages | preprint proposes method; do not infer productivity or token savings |
| E16 | [Go vulnerability management](https://go.dev/doc/security/vuln/) | official; govulncheck | pin tool and run; offline failure is not pass |
| U01 | Conversation + previous FOX PRD (revision 0) | user request and previous proposed specification | historical scope status; v2 defaults in PRD.md |
| U02 | Project files `SKILL.md`, `PRD_TEMPLATE.md`, `research-playbook.md`, `psmt_planning SKILL.md`, `psmt_planning.zip` (including references and scaffold) | supplied planning governance; PSMT inspiration and example checks | external creator claims in package not independently established; no need to re-use screenshots or private paths |
| X01 | Local preflight: `id`, `go version`, `chromium --version`, `command -v agent-browser` | actual environment check: UID 1000; `go version` returned unknown option; chromium launcher reported missing `/usr/lib/chromium/chromium`; no agent-browser path found | no valid compiler/browser run, no browser/benchmark claims. Install real tools in target repo/environment and rerun F00. |
