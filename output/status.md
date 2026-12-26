# Implementation status

As of 2026-12-26: research is upstream documentation, not executed tests. F00 ran and the `fox` command was built on 2026-12-26. No benchmark yet. Implementation: Rust on Linux, route B. No implied authorization to publish or relax constraints.

| Task | State | Evidence |
|---|---|---|
| F00 | DONE, route B approved | [selection.md](selection.md) |
| `fox` command | DONE, `make integration` passes | [integration/fox.sh](../integration/fox.sh) |
| U00 | NOT_STARTED | interface contract only |
| S00–S06 | NOT_STARTED | detailed acceptance specification only |

Next: memory per engine, then the owner decides whether FOX picks the engine by task.
