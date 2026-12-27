# Enforcement catalog (planned, not implemented)

> Not built. This layer describes a larger daemon. The current product is [README](../README.md) on the route of [ADR-0005](../principles/decisions/0005-rust-on-agent-browser.md).

| Tool / invocation | Rule | Runs |
|---|---|---|
| `go run ./cmd/guard -root .. -mode walk` (from tools module) | F05 map/contract shape | edit/CI |
| `go run ./cmd/guard -root .. -mode boundaries` | F05 import direction | edit/CI |
| `go run ./cmd/guard -root .. -mode changes` | P0006/P0007 secrets, generated paths, approval | pre-commit/agent hook/CI |
| `go test ./...` (tools module) | check implementation positive/negative fixtures | fast and CI |
| `make integration` / `make race` | F01–F04 real behavior | per slice/CI |
| `make verify` | F05 traceability + complete acceptance, no required skip | release/CI |
| `make bench` | F04 resource measurements | release, explicit runs |

Use a single small guard command with submodes rather than five binaries. No Go check code is delivered here: task S00 implements it along with real product slice (the supplied PSMT scaffold and example tests are references, not verified here). Thin hooks only call this tool. Rule lives in principles/systems. Validate guard itself with intentional fixture violations.
