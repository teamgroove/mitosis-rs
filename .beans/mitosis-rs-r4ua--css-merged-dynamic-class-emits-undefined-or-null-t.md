---
# mitosis-rs-r4ua
title: 'css: merged dynamic class emits undefined or null token'
status: completed
type: task
priority: low
created_at: 2026-12-27T01:19:59Z
updated_at: 2026-12-27T01:58:46Z
---

Review finding P3 for mitosis-rs-ulv4, crates/core/src/codegen/css.rs:365-373. Merged dynamic class uses string concatenation, so class={props.cls} with undefined/null yields literal undefined/null class token. Guard the optional class value.

## Summary of Changes

Closed in lane css-fixes-ips0 (merged into main as 77a0ca7; verdict pass in reviews/ips0-css-fixes-ips0.md; gate 137 tests pass, clippy 0 warnings, 36/36 goldens identical). Nested dynamic media values preserved via class-scoped --<class>-dyn-N custom properties; merged dynamic class uses ?? '' guard; non-React/Solid style collectors route dynamic css to inline bindings/CSS strings (no duplicate classes); Angular collects style inputs (@Input color/cls); Alpine/Liquid recurse into child css; fixtures media-query/media-query-dynamic/media-query-nested asserted across all targets modern+compat incl Swift. Remaining limitations: Liquid omits dynamic bindings; Swift ignores CSS.
