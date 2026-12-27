---
# mitosis-rs-cc73
title: 'createContext: top-level declarations and computed keys dropped'
status: completed
type: task
priority: low
created_at: 2026-12-27T01:19:59Z
updated_at: 2026-12-27T02:14:32Z
---

Review finding P3 for mitosis-rs-7c6o, crates/core/src/builder/mod.rs:191-315 and crates/core/src/codegen/mod.rs:256-296. Top-level declarations/imports in a context module are dropped and computed keys are flattened to literal strings, so references can become undefined. Preserve declarations/imports or reject unsupported forms explicitly.

## Summary of Changes

Closed in lane context-fixes-z49h (merged into main as f5ecb93; verdict pass in reviews/z49h-context-fixes-z49h.md; gate 148 tests pass, clippy 0 warnings, 36/36 goldens identical). createContext now rejects reactive: true consistently across all targets (reactive: false accepted; Svelte writable special case removed), rejects top-level declarations/foreign imports/non-createContext statements and computed keys with clear parse errors instead of dropping/flattening; tests added; fixture project-context unchanged and builds five targets.
