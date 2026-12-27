---
# mitosis-rs-w8ib
title: useRef fixture emits invalid Solid assignment syntax
status: completed
type: task
priority: normal
created_at: 2026-12-27T01:45:32Z
updated_at: 2026-12-27T01:56:16Z
---

Review finding P2 from use-ref-forward-sf31, testdata/challenges/use-ref.lite.tsx and crates/core/src/codegen/solid.rs. Solid output has onInput={(event) => (label() = event.target.value)}, fails scripts/validity.sh Cannot assign to this expression. Fix Solid assignment transform or fixture handler so fixture compiles validly.

## Summary of Changes

Closed in lane use-ref-forward-sf31 (merged into main as af28cbf; verdict pass in reviews/sf31-use-ref-forward-sf31.md; gate 134 tests pass, clippy 0 warnings, 36/36 goldens identical; validity.sh only pre-existing media-query-dynamic svelte error). useRef and forwardRef IR/builder/codegen added across react/reactNative/rsc/taro/preact/svelte/vue/solid/lit/alpine/mitosis; Solid setter transform fixed; fixtures use-ref/forward-ref added. Unsupported targets remain tracked in mitosis-rs-1zzk.
