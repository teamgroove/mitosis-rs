---
# mitosis-rs-y1fk
title: '`<Show else={...}>` content into `meta.else` (partial -> supported)'
status: completed
type: feature
priority: high
created_at: 2026-12-27T00:38:07Z
updated_at: 2026-12-27T01:02:44Z
parent: mitosis-rs-ks9p
---

`<Show when={...} else={...}>` works for the `when` branch, but the `else` attribute is accepted
and then dropped: `build_conditional_show` creates an empty placeholder binding and never fills
`meta.else`, so every target renders nothing in the else branch.

## Scope

- `crates/core/src/builder/mod.rs`: read the `else` attribute expression as a child expression and
  store it in `meta.else`.
- Verify at least React, Vue, Svelte and Solid emit the fallback.

## Acceptance

- Fixture `show-else` compiles with the fallback present in the four targets above.
- `docs/content/JSX-LITE.md` row `Show` moves from *partial* to *supported*.
- `scripts/check.sh` green.

## Summary of Changes

Lane gaps-a / t29 merged into main in 33c5ccd. check.sh green on lane and main (96 tests passed, clippy 0 warnings, all 36 golden comparisons ok). For key is standard-mode only; --compat drops key in IR and output so existing goldens and testdata/components/list.lite.tsx stay byte-identical. Coordinator verified docs/content/JSX-LITE.md rows and counts (11 supported, 6 partial, 3 missing after useTarget merge).
