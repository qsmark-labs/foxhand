# Semantic first; pixels when needed

Status: proposed v2 baseline.

**Trigger:** Every observation, selector and viewer design.

**Rule:** Default to bounded actionable semantic observations; request screenshots only for visual needs. Never misrepresent schematic/text-only output as faithful graphical rendering. Use explicit capability errors with stable IDs.

**Why:** Agents need compact, useful context and correct actions; humans need the actual page.

**Violation:** Unbounded raw HTML/images by default, context-dependent silent target selection, claiming visual support that does not exist.

**Enforced by:** F01/F04; A07–A09, A13, A28; actual output byte/token and task round-trip measurements.
