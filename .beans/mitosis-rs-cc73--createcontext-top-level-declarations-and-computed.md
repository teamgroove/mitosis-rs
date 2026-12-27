---
# mitosis-rs-cc73
title: 'createContext: top-level declarations and computed keys dropped'
status: in-progress
type: task
priority: low
created_at: 2026-12-27T01:19:59Z
updated_at: 2026-12-27T02:03:02Z
---

Review finding P3 for mitosis-rs-7c6o, crates/core/src/builder/mod.rs:191-315 and crates/core/src/codegen/mod.rs:256-296. Top-level declarations/imports in a context module are dropped and computed keys are flattened to literal strings, so references can become undefined. Preserve declarations/imports or reject unsupported forms explicitly.
