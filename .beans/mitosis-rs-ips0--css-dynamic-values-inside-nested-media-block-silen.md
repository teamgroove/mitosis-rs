---
# mitosis-rs-ips0
title: 'css: dynamic values inside nested media block silently dropped'
status: in-progress
type: task
priority: low
created_at: 2026-12-27T01:19:59Z
updated_at: 2026-12-27T01:29:52Z
---

Review finding P3 for mitosis-rs-ulv4, crates/core/src/codegen/css.rs:261. parse_hoist_style discards _nested_dynamic so a dynamic declaration inside a media block disappears with no warning. Reject explicitly or document.
