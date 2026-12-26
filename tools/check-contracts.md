# Exact check contracts

The Go check takes root path, explicit mode, optional JSON output. Exit 0 only on complete successful check, 1 for rule violation, 2 misuse/unreadable inputs; structured diagnostic contains rule ID, file, reason and remediation, not secret content. Prefer Go stdlib `go/parser`, `go/token`, `filepath`, `os`, `encoding/json`, `os/exec` with args (never shell). Pin executable versions explicitly. Run from correct module, verify repo root, handle paths safely and avoid following symlinks.

## Walk (F05)

- AGENTS.md exists, at most 80 lines, all referenced local file paths exist; exactly the four root planning directories have `CONTEXT.md` with Inputs/Process/Outputs. All task files have those sections, dependencies, acceptance and stop rule. All markdown internal links in canonical planning files resolve; generated product paths promised in prose are not falsely tested as existing before implementation. Parse and validate markdown headings/link paths; tests positive and missing file/section.
- Human/clean-context walk: a new agent reads AGENTS→PRD→current task and can name next action, invariant and acceptance. Mechanical walk cannot certify understanding; record reviewer output separately.

## Boundaries (F05)

Inspect Go imports in actual product module relative to declared module path, including tests except explicitly approved integration fixture boundary. Reject forbidden imports defined in systems/boundaries.md; do not silently ignore parse errors. For reuse route, derive an explicit actual package/route mapping from F00, then enforce equivalent direction and ownership (not fallback naming). Verify deliberate violating fixture fails. Architecture is not just directory name matching; test the named forbidden directions. Product may not import tools module.

## Change guard (P0006/P0007)

Use Git staged paths for fast local gate; CI compares reviewed base to head. Reject `.env` except documented non-secret example, private keys/credential/profile/artifact paths, hand edits in explicitly generated dirs. Report path/rule only; never print secret bytes. A new approved ADR referencing changed principle/check is necessary but not sufficient for human approval. A repo-local flag cannot certify identity; use real human PR review/protected branch when hosted, or explicit local user sign-off recorded in review log. Do not auto-author approval. For initial creation of baseline principles, distinguish founder-confirmed release scope from installing a proposed plan; no code modifications to stable principles by agent after baseline. If no hosted CI, local guard is a convenience, not adversarial enforcement.

## Completion/release gate (F05 + F01–F04)

A running `make verify` orchestrates actual required test commands and checks parsed Go test events for required scenarios; machine-readable evidence maps A01–A28 to actual executed test names/results, not a manually filled green table. Any required skipped, missing or failed test blocks full P0. If an acceptance case spans multiple tests, all named cases required. Go check validates paths/results, CI independently invokes the suites. Screenshot UI quality has reviewer gate, not false automated score. Benchmark targets produce measured report; missing measurements or resource limit violation described in systems/fitness.md. Keep check output bounded and release reports honest.

## Hook speed and behavior

Pre-commit runs fast staged guards (aim <2s); post-edit formatting/fast lint changed Go files; task-stop gate checks only current acceptance commands with finite timeout and loop protection. Long integration/CI remain separate. Use git/harness hook configuration matching installed tool. All hook logic thin wrappers to same Go binaries; shell glue may invoke them but never encode rules. `--no-verify` may bypass local hooks; do not claim they enforce against arbitrary local code.
