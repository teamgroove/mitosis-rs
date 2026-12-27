---
# mitosis-rs-thg8
title: 'useTarget: add character-class regex scanner test'
status: in-progress
type: task
priority: low
created_at: 2026-12-27T01:38:19Z
updated_at: 2026-12-27T01:38:19Z
---

Review finding P3 from use-target-fixes-g49n. New scanner test only covers escaped parens /a\)b/; add automated case for character class /[)]/ so skip_js_regex in_class handling cannot regress.
