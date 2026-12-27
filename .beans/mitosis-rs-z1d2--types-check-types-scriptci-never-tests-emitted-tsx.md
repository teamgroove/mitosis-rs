---
# mitosis-rs-z1d2
title: 'Types: check-types script/CI never tests emitted .tsx and loose TS2322'
status: in-progress
type: task
priority: normal
created_at: 2026-12-27T18:03:22Z
updated_at: 2026-12-27T18:03:22Z
---

Review finding P2 from z4h4 type-ir-react-z4h4, scripts/check-types.sh and .github/workflows/release.yml. Script uses CLI .jsx with allowJs and types:[], never covers build options.<target>.typescript emitted .tsx; wrong usage asserts any TS error not TS2322. Extend script/CI to build typed .tsx fixture, run exact npx tsc --strict, assert positive 0 and negative TS2322; keep exit 77 BLOCKED warning.
