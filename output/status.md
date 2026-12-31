# Implementation status

As of 2026-12-31: research is upstream documentation, not executed tests. F00 ran and the `fox` command was built on 2026-12-26. Memory per engine is measured in selection.md. Implementation: Rust on Linux, route B. No implied authorization to publish or relax constraints.

| Task | State | Evidence |
|---|---|---|
| F00 | DONE, route B approved | [selection.md](selection.md) |
| `fox` command | DONE, `make integration` passes | [fox.sh](../integration/fox.sh), [scripts.sh](../integration/scripts.sh), [agents.sh](../integration/agents.sh), [engines.sh](../integration/engines.sh), [live.sh](../integration/live.sh) |
| Install, archive and CI | `install.sh` and `make package` work; the CI file never ran, because nothing is published | [ci.yml](../.github/workflows/ci.yml) |
| U00, S00–S06 | NOT_PLANNED | the larger daemon, documents deleted, see [ADR-0005](../principles/decisions/0005-rust-on-agent-browser.md) |

Real sites, 2026-12-27: six papers from arXiv and PLOS in 19 s, two sites at once.

Next: a first real paper list, and a live takeover with the owner.
