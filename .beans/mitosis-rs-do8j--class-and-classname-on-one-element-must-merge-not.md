---
# mitosis-rs-do8j
title: '`class` and `className` on one element must merge, not overwrite'
status: in-progress
type: task
priority: low
created_at: 2026-12-27T03:04:37Z
updated_at: 2026-12-27T03:19:54Z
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
