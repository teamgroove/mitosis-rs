---
# mitosis-rs-zmj8
title: 'useStyle: add backslash escaping regression tests Qwik/Angular'
status: completed
type: task
priority: low
created_at: 2026-12-27T02:26:18Z
updated_at: 2026-12-27T02:38:20Z
---

Review finding P3 from use-style-fixes-5b8d, qwik.rs/angular.rs tests. Tests cover backtick and interpolation but not a literal backslash in useStyle; shared escape_template_literal backslash branch has no direct assertion in these targets. Add regression cases.

## Summary of Changes

Closed in lane style-backslash-zmj8 (merged into main as 68e255b; verdict pass in reviews/zmj8-style-backslash-zmj8.md; gate 168 tests pass, clippy 0 warnings, 36/36 goldens identical). Added backslash escaping regression tests in qwik.rs and angular.rs alongside backtick/interpolation; no escaping bug found.
