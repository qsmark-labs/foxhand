# Implementation status

As of 2026-12-26: research is upstream documentation, not executed tests. F00 ran and the `fox` command was built on 2026-12-26. Memory per engine is measured in selection.md. Implementation: Rust on Linux, route B. No implied authorization to publish or relax constraints.

| Task | State | Evidence |
|---|---|---|
| F00 | DONE, route B approved | [selection.md](selection.md) |
| `fox` command | DONE, `make integration` passes | [fox.sh](../integration/fox.sh), [scripts.sh](../integration/scripts.sh) |
| U00 | NOT_STARTED | interface contract only |
| S00–S06 | NOT_STARTED | detailed acceptance specification only |

Decision 4, by the owner on 2026-12-26: `fox` moves the pointer and types like a person everywhere, `--input-mode instant` is the fast way.

Decision 5, by the owner on 2026-12-26: scripts are Rhai files run by `fox run`, shell use stays.

Next: a review and the merge of `fox-command`.
