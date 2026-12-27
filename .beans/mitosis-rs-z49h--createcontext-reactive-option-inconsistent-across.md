---
# mitosis-rs-z49h
title: 'createContext: reactive option inconsistent across targets'
status: completed
type: task
priority: low
created_at: 2026-12-27T01:19:59Z
updated_at: 2026-12-27T02:14:32Z
---

Review finding P3 for mitosis-rs-7c6o, crates/core/src/builder/mod.rs:293-319 and crates/core/src/codegen/svelte.rs:1051-1058. createContext({...}, { reactive: true }) only affects Svelte writable, is ignored by React/Solid/Vue, and Svelte consumers still setContext(key, plainObject) rather than a writable store. Implement consistently or document clearly.

## Summary of Changes

Closed in lane context-fixes-z49h (merged into main as f5ecb93; verdict pass in reviews/z49h-context-fixes-z49h.md; gate 148 tests pass, clippy 0 warnings, 36/36 goldens identical). createContext now rejects reactive: true consistently across all targets (reactive: false accepted; Svelte writable special case removed), rejects top-level declarations/foreign imports/non-createContext statements and computed keys with clear parse errors instead of dropping/flattening; tests added; fixture project-context unchanged and builds five targets.
