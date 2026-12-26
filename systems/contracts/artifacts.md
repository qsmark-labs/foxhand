# Downloads and artifacts

## 13. Download and artifact subsystem

### 13.1 Required cases

| Case | P0 behavior |
|---|---|
| Link or button returning Content-Disposition attachment | Browser native download, completion events |
| Authenticated download URL | Use current browser's authorized session, native download or supported same-session resource retrieval |
| JavaScript-generated Blob/file | Native download event and actual artifact bytes |
| Inline PDF served over HTTP(S) | Save original PDF bytes with current authorized browser context; no screenshot or print substitution |
| HTML page as PDF | `print pdf` via supported engine print API, separate artifact kind |
| Screenshot | Actual rendered page image as an artifact; no binary stdout dump |

Use supported browser download behavior and browser-level progress events. Configure a private incoming directory per process, preferably GUID-based filenames if supported. Subscribe before triggering the action. Browser may choose its own temporary file suffix; don't assume `.part` versus `.crdownload`. On completion, confirm expected staging file, verify size and move to a daemon-controlled final path on the same filesystem. For daemon-written data, use a unique temp file and atomic rename. Mark completed only after file finalization and metadata persist.

For explicit inline PDF retrieval, prefer browser-owned resource/body retrieval if available and size-bounded; otherwise a supported browser-session request mechanism or explicit authenticated GET with correct origin/cookie scope. Never export cookies to clients, forward credentials to unrelated redirect destinations, bypass CORS/access policy, or indiscriminately replay authenticated requests. Do not retry POST or other state-changing downloads. If the selected engine cannot safely retrieve original bytes, report `UNSUPPORTED_CAPABILITY`; the standard Chrome P0 baseline must pass the controlled authenticated and inline fixtures. Where original resource is unavailable, state that rather than passing off a printed page as the original. Do not promise every server's proprietary download flow will work.

`download LOCATOR` triggers a click on the resolved actionable element and correlates the ensuing event using frame/target and request context. Register a pending operation before click; if ambiguous concurrent downloads arise, expose IDs and return a clear ambiguity diagnostic instead of assigning the wrong file. `download --url` initiates an authorized HTTP(S) download in the current browser context without replacing the active tab when possible; use a temporary owned tab if required, track it explicitly and clean it up. `--wait` waits for a specific artifact outside the mutation actor. Other downloads initiated by a user or page also appear in the session registry.

### 13.2 Artifact model

```json
{
  "id": "a_7c9f...",
  "session_id": "s_...",
  "tab_id": "t_...",
  "kind": "download",
  "state": "complete",
  "filename": "invoice.pdf",
  "mime_type": "application/pdf",
  "size_bytes": 182932,
  "sha256": "hex-digest",
  "path": "/home/user/.local/share/fox/sessions/.../artifacts/a_...-invoice.pdf",
  "created_at": "RFC3339 timestamp"
}
```

Artifact states: `pending`, `in_progress`, `complete`, `failed`, `cancelled`. Add failure code/details when applicable. Size unknown is null/omitted, not zero. Source URL may be retained only in redacted form (strip userinfo, query and fragment by default). Do not expose host paths to remote viewers; use authorized artifact IDs. CLI/MCP local clients may receive absolute path.

### 13.3 File safety and limits

- Fixed per-session artifact directory, restrictive permissions. Browser-provided names are untrusted. Strip path components including Windows separators, controls, reserved names, and bound name length. Prefix final file with generated artifact ID; no overwrites or user-defined arbitrary write paths in P0.
- Use secure relative/openat-style filesystem handling and no-follow semantics as appropriate; reject symlink targets and nonregular files. Ensure final resolved path remains inside session directory. Staging and finalization must be race-safe within the documented local trust model.
- Defaults: 100 MiB per artifact, 1 GiB per session, configurable; enforce streaming byte limits, check free disk, cancel native downloads as progress exceeds limit. Native browser writes may overshoot between progress notifications; document best-effort bound and use filesystem/cgroup quota if strict enforcement is required. Never claim hard disk quota enforcement if not implemented.
- On cancellation or failure, remove only owned staging files; do not publish partial files as complete. No auto-open, no execution, no archive extraction. Validate PDF fixture starts with PDF signature and checksum matches expected original; MIME type is metadata, not trusted evidence that a file is safe.
- Artifact downloads served as attachments with `nosniff`, no-cache, no inline rendering, and scoped auth. Do not expose arbitrary host files.
