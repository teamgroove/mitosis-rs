---
# mitosis-rs-60nf
title: top-level `useDefaultProps(...)` must be parsed
status: in-progress
type: task
priority: normal
created_at: 2026-12-27T03:04:39Z
updated_at: 2026-12-27T03:05:35Z
parent: mitosis-rs-71le
---

`collect_default_props` reads an object literal *inside the component body*. The documented
Mitosis form calls `useDefaultProps({...})` at module level, outside the component; that call is
silently dropped, so defaults vanish for every consumer of the component.

## Scope

- `crates/core/src/builder/mod.rs`: also scan module-level statements for `useDefaultProps(...)`
  and merge those into the same IR field as the body form (body wins on conflict).
- Fixture `default-props-toplevel`; compare against the original.

## Acceptance

- Both call sites produce identical default merging in all targets.
- `docs/content/JSX-LITE.md`: `useDefaultProps` row moves to supported.
- Gate green.
