# Ownership, takeover and dashboard

## 10. Human takeover and control ownership

### 10.1 State machine (P0)

```text
AGENT    -> DRAINING   takeover or handoff requested
DRAINING -> HUMAN      drained, and an authorized controller is waiting
DRAINING -> PAUSED     drained, no controller yet (reason=handoff_pending)
DRAINING -> PAUSED     drain not proven (reason=outcome_unknown)
HUMAN    -> AGENT      controller returns control
HUMAN    -> PAUSED     controller disconnected or revoked
PAUSED   -> HUMAN      authorized takeover, after verified quiescence
PAUSED   -> AGENT      explicit local operator resume, after verified quiescence
```

`DRAINING` is transient. `HUMAN` never exists without a connected controller. In `PAUSED` neither the agent nor a human can mutate.

A session-wide mutation lease consists of mode, owner connection/principal, monotonically increasing epoch, acquisition time and optional handoff reason. A viewer with view-only access is never a controller. Multiple agent CLI clients may submit work to the same agent-owned session; actor serialization prevents concurrent mutations but is not a fairness guarantee. Separate agent jobs should use separate sessions.

### 10.2 Handoff protocol

1. Agent issues `handoff --reason ...`; daemon moves to DRAINING, rejects new agent mutations immediately, cancels queued/not-started mutations, waits for or cancels the active atomic action within 5s, and releases held input. Do not interrupt a mouse/key press without issuing matching release where possible.
2. If the engine cannot confirm that the active action drained, mark PAUSED with `outcome_unknown`; never transfer ownership while a mutation is still in flight. Nobody can mutate until quiescence is verified. Reads and status remain available when safe.
3. On proven drain, if an already-authorized controller is waiting, atomically issue a new epoch and HUMAN to that connection. Otherwise move to PAUSED with `handoff_pending`. Emit `lease.handoff_requested` and return an authenticated controller-capable link or local dashboard route. Until a controller takes over, agent mutation calls return `HANDOFF_PENDING`.
4. An authorized human clicks Take control. Only one controller connection can obtain the lease. A user may initiate this without an agent request, following the same drain process.
5. While HUMAN, all agent mutations (including navigation, batch steps, tab creation, download triggers, dialog actions) return `HUMAN_CONTROL`. Observations are allowed except sensitive password values or any operation that mutates page focus/state. Session management close/delete by the agent must also be blocked during human control; explicit local operator shutdown remains possible.
6. Controller input carries session ID, tab ID, lease epoch and relevant frame identity. The target is fixed when the command is enqueued; validate the epoch at dispatch. On Return control, drain/release held input, invalidate snapshot refs, increment epoch, switch to AGENT and emit `lease.resumed`.
7. On disconnect or revocation, increment the epoch, release held input and move to PAUSED. No automatic transfer back to agent. A valid human can explicitly reacquire, or an operator explicitly resumes after inspecting current state.

`handoff --wait` subscribes to lease events and waits outside the actor, returning after explicit resume, session failure or timeout; timeout never silently restores agent control. On client cancellation, handoff remains in effect. `resume --force` requires verified quiescence, a separate local operator credential and explicit acknowledgement. A stale input event from a previous controller must be rejected even if the session returns to HUMAN later.

### 10.3 Handoff acceptance criteria

- Fill a fixture input, acquire human control, verify browser PID, tab ID, document nonce and field value unchanged.
- Human modifies the input via web viewport; assert actual browser state and event delivery, not merely UI state.
- An agent CLI and MCP mutation both fail while human controls; snapshots still work.
- Human returns control; old refs fail and new snapshot exposes the changed value. Next agent input succeeds.
- Two simultaneous takeover requests yield one controller. Revoked or disconnected controller cannot continue input; stale epoch rejected.
- A slow running action cannot outlive transfer and mutate the tab under the new lease; queue and cancellation tests prove the invariant.

## 11. Embedded web dashboard and authentication

### 11.1 User interface

Single responsive page with dark/light system theme, no external scripts/fonts or CDN. Use semantic HTML, keyboard-accessible controls and clearly visible ownership indicators. Layout:

```text
┌──────────────────────────────────────────────────────────┐
│ FOX   daemon health    active sessions   [refresh]      │
├───────────────┬──────────────────────────────────────────┤
│ Session list  │ Tab strip · URL · title · lease status   │
│ research      │ [Observe] [Take control] [Return control]│
│ documents     ├──────────────────────────────────────────┤
│ ...           │                                          │
│               │       rendered browser viewport          │
│               │                                          │
│               ├──────────────────────────────────────────┤
│               │ Downloads · events · errors              │
└───────────────┴──────────────────────────────────────────┘
```

