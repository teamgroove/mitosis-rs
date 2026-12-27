---
# mitosis-rs-71le
title: 'JSX-Lite: close the last five partials'
status: completed
type: epic
priority: high
created_at: 2026-12-27T03:04:36Z
updated_at: 2026-12-27T03:48:55Z
---

The JSX-Lite reference now reads 15 supported, 5 partial, 0 missing. This epic closes the five
that are still partial, so the page can claim 20 supported. Each is one concrete, documented
hole in the compiler, not a wish: onUpdate without a dependency array, useDefaultProps outside
the component body, plain-text Slot fallback, Fragment in Angular and Vue compat, and class plus
className on a single element.

## Summary of Changes

Completed/closed during run r6 (JSX-Lite last five partials). Fragment translation across all 21 targets and keyed-fragment keys (including React Native) merged into main as b7ce5af after final review pass in reviews/d4eh-fragment-target-d4eh.md; gate on main green (219 tests, clippy 0 warnings, 36/36 goldens, wasm fingerprint OK, no local paths). Docs/content/JSX-LITE.md Fragment row supported with key limitations (Lit/Swift/html/css targets without keyed-loop concept); counts 20 supported, 0 partial, 0 missing.
