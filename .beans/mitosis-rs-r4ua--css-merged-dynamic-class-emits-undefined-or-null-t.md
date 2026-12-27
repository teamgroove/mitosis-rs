---
# mitosis-rs-r4ua
title: 'css: merged dynamic class emits undefined or null token'
status: in-progress
type: task
priority: low
created_at: 2026-12-27T01:19:59Z
updated_at: 2026-12-27T01:29:52Z
---

Review finding P3 for mitosis-rs-ulv4, crates/core/src/codegen/css.rs:365-373. Merged dynamic class uses string concatenation, so class={props.cls} with undefined/null yields literal undefined/null class token. Guard the optional class value.
