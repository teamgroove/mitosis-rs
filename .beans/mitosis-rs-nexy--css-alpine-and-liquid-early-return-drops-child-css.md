---
# mitosis-rs-nexy
title: 'css: Alpine and Liquid early return drops child css'
status: completed
type: task
priority: normal
created_at: 2026-12-27T01:52:13Z
updated_at: 2026-12-27T01:58:46Z
---

Review finding P2 from css-fixes-ips0, crates/core/src/codegen/alpine.rs:159 and liquid.rs:116. collect_css_node returns immediately for a css node so descendants are never visited; inner span dynamic css is lost. Remove early return and recurse; add tests.

## Summary of Changes

Closed in lane css-fixes-ips0 (merged into main as 77a0ca7; verdict pass in reviews/ips0-css-fixes-ips0.md; gate 137 tests pass, clippy 0 warnings, 36/36 goldens identical). Nested dynamic media values preserved via class-scoped --<class>-dyn-N custom properties; merged dynamic class uses ?? '' guard; non-React/Solid style collectors route dynamic css to inline bindings/CSS strings (no duplicate classes); Angular collects style inputs (@Input color/cls); Alpine/Liquid recurse into child css; fixtures media-query/media-query-dynamic/media-query-nested asserted across all targets modern+compat incl Swift. Remaining limitations: Liquid omits dynamic bindings; Swift ignores CSS.
