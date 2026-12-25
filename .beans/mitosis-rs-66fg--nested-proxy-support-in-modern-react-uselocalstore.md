---
# mitosis-rs-66fg
title: Nested proxy support in modern React useLocalStore
status: completed
type: bug
priority: normal
created_at: 2026-12-25T16:17:28Z
updated_at: 2026-12-25T16:34:20Z
---

modern useLocalStore only proxies top-level state; nested state.user.name mutations never rerender. Add recursive lazy proxies sharing rerender and identity cache.

## Summary of Changes
- Recursively wrap nested plain objects/arrays in modern React useLocalStore via a shared WeakMap cache/WeakSet proxy guard and closure over rerender.
- Deep set on any level rerenders; state.user identity stable across accesses.
- Added tests for recursive helper/cache, getter+nested state output, and compat useLocalProxy unchanged.
