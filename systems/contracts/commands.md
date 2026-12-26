# Commands, transport and dispatcher

## 6. Public command contract

### 6.1 CLI conventions

```text
fox [--json] [-s SESSION] [-t TAB] [--timeout DURATION] COMMAND ...
```

Session resolution: explicit `-s/--session`, then `FOX_SESSION`, otherwise error `SESSION_REQUIRED` for session operations. No global mutable default session; no implicit launch. Tab resolution: explicit flag, then `FOX_TAB`, then session's current tab. In parallel automation, clients should always pass explicit tab IDs. Default operation deadline 30s; startup 45s; download wait 120s; max configurable. `--json` emits exactly one response JSON object to stdout; human output is concise and logs go to stderr. Commands never print secrets or raw debug endpoints. Use stdin for sensitive text input instead of argv when desired (`fill --stdin`).

### 6.2 Command surface (P0)

| Area | Commands and arguments |
|---|---|
| Lifecycle | `daemon start\|serve\|status\|stop`, `doctor`, `version` |
| Sessions | `session new NAME [--engine chrome]`, `session list`, `session info NAME`, `session close NAME`, `session reopen NAME`, `session delete NAME --yes` |
| Tabs | `tab new [URL] [--background]`, `tab list`, `tab select ID`, `tab close ID` |
| Navigate | `open URL`, `back`, `forward`, `reload`, `url`, `title` |
| Observe | `snapshot [--interactive] [--selector CSS] [--limit N]`, `text [LOCATOR]`, `html [LOCATOR]`, `get LOCATOR --attribute NAME`, `screenshot` |
| Interact | `click LOCATOR`, `fill LOCATOR VALUE` / `--stdin`, `type LOCATOR VALUE`, `press KEY`, `scroll --dx N --dy N`, `hover LOCATOR`, `select LOCATOR --value VALUE`, `check LOCATOR`, `uncheck LOCATOR` |
| Wait | `wait --selector CSS [--state visible\|hidden\|attached]`, `wait --url URL`, `wait --load domcontentloaded\|load` |
| Low-level input | `mouse move X Y`, `mouse down [left\|middle\|right]`, `mouse up [left\|middle\|right]`, `mouse wheel DX DY` |
| Dialogs | `dialog status`, `dialog accept [--text VALUE]`, `dialog dismiss` |
| Files | `download LOCATOR [--wait]`, `download --url URL [--wait]`, `downloads list`, `downloads wait ID`, `downloads cancel ID`, `downloads info ID`, `print pdf` |
| Human | `view`, `share --mode view\|control [--ttl DURATION]`, `share revoke ID`, `handoff --reason TEXT [--wait]`, `lease status`, `resume --force` (local operator only) |
| Workflow | `run FILE`, `repl`, `mcp serve`, `events [--follow]` |

Implement consistent `--help` and examples for each command. `events --follow` is streaming NDJSON under `--json`, the documented exception to single-response output. `view` returns a URL without opening a local browser automatically; the user may open it explicitly. `resume --force` is a trusted local operator override; ordinary agent clients must not silently reclaim human control. For P0, CLI and MCP agent roles use the same dispatcher; the override requires explicit local operator mode (see [ownership, section 11](ownership.md)). Do not expose it through MCP or share UI to view-only users.

Optional P1: page-context `eval` with explicit unsafe/debug opt-in and separate authorization; file upload from approved paths; keyboard shortcuts beyond documented subset; richer selector syntax; network inspection. No arbitrary JavaScript execution endpoint in the shared web UI.

### 6.3 Locator grammar

Support CSS via positional selectors or `--selector`, snapshot refs `@eN`, and accessible role/name via `--role ROLE --name NAME [--exact]` (no positional selector in that form). Exactly one locator form. Default name match case-insensitive substring; `--exact` exact case-sensitive match. Do not silently select the first of multiple matches. CSS must be parsed/handled by the browser engine, not interpolated into executable JavaScript. For iframes, refs carry frame identity; CSS locators target top-level document by default, explicit frame selection is P1. P0 supports main-frame and same-origin iframe refs; cross-origin frames and closed shadow roots may return a clear unsupported diagnostic if not implemented, never an incorrect match. Document scope.

