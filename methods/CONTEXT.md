# Methods context contract

> Not built. This layer describes a larger daemon. The current product is [README](../README.md) on the route of [ADR-0005](../principles/decisions/0005-rust-on-agent-browser.md).

## Inputs
`PRD.md`; `systems/domain-sheet.md`; selected contracts and principles; `slices.md`; exact next task file.

## Process
Work on one narrow outcome. Write acceptance test first (or bounded evidence for spikes), build real slice, run fast then full checks, collect evidence. Do not advance on failed mandatory gates.

## Outputs
Working slice + observed proof in `output/`; update task status; ADR proposal only when needed.
