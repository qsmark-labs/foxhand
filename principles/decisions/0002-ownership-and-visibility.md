# ADR-0002 — Ownership and visibility

Status: proposed; inherited prior shape.

Decision: per-session process/profile and actor; same dispatcher for all adapters; browser-native headless page frames rather than hidden desktop. Web listener loopback only, scoped credentials, zero unobserved capture, explicit paused state on controller loss. Browser-internal debug endpoint is not exposed through product. Same-UID clients are trusted; this is not adversarial multi-tenant isolation.

Consequences: no OS dialogs or browser chrome; more memory than shared contexts, but unambiguous ownership and crash separation. No claim that web UI is a secure sandbox for hostile local code.

Confirmation: A03–A06, A13–A18, A21–A22, A24–A26.
