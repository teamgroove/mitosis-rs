---
# mitosis-rs-hqlr
title: 'useTarget: regex literal with parenthesis breaks call scan'
status: in-progress
type: task
priority: low
created_at: 2026-12-27T00:59:28Z
updated_at: 2026-12-27T01:29:52Z
---

Review finding P3 for mitosis-rs-a79l, crates/core/src/builder/mod.rs:198. find_matching_paren does not recognize regex literals, so a ')' inside a regex literal in a branch can terminate the useTarget scan early and produce a parse error. Teach the scanner about regex literals or fail with a clear reason.
