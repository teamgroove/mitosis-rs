---
# mitosis-rs-8r7i
title: populate `meta` from `useMetadata` (missing -> supported)
status: completed
type: feature
priority: high
created_at: 2026-12-27T00:38:00Z
updated_at: 2026-12-27T01:02:44Z
parent: mitosis-rs-ks9p
---

`useMetadata` calls vanish: Lit and RSC codegen read `meta.useMetadata` (`codegen/lit.rs`,
`codegen/rsc.rs`), but nothing in the builder ever writes it, so `meta` stays empty.

## Scope

- `crates/core/src/builder/mod.rs`: parse `useMetadata({...})` and store the object into the IR's
  `meta` map.
- Check the shape against what `codegen/lit.rs` and `codegen/rsc.rs` expect.

## Acceptance

- A fixture with `useMetadata({ qwik: { ... } })` round-trips into the IR and shows up in the Lit
  and RSC output path that reads it.
- `docs/content/JSX-LITE.md` row `useMetadata` says *supported*.
- `scripts/check.sh` green.

## Summary of Changes

Lane gaps-a / t29 merged into main in 33c5ccd. check.sh green on lane and main (96 tests passed, clippy 0 warnings, all 36 golden comparisons ok). For key is standard-mode only; --compat drops key in IR and output so existing goldens and testdata/components/list.lite.tsx stay byte-identical. Coordinator verified docs/content/JSX-LITE.md rows and counts (11 supported, 6 partial, 3 missing after useTarget merge).
