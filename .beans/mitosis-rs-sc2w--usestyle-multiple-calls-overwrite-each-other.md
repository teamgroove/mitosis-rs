---
# mitosis-rs-sc2w
title: 'useStyle: multiple calls overwrite each other'
status: completed
type: task
priority: low
created_at: 2026-12-27T02:11:00Z
updated_at: 2026-12-27T02:29:13Z
---

Review finding P3 for mitosis-rs-sedv, builder/mod.rs collect_style assigns self.style = Some(css); only last call (body overrides module-level) is emitted with no concatenation or diagnostic. Concatenate or document/reject.

## Summary of Changes

Closed in lane use-style-sc2w (merged into main as edc58df; verdict pass in reviews/sc2w-use-style-sc2w.md; gate 164 tests pass, clippy 0 warnings, 36/36 goldens identical). collect_style now concatenates multiple useStyle calls with newline in deterministic collected order (module-level then body source order) instead of overwriting; builder unit tests added.