- Display session name, engine, state, tab count, current lease and handoff reason. List only sessions authorized by the current principal. Shared session link does not reveal other sessions.
- Tab switching for viewer is independent of browser active tab selection until an authorized controller explicitly selects a tab. Show the selected tab's actual content.
- View-only mode never sends mutations. Control mode forwards actual mouse, key and wheel events to the daemon; pressing Take control obtains lease before input is enabled. Return control disables input immediately while waiting for server confirmation.
- Map pointer coordinates from the displayed image content box (account for letterboxing, scroll, resize, DPR) to the current viewport CSS dimensions. Reject out-of-range clicks and outdated frame geometry; do not assume encoded JPEG dimensions equal CSS viewport dimensions.
- Display disconnected, waiting, unsupported and paused states explicitly. Do not make a stale image look like a live stream. Show downloads by ID/status, allow authorized manual download as an attachment, never render downloaded HTML inline. Show JS dialog accept/dismiss UI only to the controller when a dialog event arrives. Browser chrome, native file pickers and OS dialogs are out of scope.

### 11.2 Auth model and trust boundaries

P0 is single-user local-first. The Unix socket is protected by 0700 parent/0600 socket, same UID checks where available and owner verification. CLI/MCP local processes under the same UID are trusted agent principals; this is **not** a boundary against arbitrary malicious code running as that UID. Distinguish the web operator from agent clients by a separate operator credential; do not pretend a same-UID process cannot read its own files. Local operator override is explicitly authenticated using a configured operator secret or an interactive operator prompt; never put the secret in agent output, command-line flags, or scripts. Document limitations of local trust.

- HTTP binds to `127.0.0.1` on configurable/ephemeral port only. `fox view` starts or obtains the local dashboard listener and mints a scoped token. An explicit local operator dashboard bootstrap command or startup procedure must be documented. Never bind to `0.0.0.0` by default.
- Share credentials are at least 256 bits of CSPRNG entropy; store hashes server-side. Scope: session ID, `view` or `control`, expiration (default 15m, maximum configurable 24h), revocation ID. Expiration/revocation closes existing WebSockets and removes controller authorization, not just future HTTP requests.
- Bootstrap link contains token in URL fragment, not query string. Frontend exchanges token via POST for a short-lived HttpOnly SameSite=Strict cookie, removes fragment via history replacement, sets no-referrer and no-store. Reuse token policy must be explicit (one-time exchange recommended). Token itself is a bearer credential; avoid logging it.
- Check Host and Origin against configured local dashboard origin on HTTP mutations and WebSocket upgrade. Require CSRF token for cookie-authenticated mutations; reject cross-origin requests, no wildcard CORS. Set CSP restricting scripts/connections to self and forbid framing. Use Secure cookies when deployed under TLS. Loopback HTTP is local-only; remote sharing is via SSH port forwarding or a configured authenticated TLS reverse proxy, not a public unencrypted listener.
- A view token cannot acquire lease, issue input, navigate, access raw CDP, or enumerate other sessions. A control token may request/release its own session's lease and interact only when authorized; never gets daemon lifecycle/admin privileges. Artifact access must be scoped separately to the authorized session; view token may list/download that session's artifacts only if enabled at issuance (default disabled).
- Do not give the shared browser page access to the FOX control origin. Reject unexpected hosts, cross-site upgrades and unauthenticated requests. Local web pages are untrusted; do not serve their HTML on the dashboard origin.

### 11.3 Web API (separate from privileged Unix socket API)

```text
POST /web/v1/auth/exchange
GET  /web/v1/sessions                 # operator only, scoped response otherwise
GET  /web/v1/sessions/{id}
GET  /web/v1/sessions/{id}/tabs
POST /web/v1/sessions/{id}/takeover
POST /web/v1/sessions/{id}/release
GET  /web/v1/sessions/{id}/events     # SSE or WS, bounded and scoped
GET  /web/v1/sessions/{id}/artifacts
GET  /web/v1/sessions/{id}/artifacts/{artifact_id}/content
GET  /web/v1/sessions/{id}/tabs/{tab_id}/stream  # WS upgrade
```

Input is a typed WS message handled by the same dispatcher/lease gate. No endpoint forwarding arbitrary command JSON from browser viewer to Unix socket. A controller can request `open`, back/forward/reload and tab operations via explicitly allowed typed messages if UI navigation controls are implemented. Avoid exposing raw protocol or arbitrary evaluation.
