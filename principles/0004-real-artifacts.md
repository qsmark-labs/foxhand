# Artifacts are original and bounded

Status: proposed baseline awaiting founder confirmation.

**Trigger:** Every save, download, or print.

**Rule:** Only actual verified bytes may be complete; confine writes to session-owned paths and separate original PDF from print output. Fail closed on ambiguity/limits.

**Why:** Agents consume files, not descriptions; wrong or partial artifacts break downstream workflows. [E07]

**Violation:** Partial/misidentified file marked complete or browser-provided name writes outside store.

**Enforced by:** F03 artifact integrity; A10–A12, A24.
