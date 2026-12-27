---
# mitosis-rs-z49h
title: 'createContext: reactive option inconsistent across targets'
status: in-progress
type: task
priority: low
created_at: 2026-12-27T01:19:59Z
updated_at: 2026-12-27T02:03:02Z
---

Review finding P3 for mitosis-rs-7c6o, crates/core/src/builder/mod.rs:293-319 and crates/core/src/codegen/svelte.rs:1051-1058. createContext({...}, { reactive: true }) only affects Svelte writable, is ignored by React/Solid/Vue, and Svelte consumers still setContext(key, plainObject) rather than a writable store. Implement consistently or document clearly.
