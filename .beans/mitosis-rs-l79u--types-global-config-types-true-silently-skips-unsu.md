---
# mitosis-rs-l79u
title: 'Types: global config types true silently skips unsupported target'
status: completed
type: task
priority: low
created_at: 2026-12-27T18:03:22Z
updated_at: 2026-12-27T18:14:16Z
---

Review finding P3 from z4h4 type-ir-react-z4h4, crates/build/src/build.rs sidecar_requested. Only per-target options.<target>.types errors for unsupported targets; global config types true with targets:[svelte] writes/reports nothing. Apply target check to global types and test.

## Summary of Changes

Closed during run r8; fix verified in z4h4 fixes commits 9da3a3a/9bbeff2 and final review pass reviews/z4h4-type-ir-react-z4h4.md, merged main 1efe70d.
