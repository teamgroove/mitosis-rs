---
# mitosis-rs-0r4n
title: Vue For key emitted on template instead of rendered child
status: completed
type: task
priority: low
created_at: 2026-12-27T01:02:44Z
updated_at: 2026-12-27T02:15:47Z
---

Review finding P3 from gaps-a lane, crates/core/src/codegen/vue.rs:993. Vue 3 generally expects :key on the rendered child element rather than <template>. This follows the existing Vue codegen pattern and is not a regression from the For-key change; consider fixing together with Fragment key portability.

## Summary of Changes

Closed in lane vue-for-key-0r4n (merged into main as aed50ef; verdict pass in reviews/0r4n-vue-for-key-0r4n.md; gate 139 tests pass, clippy 0 warnings, 36/36 goldens identical). Standard-mode Vue places explicit For and Fragment child keys on rendered child element (not template wrapper), template-literal keys preserved; compat mode and goldens byte-identical; unit tests added.
