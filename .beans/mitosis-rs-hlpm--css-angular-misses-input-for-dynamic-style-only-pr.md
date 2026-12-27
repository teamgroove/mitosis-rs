---
# mitosis-rs-hlpm
title: 'css: Angular misses @Input for dynamic-style-only prop'
status: in-progress
type: task
priority: high
created_at: 2026-12-27T01:52:13Z
updated_at: 2026-12-27T01:52:13Z
---

Review finding P1 from css-fixes-ips0, crates/core/src/codegen/angular.rs:1251-1262. collect_props runs before collect_css_node adds dynamic style binding and collect_props_from_node skips css binding, so media-query-dynamic emits [ngStyle] color: color without @Input() color. Fix ordering/collection and add assertion.
