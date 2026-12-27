---
# mitosis-rs-sedv
title: '`useStyle` emits a stylesheet (missing -> supported)'
status: in-progress
type: feature
priority: normal
created_at: 2026-12-27T00:38:01Z
updated_at: 2026-12-27T01:59:03Z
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
