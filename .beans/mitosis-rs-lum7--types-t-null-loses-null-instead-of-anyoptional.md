---
# mitosis-rs-lum7
title: 'Types: T | null loses null instead of Any/optional'
status: in-progress
type: task
priority: low
created_at: 2026-12-27T18:03:22Z
updated_at: 2026-12-27T18:03:22Z
---

Review finding P3 from z4h4 type-ir-react-z4h4, crates/core/src/builder/mod.rs union_prop_type/allows_undefined. label: string | null becomes required string because null keyword skipped like undefined. Preserve null in union or map to Any/optional and add test.
