---
# mitosis-rs-9959
title: 'Types: Angular sidecar class shape diverges from emitted class'
status: in-progress
type: task
priority: low
created_at: 2026-12-27T18:36:49Z
updated_at: 2026-12-27T18:41:18Z
---

Review finding P3 from qtk8 type-emission-phase2-qtk8. profile.d.ts declares onSave?: (...args:any[])=>any and children?: any while emitted profile.ts has @Output() onSave = new EventEmitter<any>() and no children member; fallback declaration alone misleads. Omit outputs/children from sidecar class fields or document props-only contract.
