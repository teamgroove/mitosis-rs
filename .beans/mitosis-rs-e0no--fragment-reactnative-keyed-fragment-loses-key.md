---
# mitosis-rs-e0no
title: 'Fragment: reactNative keyed Fragment loses key'
status: in-progress
type: task
priority: normal
created_at: 2026-12-27T03:44:17Z
updated_at: 2026-12-27T03:44:17Z
---

Review finding P2 from d4eh fragment-target-d4eh, crates/core/src/codegen/react_native.rs. Fragment branch wraps in fragment when key binding exists but emits unwrapped <> without key; fixture fragment-keyed React Native map loses key while normal mapped View retains key. Transfer key to rendered child or keyed React.Fragment and add test.
