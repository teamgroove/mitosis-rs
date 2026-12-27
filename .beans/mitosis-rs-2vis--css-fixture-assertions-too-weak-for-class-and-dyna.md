---
# mitosis-rs-2vis
title: 'css: fixture assertions too weak for class and dynamic style'
status: completed
type: task
priority: low
created_at: 2026-12-27T01:52:13Z
updated_at: 2026-12-27T01:58:46Z
---

Review finding P3 from css-fixes-ips0, crates/core/src/codegen/css.rs tests. Fixture coverage only checks absence of color: props.color and class= count <=1; assert inline style bindings/custom properties per target and required Angular @Input declarations so P1/P2 cannot regress.

## Summary of Changes

Closed in lane css-fixes-ips0 (merged into main as 77a0ca7; verdict pass in reviews/ips0-css-fixes-ips0.md; gate 137 tests pass, clippy 0 warnings, 36/36 goldens identical). Nested dynamic media values preserved via class-scoped --<class>-dyn-N custom properties; merged dynamic class uses ?? '' guard; non-React/Solid style collectors route dynamic css to inline bindings/CSS strings (no duplicate classes); Angular collects style inputs (@Input color/cls); Alpine/Liquid recurse into child css; fixtures media-query/media-query-dynamic/media-query-nested asserted across all targets modern+compat incl Swift. Remaining limitations: Liquid omits dynamic bindings; Swift ignores CSS.
