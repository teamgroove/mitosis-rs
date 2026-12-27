---
# mitosis-rs-av5k
title: '`onUpdate` without a dependency array must not be dropped'
status: completed
type: task
priority: normal
created_at: 2026-12-27T03:04:39Z
updated_at: 2026-12-27T03:26:04Z
parent: mitosis-rs-71le
---

`collect_hooks` parses a non-empty dependency array into `{code, deps, depsArray}`, but the
guard `!deps_array.is_empty()` throws away the two forms that mean "every update":
`onUpdate(() => {...})` and `onUpdate(() => {...}, [])`. The hook then never runs in any target.

## Scope

- `crates/core/src/builder/mod.rs`: distinguish absent array (run on every update) from an empty
  array (React semantics: run on every update, no deps) instead of rejecting both.
- Per target: React `useEffect(code)` without a deps argument; Vue `onUpdated`; Svelte
  `$effect`/`afterUpdate` as the target idiom offers; Solid `createEffect`.
- Add a challenge fixture `hook-onupdate-all` next to `hook-onupdate` and compare against the
  original where the original supports it.

## Acceptance

- Fixture compiles and the effect appears in React, Vue, Solid and Svelte output.
- `docs/content/JSX-LITE.md`: the `onUpdate` row moves from partial to supported, with the two
  forms named.
- Gate green, goldens untouched.

## Summary of Changes

Closed in lane hook-onupdate-av5k (merged into main as 98527d4; verdict pass in reviews/av5k-hook-onupdate-av5k.md; gate 181 tests pass, clippy 0 warnings, 36/36 goldens identical). collect_hooks keeps absent deps and empty [] distinct in IR instead of dropping; React useEffect no deps arg, Vue updated() aggregate, Solid createEffect, Svelte afterUpdate; non-empty deps preserved; fixture hook-onupdate-all added. Coordinator refreshed bundled wasm on main after merge.
