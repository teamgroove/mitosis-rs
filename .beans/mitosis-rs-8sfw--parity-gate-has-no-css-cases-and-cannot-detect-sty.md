---
# mitosis-rs-8sfw
title: Parity gate has no css= cases and cannot detect styling regressions
status: todo
type: task
priority: critical
created_at: 2026-12-23T23:44:41Z
updated_at: 2026-12-23T23:44:41Z
---

grep -c 'css=' testdata/gate/inputs.jsonl returns 0 across 25 inputs (5 components x 5 targets). The 75/75 byte-identical claim therefore says nothing about styling. Gate must go red on the nested-css repro before the compiler fix can be trusted.
