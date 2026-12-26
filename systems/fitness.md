# Fitness functions

Keep these five; each maps to an invariant, measurement and Go check. Targets that are aspirational are not fake pass/fail claims.

| ID | Invariant / target | Check implementation | Principle / acceptance |
|---|---|---|---|
| F01 | No hidden restart on CLI/handoff; distinct cookies for five sessions | Real deterministic fixture compares PID + document nonce + tab + state; supervised process cleanup | P0002,P0008 / A02–A06,A07–A09,A14,A21–A22 |
| F02 | Zero illegal mutations crossing lease/session; all input routes gated | Transition table/property tests + race tests + real separate CLI/MCP/view/controller; negative epoch/origin/revocation tests | P0003,P0006,P0009 / A14–A17,A19–A20,A26 |
| F03 | Zero escaped writes or false-complete artifacts; original hashes match | Filesystem tests with hostile names/symlinks/limits; browser download integration SHA-256 | P0004,P0006 / A10–A12,A24 |
| F04 | Zero active capture when unobserved; bounded queue/ref/event count; collect PSS/CPU and latency | Counter assertions, stress 100 cycles, benchmark process tree via PSS/cgroup | P0005 / A13,A18,A25 |
| F05 | Layer boundaries and walk structure; no secret/approval violation; every required test really runs | Go AST/import graph, file guard, map links, acceptance evidence validation in CI; independent review for semantic quality | P0001,P0006,P0007 / all A IDs |

Do not encode performance estimates as universal hard gates. Functional invariants are hard gates; if a designated performance target is missed, include actual values, workload and bottleneck. Do not disable sandbox to obtain good numbers. See measurement protocol below.

## 17. Performance and benchmark requirements

### 17.1 Budgets (initial targets, not release claims)

| Metric | Proposed target on reference Linux x86-64 workstation |
|---|---|
| Idle daemon, no engines | PSS ≤ 35 MiB, CPU < 0.5% of one core over 60s |
| Warm CLI round trip to daemon, health/status | p95 ≤ 50 ms excluding shell startup |
| Empty-session startup | p95 ≤ 3s on warm filesystem cache |
| Local-fixture snapshot | p95 ≤ 150 ms for typical 100-node page |
| Local-fixture click dispatch | p95 ≤ 150 ms for actionable target excluding app navigation |
| One idle blank Chromium session | aspirational PSS ≤ 300 MiB, measure actual |
| Five active sessions | no state bleed, deadlocks or unbounded queue growth |
| Observation budget | configured actual response byte cap; report estimated tokens, truncation and task round trips |
| No viewers | zero active capture producers and zero emitted image frames |
| Interactive stream | p95 input-to-visible-frame ≤ 300 ms on loopback fixture |
| Repeated 100-page workflow | no monotonic unbounded retained refs/events/goroutines; record memory slope |

Functional release blockers are deterministic correctness/security failures and unbounded resource growth. Missed performance targets require actual results, profiles and a documented follow-up; they are not permission to disable sandbox or correctness. Hardware-dependent results are not universal. Do not fabricate benchmark numbers.

### 17.2 Benchmark runner

Ship `make bench` (and optional `fox bench` P1) which runs a deterministic local fixture server, records hardware/OS/kernel/Go/browser version, executable and flags, workload, repetitions, warm/cold definition, and machine-readable raw results plus summary. Measure 1/5/10 sessions, 1/5 tabs each, sequential and concurrent use. Workloads: blank/static, local dynamic app with fetch, large semantic tree, infinite-scroll fixture with bounded activity, canvas/animation, authenticated document/PDF, blob file. No external-site benchmark needed for P0.

Metrics: wall time and p50/p95 distributions; CPU time for process tree; total PSS via `/proc/<pid>/smaps_rollup` across owned process identities; private clean/dirty where available; cgroup v2 `memory.current`/`memory.peak` when a delegated cgroup is available, state whether measured. Do not add process RSS as aggregate memory. Record missing permissions or unsupported metrics as unavailable. Separate daemon overhead from full engine tree and measure total runtime. Report exact sample count. Use repeated runs and a defined idle interval (60s) and separate idle/live-view scenarios. For screencast test 2/5/10/20 fps caps and record achieved fps, bytes/sec, dropped frames, active viewers, CPU, first frame latency and input-to-frame latency. Compare standard Chromium vs shell only when both installed, same workload/versions where possible. Optional later WPE/Lightpanda comparisons must separate feature-equivalent and nonvisual workloads.

Measure resource cleanup after close, repeated attach/detach and daemon stop. Add Go benchmarks for dispatcher/serialization/snapshot formatting without replacing end-to-end measurements. Expose lightweight counters in `daemon status --json` for active sessions, tabs, viewers, producers and pending downloads; no mandatory Prometheus stack.
