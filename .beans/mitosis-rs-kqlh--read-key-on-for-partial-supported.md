---
# mitosis-rs-kqlh
title: read `key` on `<For>` (partial -> supported)
status: todo
type: feature
priority: high
created_at: 2026-12-27T00:38:07Z
updated_at: 2026-12-27T00:38:07Z
parent: mitosis-rs-ks9p
---

`build_for_children` explicitly skips a `key` attribute on `<For>` (`813-816`), so keyed lists
lose their key: React warns at runtime and Svelte cannot use keyed `each`.

## Scope

- `crates/core/src/builder/mod.rs`: parse `key` into the IR's for-node instead of skipping it.
- Emit `key={...}` in React/Solid, `(key)` in Svelte's keyed each, `:key` in Vue where the target
  supports it; skip silently where it does not.

## Acceptance

- Fixture `for-key` produces a keyed list in React and Svelte, and the React console warning about
  missing keys is gone on the examples page.
- `docs/content/JSX-LITE.md` row `For` moves from *partial* to *supported*.
- `scripts/check.sh` green.
