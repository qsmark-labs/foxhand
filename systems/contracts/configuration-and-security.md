# Configuration and security

## 15. Configuration and diagnostics

Versioned JSON config, explicit precedence: CLI flags > environment > config > defaults. All unknown keys rejected unless intentionally versioned. Resolve executable path once per daemon configuration; never execute arbitrary paths received from a web client. Example:

```json
{
  "version": 1,
  "browser": {"executable": "/usr/bin/chromium", "startup_timeout_ms": 45000},
  "limits": {
    "max_sessions": 10,
    "max_tabs_per_session": 10,
    "command_timeout_ms": 30000,
    "queue_per_session": 64,
    "max_artifact_bytes": 104857600,
    "max_session_artifact_bytes": 1073741824
  },
  "viewport": {"width": 1280, "height": 720},
  "stream": {"fps_cap": 10, "jpeg_quality": 65, "max_viewers_per_tab": 4},
  "web": {"listen": "127.0.0.1:0", "share_ttl_seconds": 900},
  "session": {"idle_timeout_seconds": 0}
}
```

Idle timeout disabled by default to preserve agent workflows. Configured idle cleanup must skip human-controlled/paused sessions, active downloads, pending commands and viewers, emit warning/event and close gracefully. Do not discard profiles/artifacts. Browser discovery: explicit configured path, otherwise documented system PATH candidates `chromium`, `chromium-browser`, `google-chrome-stable`, `google-chrome`; validate executable and version. If unavailable, return install guidance; no silent download. `chrome-headless-shell` is explicitly selected/configured rather than silently preferred. Arch Linux instructions should include system package installation; Debian/Ubuntu and CI should have reproducible equivalent instructions without forcing a particular distribution package name when unavailable.

`doctor --json` reports supported capability flags, binary version, sandbox launch probe, socket permissions, architecture, stream/print/download probes where cheap, and optional cgroup accounting availability. Real integration tests remain the final evidence, not doctor alone.

## 16. Security, privacy and operational safeguards

Threat model: untrusted web content, accidental command cross-talk, malicious filenames, remote unauthenticated viewer, revoked token reuse, slow/misbehaving clients, resource exhaustion. Same-UID hostile code and mutually hostile tenants are not isolated by P0. If later hosted for multiple users, separate OS users/container/network isolation and an independent auth layer become mandatory.

- Browser sandbox and TLS certificate checks remain enabled. Do not reuse the user's normal browser profile, system session cookies or host credentials by default.
- Local/internal URLs may be required for legitimate development workflows; explicitly document that local agents can access host-reachable networks. Deny `file:` and privileged schemes. Remote control shares must be created only for trusted users; P0 is not a hardened public browsing service. Optional operator domain allowlist is P1; do not advertise SSRF protection without enforcing it across browser subresources, redirects and DNS. For any daemon HTTP retrieval, validate schemes/redirects and credentials and restrict to configured authorized scope.
- Store secrets only in browser-managed profiles or operator configuration with restrictive permissions. No password input values, cookies, authorization headers, share tokens, form text, screenshot bytes or response bodies in logs. CLI args may be visible to local OS processes; document `--stdin` for sensitive input. Do not retain raw command arguments in event history.
- Do not automatically fill credentials, approve purchases, consent, or irreversible actions on behalf of humans. FOX is an execution tool, not an authorization oracle; agents are responsible for user approval where appropriate. Human takeover is explicit.
- Record sanitized command metadata (ID, session/tab, command name, result code, duration) and lease transitions; cap log size/retention. Expose a bounded per-session event history (e.g. 256 events) and monotonic sequence. On reconnect with missed events, signal resync; never claim lossless event replay.
- No unbounded maps of refs, browser requests, downloaded resources, WS clients or goroutines. Enforce max sessions, tabs, queue depth, response bytes, stream sizes, deadlines and limits. Resource rejection must be explicit, not silent.
- Verify upstream licenses for pinned Go packages and browser distribution. Generate third-party notices for bundled dependencies. If distributing a browser binary, check its license and redistribution terms; initial release expects system installation. Lightpanda is optional and its AGPL/commercial licensing requires separate review before bundling or integrating.
