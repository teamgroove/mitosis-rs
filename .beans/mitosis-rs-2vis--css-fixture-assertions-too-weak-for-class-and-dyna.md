---
# mitosis-rs-2vis
title: 'css: fixture assertions too weak for class and dynamic style'
status: in-progress
type: task
priority: low
created_at: 2026-12-27T01:52:13Z
updated_at: 2026-12-27T01:52:13Z
---

Review finding P3 from css-fixes-ips0, crates/core/src/codegen/css.rs tests. Fixture coverage only checks absence of color: props.color and class= count <=1; assert inline style bindings/custom properties per target and required Angular @Input declarations so P1/P2 cannot regress.
