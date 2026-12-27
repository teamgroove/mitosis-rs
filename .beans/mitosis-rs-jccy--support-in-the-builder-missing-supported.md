---
# mitosis-rs-jccy
title: support `onInit` in the builder (missing -> supported)
status: completed
type: feature
priority: high
created_at: 2026-12-27T00:38:00Z
updated_at: 2026-12-27T01:02:44Z
parent: mitosis-rs-ks9p
---

`onInit` is parsed as a hook call and then silently dropped: `collect_hooks` handles only
`onMount`, `onUpdate` and `onUnMount`. The docs table lists it as *missing* (accepted but dropped),
which is the dangerous class - the code compiles and the initialisation never runs.

## Scope

- `crates/core/src/builder/mod.rs`: treat `onInit(...)` like `onMount(...)` (same IR slot), or add a
  distinct `onInit` field if a target needs it emitted differently.
- Confirm every target that emits `onMount` also emits `onInit` output.

## Acceptance

- A fixture with `onInit(() => { ... })` produces the initialisation in React, Vue, Svelte, Solid,
  Angular output.
- `docs/content/JSX-LITE.md` row `onInit` says *supported* with the code reference.
- `scripts/check.sh` green (test, clippy, goldens).

## Summary of Changes

Lane gaps-a / t29 merged into main in 33c5ccd. check.sh green on lane and main (96 tests passed, clippy 0 warnings, all 36 golden comparisons ok). For key is standard-mode only; --compat drops key in IR and output so existing goldens and testdata/components/list.lite.tsx stay byte-identical. Coordinator verified docs/content/JSX-LITE.md rows and counts (11 supported, 6 partial, 3 missing after useTarget merge).
