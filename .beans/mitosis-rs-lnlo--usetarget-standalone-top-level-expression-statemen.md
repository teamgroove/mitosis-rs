---
# mitosis-rs-lnlo
title: 'useTarget: standalone top-level expression statement is dropped'
status: in-progress
type: task
priority: low
created_at: 2026-12-27T00:59:28Z
updated_at: 2026-12-27T01:29:52Z
---

Review finding P3 for mitosis-rs-a79l, crates/core/src/builder/mod.rs:793. A standalone top-level useTarget({...}) expression statement in a component body is not collected or emitted; only const bindings, hook callbacks, getters/methods, JSX expressions and handlers capture it. Cover it or document the limitation explicitly.
