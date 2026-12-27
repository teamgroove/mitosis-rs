---
# mitosis-rs-2hy3
title: 'useTarget: nested call inside template literal still leaks'
status: completed
type: task
priority: normal
created_at: 2026-12-27T01:38:19Z
updated_at: 2026-12-27T01:48:37Z
---

Review finding P2 from use-target-fixes-g49n, crates/core/src/builder/mod.rs:786-850. scan_use_targets skips backticks wholesale, so nested useTarget inside a template-literal interpolation in a branch is not detected by the recursive check and leaks unresolved without import. Collect or reject explicitly and add a regression test.

## Summary of Changes

Closed in lane use-target-fixes-g49n (merged into main as 0612218; verdict pass in reviews/g49n-use-target-fixes-g49n.md; gate 121 tests pass, clippy 0 warnings, 36/36 goldens identical). Scanner handles regex literals incl. escaped parens/character classes and comments; nested useTarget calls incl. template interpolations and standalone top-level statements are rejected with clear errors and tests.
