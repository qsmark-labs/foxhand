# Lifecycle and storage

## 5. Runtime lifecycle and storage

### 5.1 Directories and permissions

Follow XDG conventions, with `FOX_HOME`/`FOX_RUNTIME_DIR` overrides for integration testing and isolated workspaces.

```text
$XDG_RUNTIME_DIR/fox/             # 0700, socket 0600
  daemon.sock
  daemon.lock
$XDG_CONFIG_HOME/fox/config.json  # 0600
$XDG_STATE_HOME/fox/
  daemon.log
  sessions.json                  # versioned metadata
$XDG_DATA_HOME/fox/sessions/<uuid>/
  profile/                       # 0700
  incoming/                      # private staging for browser downloads
  artifacts/                     # finalized files only
  artifacts.json
```

If XDG_RUNTIME_DIR is absent, use a securely created user-owned 0700 runtime directory under the user's state directory; do not use a predictable world-writable socket directory. Reject symlinked/unowned runtime paths. Do not accept path components from user-visible session names. Session name regex: `[A-Za-z0-9][A-Za-z0-9._-]{0,63}`; reject `.` and `..`. Internal IDs are cryptographically random opaque identifiers. Use exclusive lock (`flock` or equivalent) to prevent duplicate daemons. Remove a stale socket only while holding the lock and after confirming it isn't active.

### 5.2 Daemon commands

- `fox daemon start`: start/reuse the daemon, wait for versioned health endpoint readiness, report socket and PID. Idempotent. Explicit start is required in P0; optional lazy start is P1.
- `fox daemon serve`: foreground mode, useful for systemd and tests. Handles SIGINT/SIGTERM. No daemonization when invoked this way.
- `fox daemon status`: report version, uptime, active sessions, UI address if enabled and health.
- `fox daemon stop`: gracefully close browsers, flush metadata, stop accepting requests and remove socket. Bounded timeout; terminate only verified owned child process groups if necessary.
- `fox doctor`: check OS, runtime perms, executable, version, library dependencies, ability to launch headless with sandbox intact, protocol and relevant capabilities. Diagnostics must not reveal credentials or tokens.

Start uses the same binary as a detached child with stdio redirected, no shell. Prefer a foreground systemd user unit for long-running use. Browser launch must use non-root by default and retain the engine's sandbox and certificate verification. Never add `--no-sandbox`, `--ignore-certificate-errors` or `--disable-web-security` as a workaround; check Rod launcher defaults and explicitly remove insecure defaults if present. Refuse unsafe launch environments with an actionable diagnostic.

### 5.3 Session lifecycle

States: `starting → ready → closing → closed`; any running state can enter `failed`; failed/closed session can be reopened explicitly. Use typed state transitions, not arbitrary status assignments across packages.

- `session new` reserves name atomically, creates profile and artifact dirs, launches engine, connects, subscribes to target events, creates/selects initial blank tab, then reports ready. Roll back partial launch and temp state on failure.
- `session close` terminates all owned browser children, ends viewers/downloads appropriately, retains profile/artifacts unless the user explicitly deletes them.
- `session reopen` uses the retained profile but starts a fresh browser; may restore recorded URLs only if explicitly requested (P1). Never claim to recover unsaved form data.
- `session delete` only on closed/failed session, explicit `--yes`, remove only that session's owned files; never follow symlinks. No implicit deletion on close.
- Browser crash updates state to failed, invalidates refs, terminates streams, marks pending downloads failed and publishes an event. No automatic replay or restart of mutating actions.
- On daemon restart, mark previously live sessions as interrupted/failed and require explicit reopen. Clean up verified owned orphan processes safely using stored identity plus process start time/ownership or cgroup; never kill based on stale PID alone. Document any residual crash cleanup limitation.
- Persistent means across CLI/MCP invocations while daemon is running. Profile persistence is separately tested across clean close/reopen using non-expired persistent cookies. Session cookies and in-memory state may not survive process termination.

### 5.4 Tab model

Public opaque tab IDs map to engine targets for the lifetime of a session. Maintain tab URL/title and active tab selection. Observe popup creation and closure; do not treat extension/service worker targets as user tabs. New tabs select by default; `--background` optional. Closing active tab selects the oldest remaining tab; closing last tab creates a new blank tab or returns `NO_TABS` with consistent documented behavior (choose new blank tab for P0). Never accidentally route a command to another tab after it has resolved its target. Explicit tab ID overrides active selection.
