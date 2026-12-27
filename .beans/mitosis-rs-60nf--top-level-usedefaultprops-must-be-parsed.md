---
# mitosis-rs-60nf
title: top-level `useDefaultProps(...)` must be parsed
status: completed
type: task
priority: normal
created_at: 2026-12-27T03:04:39Z
updated_at: 2026-12-27T03:19:22Z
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

## Summary of Changes

Closed in lane default-props-60nf (merged into main as 74df8dd; verdict pass in reviews/60nf-default-props-60nf.md; gate 181 tests pass, clippy 0 warnings, 36/36 goldens identical, Python wasm fingerprint OK). Builder scans module-level useDefaultProps object literals and merges into defaultProps with body values winning; unit tests for body/top-level/both; fixture default-props-toplevel 21/21 targets green vs original; bundled wasm refreshed.
