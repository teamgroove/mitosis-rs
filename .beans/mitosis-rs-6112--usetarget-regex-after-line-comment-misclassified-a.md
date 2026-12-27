---
# mitosis-rs-6112
title: 'useTarget: regex after line comment misclassified as division'
status: completed
type: task
priority: normal
created_at: 2026-12-27T01:38:19Z
updated_at: 2026-12-27T01:48:37Z
---

Review finding P2 from use-target-fixes-g49n, crates/core/src/builder/mod.rs:506-538. slash_starts_regex skips whitespace across newline before backward // check, so regex /a\)b/ after a // comment line is treated as division and scan fails with Unterminated regular expression. Fix comment handling in scanner and add test.

## Summary of Changes

Closed in lane use-target-fixes-g49n (merged into main as 0612218; verdict pass in reviews/g49n-use-target-fixes-g49n.md; gate 121 tests pass, clippy 0 warnings, 36/36 goldens identical). Scanner handles regex literals incl. escaped parens/character classes and comments; nested useTarget calls incl. template interpolations and standalone top-level statements are rejected with clear errors and tests.
