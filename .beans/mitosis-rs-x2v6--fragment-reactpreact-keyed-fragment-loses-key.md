---
# mitosis-rs-x2v6
title: 'Fragment: React/Preact keyed Fragment loses key'
status: completed
type: task
priority: normal
created_at: 2026-12-27T03:26:26Z
updated_at: 2026-12-27T03:48:55Z
---

Review finding P2 from d4eh fragment-target-d4eh, codegen/react.rs with_loop_key/render Fragment and preact inheritance. Fixture fragment-keyed emits <>{...} in React and unkeyed <Fragment> in Preact for mapped Fragment; keep key where target has concept and add tests.

## Summary of Changes

Completed/closed during run r6 (JSX-Lite last five partials). Fragment translation across all 21 targets and keyed-fragment keys (including React Native) merged into main as b7ce5af after final review pass in reviews/d4eh-fragment-target-d4eh.md; gate on main green (219 tests, clippy 0 warnings, 36/36 goldens, wasm fingerprint OK, no local paths). Docs/content/JSX-LITE.md Fragment row supported with key limitations (Lit/Swift/html/css targets without keyed-loop concept); counts 20 supported, 0 partial, 0 missing.
