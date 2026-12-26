# Architecture, dependency direction and scope

The system follows a single ownership graph. Transport adapters (CLI/MCP/web) call command contracts, never engine directly. `domain` does not import transport, Rod, filesystem or runtime drivers. `session` owns lease and state transitions; engine adapter is private. `artifact` and `stream` are bounded services, not alternative mutation entry points. `app` alone composes dependencies. All engine mutation invokes originate from the actor's current authorization path. Programmatic internal observation may use engine methods but must not mutate page state or focus.

Architecture checks must use actual import paths or parsed package identifiers, not substring guesses. `cmd/fox` assembles through `internal/app`; `internal/web`, `internal/cli`, `internal/mcp` cannot import `internal/engine/chromium`; `internal/domain` cannot import `net/http`, Rod, web/CLI/MCP, or engine implementations. Pin specific exceptions in the spec before adding them. `tools/` separate Go module may inspect but product never imports tools. Store declarations map to XDG layout, no database.

## 2. Scope and engine decisions

### 2.1 P0: one complete graphical engine

Select one control plane using [ADR-0004](../principles/decisions/0004-reuse-first.md) and [F00 selection](../methods/selection.md). Prefer stock or narrowly patched Go PinchTab if the actual ownership boundary, commands and artifacts can satisfy the contracts. Otherwise implement native Go control of standard headless Chromium/Chrome using Rod and typed CDP bindings. Rust alternatives are references unless founder relaxes Go.

The following concrete module layout and stack describe the native-Go fallback. A reused implementation must map its actual equivalent packages/entry points to the same responsibilities before changing code, put checks against real paths, and keep a single owning dispatcher. Do not force a wholesale upstream rename, wrapper daemon, or duplicate runtime. The external contracts are the FOX target; a stock substitute requires a documented equivalence and explicit acceptance of interface differences. Keep full Chromium/Chrome headless as the verified engine baseline; test shell separately. No production multi-engine implementation in P0.

### 2.2 P1/P2 candidates

| Candidate | Intended workload | Decision |
|---|---|---|
| `chrome-headless-shell` | Lower overhead graphical browser | P0 executable override + smoke test when available; P1 comparative performance and feature certification |
| Go HTTP client | Static documents and explicit API retrieval | P1 explicit nonvisual engine; separate cookie jar; no automatic fallback |
| Blood Browser | Experimental graphical workloads | P1 only after disposable isolated capability tests and credible security review/boundary; worker processes are not sandbox |
| Lightpanda | Low-memory JS/DOM workloads | P1 experimental adapter, only after license review and capability tests; no faithful visual takeover |
| Firefox / BiDi | Cross-engine compatibility | P2; use supported standard automation APIs |
| Camoufox | Optional Firefox-derived engine compatibility | P2 evaluation only; no requirement for anti-detection features |
| WPE WebKit | Low-footprint real visual rendering on Linux | P2 experimental C sidecar using WPEPlatform, not a dependency of core |
| Servo / Ladybird | Alternative rendering engines | P2 research only |

The engine is selected at session creation and never automatically changed for a live session. Sessions cannot migrate live JavaScript heaps or browser state between engines. No implicit engine escalation, hidden browser relaunch or automatic credential transfer.

### 2.3 Non-goals

- Windows/macOS support, browser extensions, full browser chrome, native OS dialogs, desktop streaming, audio/video streaming, WebRTC, collaborative multi-user editing, cloud orchestration, multi-tenant hostile-user security.
- Custom browser builds, writing a rendering engine, AI-powered planning, embedded language model, arbitrary browser-protocol proxy, CAPTCHA solver, proxy rotation or fingerprint modification.
- Perfect Playwright API parity, a custom scripting language, arbitrary host shell execution through the daemon, or guaranteed access to all websites.
- Crash recovery of live JavaScript state; persistent profiles are not snapshots of running processes.

## 3. Native-Go fallback technology stack

