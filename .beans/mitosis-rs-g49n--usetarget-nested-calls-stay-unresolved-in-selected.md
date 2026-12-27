---
# mitosis-rs-g49n
title: 'useTarget: nested calls stay unresolved in selected branch'
status: in-progress
type: task
priority: low
created_at: 2026-12-27T00:59:28Z
updated_at: 2026-12-27T01:29:52Z
---

Review finding P3 for mitosis-rs-a79l, crates/core/src/builder/mod.rs:436. scan_use_targets skips a nested useTarget call inside another useTarget branch (it advances past the outer call), so the selected branch can emit an unresolved useTarget(...) without its import. Fix the scanner to collect nested calls or reject them explicitly.
