# ADR-0001 — Engine and reuse gate

Status: superseded for stack selection by [ADR-0004](0004-reuse-first.md); historical native-Go fallback rationale retained.

Context: visual takeover is indispensable to the original use case. Existing agent-browser has CLI, session and streaming primitives; Lightpanda lacks full visual rendering; WPE is a serious experiment but introduces embedding work [E01–E11].

Decision: native Go standard Chromium/CDP with Rod; one explicitly configured browser executable, no other production engine. The F00 competitor baseline asks whether stock agent-browser already satisfies the job; if yes, present evidence to founder before investing further. Do not silently use two runtimes, fork a competitor, or use an alternate backend to evade access restrictions.

Consequences: Go owns protocol and authority; we build more of the interactions than a wrapper; Chromium memory is real. Headless shell performance is a later measured optimization.

Confirmation: F00 local fixture tests, A02/A10/A11/A14, benchmark 1/5/10 sessions. If F00 fails, preserve evidence and choose only an explicitly approved alternate plan. No requirement reduction by stealth.
