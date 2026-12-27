---
# mitosis-rs-jha6
title: 'Types: add checked fixtures for Vue withDefaults and Solid .tsx tsc path'
status: completed
type: task
priority: low
created_at: 2026-12-27T18:36:49Z
updated_at: 2026-12-27T18:53:05Z
---

Review finding P3 from qtk8 type-emission-phase2-qtk8. No checked-in fixture/test covers Vue withDefaults branch or compiling Solid project-build .tsx path with tsc (script covers CLI .jsx+.d.ts); reviewer verified manually. Add regression fixtures/check cases.

## Summary of Changes

Closed in lane types-followups-9959 (merged into main as 5e18077; verdict pass in reviews/9959-types-followups-9959.md; 7-step gate green incl type checks). Angular .d.ts sidecar exposes only emitted @Input props (no @Output/children function/any lies) with positive+negative tsc checks; fixture testdata/typed-targets/vue-defaults.lite.tsx plus check-types.sh coverage for Vue withDefaults and Solid project-build .tsx tsc path; Rust tests added; goldens/compat unchanged. Coordinator refreshed bundled wasm on main.
