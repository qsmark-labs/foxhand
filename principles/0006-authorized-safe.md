# Respect boundaries and access decisions

Status: proposed baseline awaiting founder confirmation.

**Trigger:** Every navigation, share, download and dependency decision.

**Rule:** Use standard supported automation on authorized workflows; keep browser sandbox and TLS, do not bypass access restrictions, never expose debug endpoints or credentials; enforce scoped shares within stated same-user trust.

**Why:** Sites and local data must remain protected; realistic input does not establish access permission.

**Violation:** Public CDP, cross-session viewer access, automated workaround for HTTP denial, or secrets in logs.

**Enforced by:** F02/F03/F05; A12, A17, A23–A24; security review.
