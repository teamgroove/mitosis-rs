---
# mitosis-rs-g8md
title: 'Types: React .d.ts shadowed by emitted .tsx (strict tsc fails)'
status: completed
type: task
priority: high
created_at: 2026-12-27T18:03:22Z
updated_at: 2026-12-27T18:14:16Z
---

Review finding P1 from z4h4 type-ir-react-z4h4, crates/build/src/build.rs and React .d.ts emission. Emitted stem.tsx + stem.d.ts side-by-side: TS resolves .tsx before .d.ts so props untyped; exact npx typescript@5 tsc --noEmit --strict positive exits 2 TS7006 and wrong-prop usage 0 TS2322. Fix layout/emission so exact acceptance passes against emitted component and wrong usage yields TS2322, compat unchanged.

## Summary of Changes

Closed during run r8; fix verified in z4h4 fixes commits 9da3a3a/9bbeff2 and final review pass reviews/z4h4-type-ir-react-z4h4.md, merged main 1efe70d.
