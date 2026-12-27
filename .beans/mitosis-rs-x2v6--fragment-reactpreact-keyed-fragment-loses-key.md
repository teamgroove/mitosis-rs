---
# mitosis-rs-x2v6
title: 'Fragment: React/Preact keyed Fragment loses key'
status: in-progress
type: task
priority: normal
created_at: 2026-12-27T03:26:26Z
updated_at: 2026-12-27T03:26:26Z
---

Review finding P2 from d4eh fragment-target-d4eh, codegen/react.rs with_loop_key/render Fragment and preact inheritance. Fixture fragment-keyed emits <>{...} in React and unkeyed <Fragment> in Preact for mapped Fragment; keep key where target has concept and add tests.
