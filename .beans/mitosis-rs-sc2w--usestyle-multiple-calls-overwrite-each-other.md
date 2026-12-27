---
# mitosis-rs-sc2w
title: 'useStyle: multiple calls overwrite each other'
status: in-progress
type: task
priority: low
created_at: 2026-12-27T02:11:00Z
updated_at: 2026-12-27T02:19:21Z
---

Review finding P3 for mitosis-rs-sedv, builder/mod.rs collect_style assigns self.style = Some(css); only last call (body overrides module-level) is emitted with no concatenation or diagnostic. Concatenate or document/reject.
