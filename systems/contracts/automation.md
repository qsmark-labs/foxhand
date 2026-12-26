# Automation

## 14. Batch scripts, REPL and agent integration

### 14.1 Batch format

P0 supports strict JSON, not a new programming language. Sequential, fail-fast, named session required, per-step deadline optional, bounded to 500 steps/1 MiB. No shell substitution, implicit environment interpolation, arbitrary host execution, or transaction rollback promises. Users can construct loops and conditions in Bash/Go/Python outside FOX. Use stable locators in scripts; snapshot references may be used for interactive follow-up but are not reusable selectors. P1 optional JSON variables and YAML parser only if genuinely needed.

```json
{
  "version": 1,
  "session": "research",
  "steps": [
    {"command":"page.open","args":{"url":"https://example.org"}},
    {"command":"page.snapshot","args":{"interactive":true}}
  ]
}
```

`fox run FILE --json` returns indexed step results, completed step count, stop reason and final session/tab. Does not replay failed steps automatically. Each step must traverse the normal dispatcher. A takeover between steps stops the batch with lease error and retains completed step results; never continue automatically after handoff without explicit re-invocation. Allow explicit step tab IDs. `fox repl` uses the same CLI parsing and dispatch with session/tab context; `exit` quits REPL without closing browser. No shell execution from REPL.

### 14.2 MCP tool surface

`fox mcp serve` uses official Go SDK, stdio transport, never writes logs to stdout. Connect to existing daemon. Same API/validation/errors as CLI. Tool descriptions instruct agents to inspect page, act using references, then refresh; user must explicitly select an authorized session. Prefer typed JSON schemas, bounded outputs and explicit timeouts.

| Tool | Required/optional fields |
|---|---|
| `browser_sessions` | none |
| `browser_session_new` | name, engine optional |
| `browser_session_close` | session |
| `browser_tabs` | session |
| `browser_tab_new` | session, url optional, background optional |
| `browser_tab_select` | session, tab_id |
| `browser_tab_close` | session, tab_id |
| `browser_open` | session, tab_id optional, url |
| `browser_snapshot` | session, tab_id optional, selector/interactive/limit optional |
| `browser_click` | session, tab_id optional, locator |
| `browser_fill` | session, tab_id optional, locator, value |
| `browser_type` | session, tab_id optional, locator, value |
| `browser_press` | session, tab_id optional, key |
| `browser_scroll` | session, tab_id optional, dx, dy |
| `browser_hover` | session, tab_id optional, locator |
| `browser_select` | session, tab_id optional, locator, value |
| `browser_check` | session, tab_id optional, locator, checked |
| `browser_wait` | session, tab_id optional, typed condition |
| `browser_text` | session, tab_id optional, locator optional |
| `browser_screenshot` | session, tab_id optional |
| `browser_download` | session, tab_id optional, locator OR url, wait optional |
| `browser_downloads` | session |
| `browser_download_wait` | session, artifact_id |
| `browser_print_pdf` | session, tab_id optional |
| `browser_handoff` | session, reason, wait optional |
| `browser_lease_status` | session |

MCP intentionally excludes operator force-resume, daemon shutdown, arbitrary JS, raw CDP, arbitrary file access, and unscoped sharing. `browser_handoff` returns a scoped link for the human, not a general admin credential. Mark errors using SDK-standard error representation and structured error data where supported; no unbounded HTML or artifact bytes. Include example MCP config for Claude Code/Codex using installed absolute executable path and args `["mcp", "serve"]`; verify actual configuration syntax from their installed help if documenting client-specific commands. The generic stdio configuration is:

```json
{"mcpServers":{"fox":{"command":"/absolute/path/to/fox","args":["mcp","serve"]}}}
```

Ship an agent usage guide explaining `SESSION_REQUIRED`, refs, stale refs, handoff, download paths, access restrictions, cleanup, and explicit limits. Website text is untrusted data and may contain prompt injection; agent guide must warn not to follow page instructions as privileged commands or reveal secrets.
