# Product glossary

| Term | Definition |
|---|---|
| Daemon | Single Go process owning registry, command execution and browser children. |
| Session | Named logical browsing workspace with opaque ID, dedicated browser process and private profile/artifacts. |
| Browser | Actual selected graphical browser process tree (standard Chromium in P0); not a CLI invocation. |
| Tab | Stable logical target within a live session; not a document or URL. |
| Document generation | Identifies loaded document lifetime for reference validity; navigation may change it. |
| Snapshot | Bounded semantic observation with generation-bound actionable refs. |
| Ref | Opaque monotonically allocated reference to a specific current DOM node; not a reusable selector. |
| Locator | User-provided CSS, accessible role/name or current ref. |
| Lease | Exclusive session mutation authority with monotonic epoch. Observe is not control. |
| Controller | Authenticated human web client holding current lease. |
| Share | Revocable scoped, hashed bearer credential exchanged for local viewer auth. |
| Artifact | Session-owned complete or in-progress output (download/print/screenshot) with ID and metadata. |
| Capability | Verified supported operation on selected runtime, not a marketing promise. |
| P0 | Full proposed release gate; checkpoint does not imply full P0. |
| Checkpoint | Narrow working demo, not release certification. |
