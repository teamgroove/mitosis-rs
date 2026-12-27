---
# mitosis-rs-av5k
title: '`onUpdate` without a dependency array must not be dropped'
status: in-progress
type: task
priority: normal
created_at: 2026-12-27T03:04:39Z
updated_at: 2026-12-27T03:05:35Z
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
