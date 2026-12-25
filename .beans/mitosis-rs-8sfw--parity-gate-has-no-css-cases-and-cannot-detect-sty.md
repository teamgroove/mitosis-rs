---
# mitosis-rs-8sfw
title: Parity gate has no css= cases and cannot detect styling regressions
status: completed
type: task
priority: critical
created_at: 2026-12-23T23:44:41Z
updated_at: 2026-12-24T00:41:08Z
---

grep -c 'css=' testdata/gate/inputs.jsonl returns 0 across 25 inputs (5 components x 5 targets). The 75/75 byte-identical claim therefore says nothing about styling. Gate must go red on the nested-css repro before the compiler fix can be trusted.

## Closed
The gate corpus now contains two components with css= objects (repro and one other). The repro case is the nested-styles reproduction from the class-collision bug; it is in the corpus for all five targets and the gate is GREEN.
