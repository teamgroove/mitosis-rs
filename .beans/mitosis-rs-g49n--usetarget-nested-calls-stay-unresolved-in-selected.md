---
# mitosis-rs-g49n
title: 'useTarget: nested calls stay unresolved in selected branch'
status: completed
type: task
priority: low
created_at: 2026-12-27T00:59:28Z
updated_at: 2026-12-27T01:48:37Z
---

Review finding P3 for mitosis-rs-a79l, crates/core/src/builder/mod.rs:436. scan_use_targets skips a nested useTarget call inside another useTarget branch (it advances past the outer call), so the selected branch can emit an unresolved useTarget(...) without its import. Fix the scanner to collect nested calls or reject them explicitly.

## Summary of Changes

Closed in lane use-target-fixes-g49n (merged into main as 0612218; verdict pass in reviews/g49n-use-target-fixes-g49n.md; gate 121 tests pass, clippy 0 warnings, 36/36 goldens identical). Scanner handles regex literals incl. escaped parens/character classes and comments; nested useTarget calls incl. template interpolations and standalone top-level statements are rejected with clear errors and tests.
