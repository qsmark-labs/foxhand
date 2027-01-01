# Implementation status

As of 2027-01-01: research is upstream documentation, not executed tests. F00 ran and the `fox` command was built on 2026-12-26. Memory per engine is measured in selection.md. Implementation: Rust on Linux, route B. No implied authorization to release or relax constraints.

| Task | State | Evidence |
|---|---|---|
| F00 | DONE, route B approved | [selection.md](selection.md) |
| `fox` command | DONE, `make integration` passes | [fox.sh](../integration/fox.sh), [scripts.sh](../integration/scripts.sh), [agents.sh](../integration/agents.sh), [engines.sh](../integration/engines.sh), [live.sh](../integration/live.sh) |
| Strict Rust profile of qsm-stack, unit and property tests | DONE, `make test` passes | [Cargo.toml](../Cargo.toml), [clippy.toml](../clippy.toml), [deny.toml](../deny.toml), `src/**/tests.rs` |
| Install, archive and CI | DONE; CI runs every check and installs the archive without Rust. Released: [0.1.0](https://github.com/qsmark-labs/foxhand/releases/tag/v0.1.0) | [ci.yml](../.github/workflows/ci.yml) |
| U00, S00–S06 | NOT_PLANNED | the larger daemon, documents deleted, see [ADR-0005](../principles/decisions/0005-rust-on-agent-browser.md) |

Real sites, 2026-12-27: six papers from arXiv and PLOS in 19 s, two sites at once.

Next: a first real paper list.
