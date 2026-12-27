---
# mitosis-rs-l79u
title: 'Types: global config types true silently skips unsupported target'
status: in-progress
type: task
priority: low
created_at: 2026-12-27T18:03:22Z
updated_at: 2026-12-27T18:03:22Z
---

Review finding P3 from z4h4 type-ir-react-z4h4, crates/build/src/build.rs sidecar_requested. Only per-target options.<target>.types errors for unsupported targets; global config types true with targets:[svelte] writes/reports nothing. Apply target check to global types and test.
