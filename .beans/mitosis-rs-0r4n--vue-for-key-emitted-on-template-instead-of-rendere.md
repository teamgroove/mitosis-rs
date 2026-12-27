---
# mitosis-rs-0r4n
title: Vue For key emitted on template instead of rendered child
status: in-progress
type: task
priority: low
created_at: 2026-12-27T01:02:44Z
updated_at: 2026-12-27T02:03:02Z
---

Review finding P3 from gaps-a lane, crates/core/src/codegen/vue.rs:993. Vue 3 generally expects :key on the rendered child element rather than <template>. This follows the existing Vue codegen pattern and is not a regression from the For-key change; consider fixing together with Fragment key portability.
