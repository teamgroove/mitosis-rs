---
# mitosis-rs-thg8
title: 'useTarget: add character-class regex scanner test'
status: completed
type: task
priority: low
created_at: 2026-12-27T01:38:19Z
updated_at: 2026-12-27T01:48:37Z
---

Review finding P3 from use-target-fixes-g49n. New scanner test only covers escaped parens /a\)b/; add automated case for character class /[)]/ so skip_js_regex in_class handling cannot regress.

## Summary of Changes

Closed in lane use-target-fixes-g49n (merged into main as 0612218; verdict pass in reviews/g49n-use-target-fixes-g49n.md; gate 121 tests pass, clippy 0 warnings, 36/36 goldens identical). Scanner handles regex literals incl. escaped parens/character classes and comments; nested useTarget calls incl. template interpolations and standalone top-level statements are rejected with clear errors and tests.