### 6.4 JSON envelope

```json
{
  "api_version": 1,
  "request_id": "opaque-request-id",
  "ok": true,
  "session_id": "s_...",
  "tab_id": "t_...",
  "result": {"url": "https://example.org", "title": "Example Domain"},
  "duration_ms": 42
}
```

```json
{
  "api_version": 1,
  "request_id": "opaque-request-id",
  "ok": false,
  "error": {
    "code": "STALE_REF",
    "message": "Snapshot reference is no longer valid. Take a new snapshot.",
    "retryable": false,
    "details": {"next_action": "snapshot"}
  },
  "duration_ms": 3
}
```

Errors: `INVALID_ARGUMENT`, `VERSION_MISMATCH`, `DAEMON_UNAVAILABLE`, `SESSION_REQUIRED`, `SESSION_NOT_FOUND`, `SESSION_EXISTS`, `SESSION_NOT_READY`, `TAB_NOT_FOUND`, `STALE_REF`, `NO_MATCH`, `AMBIGUOUS_MATCH`, `NOT_ACTIONABLE`, `TIMEOUT`, `CANCELLED`, `BUSY`, `HUMAN_CONTROL`, `HANDOFF_PENDING`, `FORBIDDEN`, `UNSUPPORTED_CAPABILITY`, `ENGINE_UNAVAILABLE`, `ENGINE_FAILED`, `DIALOG_OPEN`, `ACCESS_RESTRICTED`, `RATE_LIMITED`, `DOWNLOAD_FAILED`, `LIMIT_EXCEEDED`, `INTERNAL`. Retryable means safe to repeat that specific operation; never mark an ambiguous side-effectful action automatically retryable. If a command timed out after dispatch, return `details.outcome_unknown=true`. Exit codes: 0 success, 2 invalid args, 3 daemon/engine unavailable, 4 application command failure, 5 timeout/cancel, 6 authorization/lease failure. Keep error codes stable within API v1.

## 7. Internal transport and dispatcher

Use JSON HTTP requests over Unix socket for local control. Version all routes.

```text
GET  /v1/health
POST /v1/commands
GET  /v1/events?session_id=...       # NDJSON stream
```

Request includes `api_version`, `request_id`, `command`, `session` (ID or name), optional `tab_id`, typed `args`, optional `timeout_ms`. Derive caller principal from trusted transport, never from a caller-supplied role string. Allow only known commands; reject unknown JSON fields and oversized request bodies (default 1 MiB). Validate limits and IDs centrally. Treat JSON command names as stable e.g. `session.new`, `tab.list`, `page.open`, `page.snapshot`, `input.click`, `artifact.download`, `lease.handoff`.

Each command is registered with a typed decoder, required capabilities, mutation classification, allowed principals and handler. Default unknown classification is forbidden. `page.open`, input, dialog actions, tab operations, download/print, script actions and other state-changing operations require a mutation lease; observations must not change DOM/page focus. Explicit human override and management actions have separate authorization. Batch commands must not bypass checks of their constituent steps. All browser mutations are checked **inside** the actor immediately before dispatch, not only in HTTP middleware.

Use bounded per-session queues (default 64), bounded global command concurrency, context deadlines and cancellation. Avoid holding registry locks during browser I/O or network writes. Serialize session mutations; observations may also be serialized in P0 for consistency, but an indefinite wait/download/event stream must not block takeover. Long waits run cancellable operations outside the mutation critical section and revalidate context/lease on continuation. Different sessions must not block each other.

The daemon returns actual outcomes, not optimistic acknowledgments of success. Keep a small bounded request/event history without sensitive values. No automatic retry of clicks, submits or file-generating actions.
