---
# mitosis-rs-e0no
title: 'Fragment: reactNative keyed Fragment loses key'
status: completed
type: task
priority: normal
created_at: 2026-12-27T03:44:17Z
updated_at: 2026-12-27T03:48:55Z
---

Review finding P2 from d4eh fragment-target-d4eh, crates/core/src/codegen/react_native.rs. Fragment branch wraps in fragment when key binding exists but emits unwrapped <> without key; fixture fragment-keyed React Native map loses key while normal mapped View retains key. Transfer key to rendered child or keyed React.Fragment and add test.

## Summary of Changes

Completed/closed during run r6 (JSX-Lite last five partials). Fragment translation across all 21 targets and keyed-fragment keys (including React Native) merged into main as b7ce5af after final review pass in reviews/d4eh-fragment-target-d4eh.md; gate on main green (219 tests, clippy 0 warnings, 36/36 goldens, wasm fingerprint OK, no local paths). Docs/content/JSX-LITE.md Fragment row supported with key limitations (Lit/Swift/html/css targets without keyed-loop concept); counts 20 supported, 0 partial, 0 missing.
