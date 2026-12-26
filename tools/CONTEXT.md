# Tools context contract

## Inputs
`systems/fitness.md`; applicable principle rule; `check-contracts.md`; actual product module and current task.

## Process
Implement only checks with named invariant; test check behavior with positive and deliberately violating fixtures. Hook adapters call Go checks. CI repeats checks. Do not skip parse errors or invent pass status.

## Outputs
Fast Go checks, test output, deterministic machine-readable diagnostics, evidence. Never define a new product rule inside a tool.
