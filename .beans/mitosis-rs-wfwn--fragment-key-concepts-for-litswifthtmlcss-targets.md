---
# mitosis-rs-wfwn
title: 'Fragment: key concepts for Lit/Swift/html/css targets without loop key'
status: completed
type: task
priority: low
created_at: 2026-12-27T03:44:17Z
updated_at: 2026-12-27T03:48:55Z
---

Review finding P3 from d4eh fragment-target-d4eh. Lit emits no loop key and has IR gap comment; Swift uses ForEach id: \.self and ignores fragment key; html/customElement/webcomponent/liquid/template have no keyed-loop concept. Track/document per-target key limitations after Fragment row supported.

## Summary of Changes

Completed/closed during run r6 (JSX-Lite last five partials). Fragment translation across all 21 targets and keyed-fragment keys (including React Native) merged into main as b7ce5af after final review pass in reviews/d4eh-fragment-target-d4eh.md; gate on main green (219 tests, clippy 0 warnings, 36/36 goldens, wasm fingerprint OK, no local paths). Docs/content/JSX-LITE.md Fragment row supported with key limitations (Lit/Swift/html/css targets without keyed-loop concept); counts 20 supported, 0 partial, 0 missing.
