---
# mitosis-rs-a79l
title: resolve `useTarget` per target (missing -> supported)
status: in-progress
type: feature
priority: normal
created_at: 2026-12-27T00:38:00Z
updated_at: 2026-12-27T00:43:08Z
parent: mitosis-rs-ks9p
---

`useTarget` is carried verbatim into the output with no import and never evaluated per target, so
a target-specific branch reaches every target as dead code.

## Scope

- `crates/core/src/builder/mod.rs`: parse `useTarget({ react: ..., vue: ... })` into the IR.
- `crates/core/src/codegen/`: pick the branch for the emitting target, fall back to `default`.

## Acceptance

- Fixture with three `useTarget` branches compiles to the right branch in each target.
- `docs/content/JSX-LITE.md` row `useTarget` says *supported*.
- `scripts/check.sh` green.
