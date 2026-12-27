---
# mitosis-rs-lum7
title: 'Types: T | null loses null instead of Any/optional'
status: completed
type: task
priority: low
created_at: 2026-12-27T18:03:22Z
updated_at: 2026-12-27T18:14:16Z
---

Review finding P3 from z4h4 type-ir-react-z4h4, crates/core/src/builder/mod.rs union_prop_type/allows_undefined. label: string | null becomes required string because null keyword skipped like undefined. Preserve null in union or map to Any/optional and add test.

## Summary of Changes

Closed during run r8; fix verified in z4h4 fixes commits 9da3a3a/9bbeff2 and final review pass reviews/z4h4-type-ir-react-z4h4.md, merged main 1efe70d.
