---
# mitosis-rs-zmj8
title: 'useStyle: add backslash escaping regression tests Qwik/Angular'
status: in-progress
type: task
priority: low
created_at: 2026-12-27T02:26:18Z
updated_at: 2026-12-27T02:30:27Z
---

Review finding P3 from use-style-fixes-5b8d, qwik.rs/angular.rs tests. Tests cover backtick and interpolation but not a literal backslash in useStyle; shared escape_template_literal backslash branch has no direct assertion in these targets. Add regression cases.
