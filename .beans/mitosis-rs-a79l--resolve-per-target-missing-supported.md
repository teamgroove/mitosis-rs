---
# mitosis-rs-a79l
title: resolve `useTarget` per target (missing -> supported)
status: completed
type: feature
priority: normal
created_at: 2026-12-27T00:38:00Z
updated_at: 2026-12-27T00:59:08Z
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

## Summary of Changes

Implemented useTarget per-target resolution. Builder scans useTarget calls into IR targetBlocks (crates/core/src/builder/mod.rs, crates/core/src/ir.rs); codegen resolves the emitting target's branch with default fallback in resolve_target_blocks (crates/core/src/codegen/mod.rs) for all 21 targets. Added testdata/challenges/use-target.lite.tsx and unit tests; check.sh green, existing goldens byte-identical. Coordinator updated docs/content/JSX-LITE.md row useTarget and counts after merge 77e783e.
