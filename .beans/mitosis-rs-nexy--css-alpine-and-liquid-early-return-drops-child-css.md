---
# mitosis-rs-nexy
title: 'css: Alpine and Liquid early return drops child css'
status: in-progress
type: task
priority: normal
created_at: 2026-12-27T01:52:13Z
updated_at: 2026-12-27T01:52:13Z
---

Review finding P2 from css-fixes-ips0, crates/core/src/codegen/alpine.rs:159 and liquid.rs:116. collect_css_node returns immediately for a css node so descendants are never visited; inner span dynamic css is lost. Remove early return and recurse; add tests.
