---
# mitosis-rs-5b8d
title: 'useStyle: escape CSS in Qwik/Angular template literals'
status: in-progress
type: task
priority: low
created_at: 2026-12-27T02:11:00Z
updated_at: 2026-12-27T02:19:21Z
---

Review finding P3 for mitosis-rs-sedv, crates/core/src/codegen/qwik.rs render_css and Angular styles array. A useStyle string containing backtick or interpolation sequence produces invalid JS in generated template literal; escape CSS like React or reject.
