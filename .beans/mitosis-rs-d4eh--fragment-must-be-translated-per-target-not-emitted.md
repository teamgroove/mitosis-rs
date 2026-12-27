---
# mitosis-rs-d4eh
title: '`<Fragment>` must be translated per target, not emitted literally'
status: in-progress
type: task
priority: normal
created_at: 2026-12-27T03:04:39Z
updated_at: 2026-12-27T03:05:35Z
parent: mitosis-rs-71le
---

`<Fragment>` lands in IR and React/Svelte/Solid handle it, but Angular emits a literal
`<Fragment>` tag (not an Angular construct) and Vue compat mode keeps the original key
expression. A keyed fragment is therefore not portable across all 21 targets.

## Scope

- `crates/core/src/codegen/angular.rs`: render the fragment's children in place (`<ng-container>`
  or bare children) instead of a `Fragment` element.
- `crates/core/src/codegen/vue.rs`: make the compat path emit a valid key expression like the
  standard path already does.
- Fixture `fragment-keyed`; assert Angular and Vue output contain no `Fragment` tag.

## Acceptance

- No target emits a literal `<Fragment>`; keyed fragments keep their key where the target has a
  concept for it.
- `docs/content/JSX-LITE.md`: `Fragment` row moves to supported.
- Gate green.
