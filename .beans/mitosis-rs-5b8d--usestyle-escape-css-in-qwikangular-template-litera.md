---
# mitosis-rs-5b8d
title: 'useStyle: escape CSS in Qwik/Angular template literals'
status: completed
type: task
priority: low
created_at: 2026-12-27T02:11:00Z
updated_at: 2026-12-27T02:26:43Z
---

Review finding P3 for mitosis-rs-sedv, crates/core/src/codegen/qwik.rs render_css and Angular styles array. A useStyle string containing backtick or interpolation sequence produces invalid JS in generated template literal; escape CSS like React or reject.

## Summary of Changes

Closed in lane use-style-fixes-5b8d (merged into main as 4c8f127; verdict pass in reviews/5b8d-use-style-fixes-5b8d.md; gate 164 tests pass, clippy 0 warnings, 36/36 goldens identical). Qwik render_css/STYLES and Angular styles array now escape useStyle CSS via shared escape_template_literal (backtick, interpolation sequence, backslash) with unit tests; scope only qwik.rs and angular.rs.
