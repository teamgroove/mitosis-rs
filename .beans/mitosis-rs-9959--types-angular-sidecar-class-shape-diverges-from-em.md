---
# mitosis-rs-9959
title: 'Types: Angular sidecar class shape diverges from emitted class'
status: completed
type: task
priority: low
created_at: 2026-12-27T18:36:49Z
updated_at: 2026-12-27T18:53:05Z
---

Review finding P3 from qtk8 type-emission-phase2-qtk8. profile.d.ts declares onSave?: (...args:any[])=>any and children?: any while emitted profile.ts has @Output() onSave = new EventEmitter<any>() and no children member; fallback declaration alone misleads. Omit outputs/children from sidecar class fields or document props-only contract.

## Summary of Changes

Closed in lane types-followups-9959 (merged into main as 5e18077; verdict pass in reviews/9959-types-followups-9959.md; 7-step gate green incl type checks). Angular .d.ts sidecar exposes only emitted @Input props (no @Output/children function/any lies) with positive+negative tsc checks; fixture testdata/typed-targets/vue-defaults.lite.tsx plus check-types.sh coverage for Vue withDefaults and Solid project-build .tsx tsc path; Rust tests added; goldens/compat unchanged. Coordinator refreshed bundled wasm on main.
