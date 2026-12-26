# Product needs, constraints and hypotheses

| ID | Need (why) | Classification |
|---|---|---|
| N01 | Agent can use normal websites and JS apps repeatedly, maintaining live work. | Confirmed need |
| N02 | Browser doesn't disturb the user's desktop. | Confirmed need; headed + virtual display was an implementation proposal, not mandatory |
| N03 | User can see what's happening and take over for an authorized human-only step or correction. | Confirmed need; same-tab continuity essential |
| N04 | Obtain PDFs and arbitrary downloaded file bytes for downstream agent work. | Confirmed need; exact supported workflows must be tested |
| N05 | Many independent jobs can operate at once without confusing sessions. | Confirmed need; session count target provisional |
| N06 | Terminal-first, continuous command interaction and reproducible scripts, optionally MCP. | Confirmed need; exact protocol/command names replaceable |
| N07 | Low RAM, disk size, time-to-first-action and token consumption. | Confirmed preference/high-value outcome; numerical budgets below are proposals |
| N08 | Broad compatibility and reliable operation on websites where automation is permitted; human-like usability (normal focus, pointer, keyboard, scrolling). | Need; no claim of undetectability; access challenges stop for authorized human interaction, not automated circumvention |
| N09 | User can install/run it simply, without subscription or mandatory cloud. | Local-first recommendation consistent with prior PRD; confirm when distribution changes |
| C01 | Main control-plane binary in Go. | User requirement; third-party browser process/UI may be another language. Whether an existing Rust product is acceptable as a complete substitute is open. |
| C02 | No unsolicited visible local browser windows; Linux amd64 first. | Confirmed; macOS/ARM/WSL2 future compatibility, not certified |
| C03 | Single trusted local operator, separate agent/human capabilities. | Provisional trust scope; not hosted hostile multi-tenancy |
| H01 | User values true exclusive handoff enough to choose FOX over PinchTab/GSD/agent-browser. | Unvalidated product hypothesis |
| H02 | Smaller graphical engines save enough total memory on actual persistent-tab workloads. | Unvalidated technical hypothesis |
| H03 | Full P0 fits a weekend. | Not established; old PRD estimated 30–56 focused hours for full custom build. Reuse-first may fit a narrow demo. |

**Reject false requirements:** Camoufox specifically, an X server, a VNC server, zero dependencies, full Playwright API compatibility, running a language model in the daemon, perfect website access, 26 MB for the whole application, or automatic fallback across engines.

Canonical release requirement IDs and gates: [PRD](../PRD.md). No named engine is a requirement. The main Go binary remains a constraint unless founder explicitly relaxes it. Runtime decisions are empirical.
