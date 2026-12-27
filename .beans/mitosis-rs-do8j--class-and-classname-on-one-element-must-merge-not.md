---
# mitosis-rs-do8j
title: '`class` and `className` on one element must merge, not overwrite'
status: completed
type: task
priority: low
created_at: 2026-12-27T03:04:37Z
updated_at: 2026-12-27T03:44:17Z
parent: mitosis-rs-71le
---

`className` is normalised to `class`, but when an element carries both, the later one replaces
the earlier instead of joining them — a component with a static class plus a computed className
loses one of the two in every target.

## Scope

- `crates/core/src/builder/mod.rs` (`build_element`, ~988-993): read both attributes and join the
  values in source order, preserving whitespace semantics.
- Fixture `class-and-classname`; check React, Vue, Svelte and the CSS targets.

## Acceptance

- Both values appear in the emitted class attribute in all checked targets.
- `docs/content/JSX-LITE.md`: the `class`/`className` row moves to supported and the counts line
  says 20 supported, 0 partial, 0 missing.
- Gate green.

## Summary of Changes

Closed in lane class-merge-do8j (merged into main as 223de3e; verdict pass in reviews/do8j-class-merge-do8j.md; gate 199 tests pass, clippy 0 warnings, 36/36 goldens identical). build_element joins class and className in source order into one class entry/property or binding; null/undefined guard, static/dynamic combinations, whitespace and insertion order preserved; fixture class-and-classname added; function-valued class rejected clearly; existing goldens byte-identical. Coordinator refreshed bundled wasm on main after merge.
