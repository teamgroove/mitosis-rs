---
# mitosis-rs-sedv
title: '`useStyle` emits a stylesheet (missing -> supported)'
status: completed
type: feature
priority: normal
created_at: 2026-12-27T00:38:01Z
updated_at: 2026-12-27T02:11:01Z
parent: mitosis-rs-ks9p
---

`useStyle` calls vanish: no builder handling and no emitted stylesheet, so styled components
render unstyled (only Qwik's internal `useStylesScoped$` exists).

## Scope

- `crates/core/src/builder/mod.rs`: parse `useStyle` blocks into the IR.
- Codegen: per target, emit the style block and attach the class/hash the target expects.

## Acceptance

- Fixture with `useStyle` renders styled output in React, Vue and Svelte at minimum.
- `docs/content/JSX-LITE.md` row `useStyle` says *supported*.
- `scripts/check.sh` green.

## Summary of Changes

Closed in lane use-style-sedv (merged into main as d14a780; verdict pass in reviews/sedv-use-style-sedv.md; gate 140 tests pass, clippy 0 warnings, 36/36 goldens identical). Builder parses useStyle into IR style; codegen emits stylesheets for react/solid/preact/rsc/taro (style tag), vue (scoped style), svelte/html (style block), qwik (useStylesScoped), angular styles array, stencil styles, webcomponent/customElement shadow style; fixture use-style added. Remaining limits: RN/Swift no stylesheet model; Lit/Alpine/Liquid/Marko/template/mitosis passthrough not wired; P3 follow-ups created.
