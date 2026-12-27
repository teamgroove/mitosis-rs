---
# mitosis-rs-6112
title: 'useTarget: regex after line comment misclassified as division'
status: in-progress
type: task
priority: normal
created_at: 2026-12-27T01:38:19Z
updated_at: 2026-12-27T01:38:19Z
---

Review finding P2 from use-target-fixes-g49n, crates/core/src/builder/mod.rs:506-538. slash_starts_regex skips whitespace across newline before backward // check, so regex /a\)b/ after a // comment line is treated as division and scan fails with Unterminated regular expression. Fix comment handling in scanner and add test.
