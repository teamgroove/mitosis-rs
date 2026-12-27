---
# mitosis-rs-sf31
title: '`useRef` and `forwardRef` in IR and codegen (missing -> supported)'
status: completed
type: feature
priority: normal
created_at: 2026-12-27T00:38:00Z
updated_at: 2026-12-27T01:56:16Z
parent: mitosis-rs-ks9p
---

`useRef` is accepted and dropped (`refs` stays empty, `ref={inputRef}` emits a dangling
identifier); `forwardRef` has no parser or IR representation at all.

## Scope

- `crates/core/src/ir.rs`: ref slots and a forwarded-ref flag on the component.
- `crates/core/src/builder/mod.rs`: collect `useRef` calls and `forwardRef(...)` wrappers.
- Codegen: each target's ref idiom (React `useRef`, Vue `ref`, Svelte `let`, Solid signal).

## Acceptance

- Fixture binding a ref to an input and reading `.current` / `.value` compiles per target.
- `docs/content/JSX-LITE.md` rows `useRef` and `forwardRef` say *supported*.
- `scripts/check.sh` green.

## Summary of Changes

Closed in lane use-ref-forward-sf31 (merged into main as af28cbf; verdict pass in reviews/sf31-use-ref-forward-sf31.md; gate 134 tests pass, clippy 0 warnings, 36/36 goldens identical; validity.sh only pre-existing media-query-dynamic svelte error). useRef and forwardRef IR/builder/codegen added across react/reactNative/rsc/taro/preact/svelte/vue/solid/lit/alpine/mitosis; Solid setter transform fixed; fixtures use-ref/forward-ref added. Unsupported targets remain tracked in mitosis-rs-1zzk.
