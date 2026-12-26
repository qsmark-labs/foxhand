# Engine and observation

## 8. Engine adapter contract

Use a small interface partitioned by capability. Example design (adapt types to real implementation):

```go
type Engine interface {
    Info() EngineInfo
    Start(ctx context.Context, cfg LaunchConfig) (Browser, error)
}
type Browser interface {
    Capabilities() Capabilities
    Tabs(ctx context.Context) ([]TabInfo, error)
    NewTab(ctx context.Context, url string) (Tab, error)
    Close(ctx context.Context) error
    Events() <-chan BrowserEvent
}
type Tab interface {
    ID() TabID
    Navigate(ctx context.Context, nav Navigation) (NavigationResult, error)
    Observe(ctx context.Context, query Observation) (ObservationResult, error)
    Execute(ctx context.Context, action Action) (ActionResult, error)
    Close(ctx context.Context) error
}
type VisualTab interface {
    Screenshot(ctx context.Context, opts ScreenshotOptions) (Image, error)
    StartStream(ctx context.Context, opts StreamOptions) (FrameSource, error)
}
```

Use separate typed optional interfaces for download tracking and print/export if it keeps the contract smaller. Capabilities are runtime-negotiated and tested, e.g. `semantic_snapshot`, `locator_input`, `visual_view`, `remote_input`, `native_download`, `inline_pdf_save`, `print_pdf`, `dialog`, `persistent_profile`. No generic `SendProtocol(method,args)` exposed to clients. A capability flag must be false if the backend cannot satisfy the user-visible contract. Avoid adding unimplemented alternative engines as advertised choices.

### 8.1 Chromium mapping

For native-Go fallback use Rod for launch/connection or attach to a daemon-supervised explicit executable, and typed CDP operations for uncovered primitives. For PinchTab reuse, use its existing Go controller and equivalent typed operations; do not introduce a second driver competing for ownership. Confirm exact method signatures against the pinned version and running browser. Key domains: Target (tab lifecycle), Page (navigation, dialogs, screenshots, print, screencast), Accessibility/DOM (snapshots and refs), Input (mouse/key/wheel), Browser (download events/behavior), Network/Fetch (bounded resource observation where needed), IO (streamed bytes). Avoid library panic helpers (`Must*`) in daemon request paths. Subscribe before initiating actions that can emit events. Do not block CDP event callbacks while waiting on another CDP response.

Headless launch does not need a display server. Use a fixed initial viewport 1280×720 CSS px, device scale factor 1 where supported and appropriate for predictable rendering. Do not spoof platform or identity. Keep browser-native site isolation and rendering features enabled. Explicitly document any launch flags and why they are necessary. Never use single-process mode as a memory optimization.

## 9. Semantic snapshots and actionability

### 9.1 Snapshot output

Use accessibility tree plus DOM backend node identifiers, with a bounded fallback DOM representation where needed. Output concise semantic text and a typed JSON equivalent. Include URL, title, tab ID, document generation, snapshot ID, truncation status and references for actionable elements. Do not read password field values or hidden credential inputs. Preserve meaningful headings, labels, links, text and actionable controls in DOM/semantic order. Do not dump raw HTML by default.

```text
Session: research | Tab: t_1 | Snapshot: snap_42
URL: https://example.org/invoices
heading "Invoices"
textbox "Search" [ref=@e1]
button "Search" [ref=@e2]
link "Invoice 1824" [ref=@e3]
button "Download PDF" [ref=@e4]
```

Default maximum 300 nodes and 32 KiB of rendered snapshot output; configurable up to bounded maximum. Mark truncation explicitly and support scoped snapshots (`--selector`, `--interactive`) to drill down. Text/HTML output default 64 KiB with `truncated` metadata; do not silently omit. A snapshot ref is never a selector guessed from element text. Bind refs to session, tab, frame, document identity and snapshot generation; allocate a monotonic counter per tab that is never reused within its lifetime (e.g. old `@e1` cannot resolve to a new element). Keep only the latest valid snapshot ref set per tab. Expire refs on new snapshot, document navigation/replacement, target closure and lease changes. On DOM mutation, invalidate affected refs or conservatively invalidate the generation; also revalidate backend node attachment and identity at action time. Avoid global invalidation on irrelevant noisy updates where feasible. Return `STALE_REF` rather than guessing a new element.

### 9.2 Input behavior

For high-level click/hover/fill/type/select/check, locate uniquely, validate current document, wait for appropriate actionability within deadline, scroll into view if required, verify enabled/visible and hit target for pointer actions, then issue normal engine input events. Re-resolve stable selectors during bounded pre-dispatch waits; never retry a dispatched click blindly. Use native input semantics for focus, typing and key events; distinguish `fill` (replace value) from `type` (append through keyboard interaction). Support documented key names/modifiers (Enter, Tab, Escape, Backspace, arrows, Ctrl+A, Ctrl+L only if supported at page level; browser chrome shortcuts unsupported). Ensure Unicode text entry works via supported APIs. Track held keys/buttons and release on cancellation, handoff and disconnect. Include test fixture assertions for focus, event order, disabled/covered elements, checkbox/select behavior and no double-submit.

For user-visible movement, display actual pointer position in the viewer or a viewer-side cursor indicator clearly labeled; raw mouse, wheel and keyboard commands are standard deterministic browser interactions. No custom human-behavior imitation or timing designed to evade detection. Prioritize speed and correctness; optionally expose deliberate pacing for authorized UI demonstration/testing as P1, not a release dependency.

### 9.3 Navigation and restrictions

`open` accepts HTTP/HTTPS and internal `about:blank` only; no `file:`, `javascript:`, privileged browser schemes or arbitrary command URLs. Wait for requested load milestone, default DOMContentLoaded; report final URL/status if available. SPA routes, redirects and history should update metadata and document/ref validity appropriately. Avoid unconditional fixed sleeps and network-idle assumptions on pages with persistent connections.

Expose HTTP 401/403/429 and explicit blocked navigation results without attempting workarounds. 429 includes Retry-After when available; do not automatically retry access-restricted pages. Browser may display HTML challenges with HTTP 200; no reliable generic detection guarantee. Provide a structured manual handoff reason or explicit `ACCESS_RESTRICTED` only when there is evidence; do not classify normal pages based on speculative heuristics. Never automatically switch engines or credentials after a denial.
