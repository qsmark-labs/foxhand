# One authoritative control contract

Status: proposed v2 baseline.

**Trigger:** Every new client, adapter or reused upstream mutation route.

**Rule:** CLI, MCP, batch and human viewer share the same owning policy boundary. No advisory proxy over an independently reachable privileged API. Engine capabilities are version-specific and tested; no silent substitutions.

**Why:** Authority cannot be guaranteed by UI or agent prompting alone.

**Violation:** A legacy route, direct protocol gateway or timed pause allows mutations while the human owns the session; claiming unsupported capabilities.

**Enforced by:** F02/F05, A14–A20, A28; inspect all routes and prove negative mutation tests with actual runtime.
