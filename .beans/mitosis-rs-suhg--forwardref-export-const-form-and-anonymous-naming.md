---
# mitosis-rs-suhg
title: 'forwardRef: export const form and anonymous naming edges'
status: completed
type: task
priority: low
created_at: 2026-12-27T01:45:32Z
updated_at: 2026-12-27T01:56:16Z
---

Review finding P3 from use-ref-forward-sf31, crates/core/src/builder/mod.rs:292. export const Foo = forwardRef(...) fails no component function; anonymous export default forwardRef arrow gets name Context via CLI fallback. Support or document.

## Summary of Changes

Closed in lane use-ref-forward-sf31 (merged into main as af28cbf; verdict pass in reviews/sf31-use-ref-forward-sf31.md; gate 134 tests pass, clippy 0 warnings, 36/36 goldens identical; validity.sh only pre-existing media-query-dynamic svelte error). useRef and forwardRef IR/builder/codegen added across react/reactNative/rsc/taro/preact/svelte/vue/solid/lit/alpine/mitosis; Solid setter transform fixed; fixtures use-ref/forward-ref added. Unsupported targets remain tracked in mitosis-rs-1zzk.
