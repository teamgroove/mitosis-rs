---
# mitosis-rs-d4eh
title: '`<Fragment>` must be translated per target, not emitted literally'
status: completed
type: task
priority: normal
created_at: 2026-12-27T03:04:39Z
updated_at: 2026-12-27T03:48:55Z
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

## Summary of Changes

Completed/closed during run r6 (JSX-Lite last five partials). Fragment translation across all 21 targets and keyed-fragment keys (including React Native) merged into main as b7ce5af after final review pass in reviews/d4eh-fragment-target-d4eh.md; gate on main green (219 tests, clippy 0 warnings, 36/36 goldens, wasm fingerprint OK, no local paths). Docs/content/JSX-LITE.md Fragment row supported with key limitations (Lit/Swift/html/css targets without keyed-loop concept); counts 20 supported, 0 partial, 0 missing.
