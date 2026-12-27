---
# mitosis-rs-hlpm
title: 'css: Angular misses @Input for dynamic-style-only prop'
status: completed
type: task
priority: high
created_at: 2026-12-27T01:52:13Z
updated_at: 2026-12-27T01:58:46Z
---

Review finding P1 from css-fixes-ips0, crates/core/src/codegen/angular.rs:1251-1262. collect_props runs before collect_css_node adds dynamic style binding and collect_props_from_node skips css binding, so media-query-dynamic emits [ngStyle] color: color without @Input() color. Fix ordering/collection and add assertion.

## Summary of Changes

Closed in lane css-fixes-ips0 (merged into main as 77a0ca7; verdict pass in reviews/ips0-css-fixes-ips0.md; gate 137 tests pass, clippy 0 warnings, 36/36 goldens identical). Nested dynamic media values preserved via class-scoped --<class>-dyn-N custom properties; merged dynamic class uses ?? '' guard; non-React/Solid style collectors route dynamic css to inline bindings/CSS strings (no duplicate classes); Angular collects style inputs (@Input color/cls); Alpine/Liquid recurse into child css; fixtures media-query/media-query-dynamic/media-query-nested asserted across all targets modern+compat incl Swift. Remaining limitations: Liquid omits dynamic bindings; Swift ignores CSS.
