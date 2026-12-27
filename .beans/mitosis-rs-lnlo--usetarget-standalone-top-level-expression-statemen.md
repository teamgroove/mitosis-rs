---
# mitosis-rs-lnlo
title: 'useTarget: standalone top-level expression statement is dropped'
status: completed
type: task
priority: low
created_at: 2026-12-27T00:59:28Z
updated_at: 2026-12-27T01:48:37Z
---

Review finding P3 for mitosis-rs-a79l, crates/core/src/builder/mod.rs:793. A standalone top-level useTarget({...}) expression statement in a component body is not collected or emitted; only const bindings, hook callbacks, getters/methods, JSX expressions and handlers capture it. Cover it or document the limitation explicitly.

## Summary of Changes

Closed in lane use-target-fixes-g49n (merged into main as 0612218; verdict pass in reviews/g49n-use-target-fixes-g49n.md; gate 121 tests pass, clippy 0 warnings, 36/36 goldens identical). Scanner handles regex literals incl. escaped parens/character classes and comments; nested useTarget calls incl. template interpolations and standalone top-level statements are rejected with clear errors and tests.
