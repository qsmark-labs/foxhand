# Ordered vertical slices and budget

Use the task files below as task state contracts (inputs/process/outputs). Plan bottom-up; execution follows dependency order. F00 is disposable technical feasibility and [route selection](selection.md), U00 is interface tracer, S00 is the real walking skeleton. A gate fails if expected evidence is absent. For a one-shot agent run, proceed autonomously through approved/reversible slices and stop affected path only on blocker. A clean-context verification is an independent session or reviewer when available. No forced parallelism. No horizontal build, no speculative adapters.

| Task | Outcome | Hours low–high (engineering estimate, not observed) | Required acceptance |
|---|---|---:|---|
| [F00](tasks/00-feasibility.md) | Browser, source and reuse feasibility | 2–3 | capability evidence + decision |
| [U00](tasks/01-interface.md) | domain/CLI/UI seam and freeze | 1–2 | annotated states + contract tests |
| [S00](tasks/02-walking-skeleton.md) | runnable selected daemon and first real persistent loop | 3–5 | A01–A03 |
| [S01](tasks/03-session-tabs.md) | session/tab/recovery correctness | 3–5 | A04–A06,A21–A22 |
| [S02](tasks/04-interaction.md) | references, actions, waits, errors | 3–6 | A07–A09,A23,A27–A28 |
| [S03](tasks/05-artifacts.md) | real downloads/inline PDF/limits | 3–6 | A10–A12 |
| [S04](tasks/06-takeover.md) | scoped dashboard and exclusive live takeover | 5–9 | A13–A18,A24,A26 |
| [S05](tasks/07-automation.md) | batch/REPL/MCP | 2–4 | A19–A20 |
| [S06](tasks/08-release.md) | install, resource evidence, CI | 3–5 | A25 + full verify |

For A0/A1 stock/reuse, a slice can be certified by equivalent real upstream functionality and test results; implement only gaps, mapping actual paths. Do not repeat work merely to satisfy fallback layout. U00 is an interface tracer only if changes are needed.

Native fallback estimate subtotal: **25–45 hours** of focused engineering, plus 20–25% of subtotal contingency (~5–11h): **30–56 hours**. These are speculative planning ranges, not model speed predictions; real effort depends on browser capability, existing repo and implementation quality. This does not fit a 12-hour weekend. A 12-hour checkpoint requires reuse-first or a narrower approved core: F00, S00 and one handoff/download scenario with appropriate safety. Do not silently downgrade the full release to fit time. If user confirms strict weekend, create explicit scope ADR and update traceability; remaining tests become next release, not green. The fastest reward remains a real CLI session before polish.

Tasks and output paths below are the canonical handoffs. Update `output/status.md` with completed/blocked task, next task and evidence links. Never write temporary run notes into principles. Every task has timebox and stop rule. Commit on green locally if permitted; never push/publish without authorization.