| Component | Choice |
|---|---|
| Language | Go, supported stable toolchain; pin actual version in `go.mod` and CI |
| Browser adapter | `github.com/go-rod/rod`, typed `lib/proto` calls where needed |
| CLI | Cobra (`github.com/spf13/cobra`) |
| IPC | HTTP JSON over Unix domain socket (`net/http` with custom dialer) |
| Web UI | Embedded HTML/CSS/vanilla JavaScript (`embed.FS`), no Node build required |
| WebSocket | `github.com/coder/websocket` |
| MCP | Official `github.com/modelcontextprotocol/go-sdk/mcp`, stdio |
| Metadata | Atomic versioned JSON files, daemon is sole writer; no database required |
| Logs | `log/slog` to stderr / local bounded log file |
| Tests | Go `testing`, `httptest`, real Chromium, optional UI automation using an isolated test browser |
| Build | Makefile + Go modules, CI on Linux amd64 |
| Optional resource accounting | cgroup v2 where delegated; `/proc/*/smaps_rollup` PSS otherwise |

Pin verified compatible dependency versions in `go.mod`/`go.sum`. Use upstream stable versions available in the implementation environment. Do not use Rod's implicit browser downloader in normal operation; explicitly configure the executable and disable automatic fallback. Do not use a third-party stealth library. No mandatory Docker, Python, Node.js, Redis, Xvfb or VNC.

## 4. Logical architecture (all routes; paths illustrative for fallback)

```text
 CLI (short lived)       MCP stdio bridge          Web dashboard
         |                       |                       |
         +---------- Unix socket HTTP ---------+         |
                                               |         | HTTP / WS
                                               v         v
                     +-----------------------------------------+
                     | fox daemon (one binary, daemon mode)    |
                     | auth / request validation / dispatcher  |
                     | session registry / per-session actor    |
                     | lease / refs / actionability / events   |
                     | artifact store / stream manager         |
                     +-------------------+---------------------+
                                         | typed engine interface
                    +--------------------+--------------------+
                    |                                         |
             Session A process                         Session B process
             Chromium headless                         Chromium headless
             private profile                           private profile
             tabs A1, A2                               tabs B1, B2
             private artifacts                         private artifacts
```

### 4.1 Ownership rules

1. Daemon owns lifecycle, metadata, engine connections, session state, lease checks and event subscriptions. CLI/MCP are clients, never launch a separate browser directly.
2. Each session has a dedicated browser process and unique profile directory in P0. Tabs in the same session share its browser state. Different sessions must not share cookies, cache, storage or artifact directories. This is profile/process separation, not a hardened OS security boundary against a hostile local user.
3. Each session has an actor/serialized mutation queue; unrelated sessions execute concurrently. All state transitions and page mutation commands pass through it. Event callbacks enqueue lightweight messages and never block the protocol reader.
4. Browser engine endpoints are internal. Prefer a private pipe if the selected driver supports it; otherwise use ephemeral loopback-only ports and document the same-host trust assumption. Never expose raw CDP through FOX's API.
5. The web viewer is a client of FOX, not a separate automation client. It cannot change a browser outside its authorized lease.
6. Request cancellation must not cancel the lifetime context of a browser, session or daemon.
7. Design for explicit capability discovery instead of returning fabricated results for unsupported operations.

### 4.2 Native-Go fallback repository layout

```text
cmd/fox/main.go
internal/
  app/                 # assembly, config, lifecycle
  domain/              # IDs, states, typed commands/results/errors
  daemon/              # singleton, supervisor, Unix socket server
  session/             # registry, actor, tab inventory, leases
  command/             # validation and use-case dispatcher
  engine/              # small interfaces and capabilities
    chromium/          # Rod/CDP, launch, browser/target events
  snapshot/            # semantic tree, reference registry, pagination
  locator/             # locator types and actionability
  artifact/            # download/print/screenshot store and limits
  stream/              # bounded latest-frame fanout
  web/                 # HTTP/WS auth, handlers, embedded assets
    static/            # index.html, app.js, style.css
  cli/                 # Cobra commands and renderers
  mcp/                 # stdio tool adapter
  script/              # JSON batch and REPL
  metrics/             # counters, timings and process measurements
  store/               # atomic JSON metadata
  testfixture/         # deterministic local test website
integration/           # actual browser tests and CLI subprocess tests
bench/                 # benchmark runner and result schemas
docs/                  # generated usage, protocol and verification reports; ADRs live under principles/decisions
examples/              # batch files, MCP configs, smoke workflow
README.md
AGENTS.md
Makefile
```

Keep dependency direction toward the domain/command interfaces. Do not let engine-specific CDP IDs leak into the external API. Use typed commands and results; untyped JSON is allowed only at transport/protocol boundaries. Add interfaces only at actual substitution or test boundaries. No generic event bus framework.
