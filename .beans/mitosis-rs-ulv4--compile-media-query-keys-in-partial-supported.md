---
# mitosis-rs-ulv4
title: compile media-query keys in `css` (partial -> supported)
status: in-progress
type: feature
priority: normal
created_at: 2026-12-27T00:38:00Z
updated_at: 2026-12-27T00:43:08Z
parent: mitosis-rs-ks9p
---

A `css={{ '@media (max-width: 500px)': {...} }}` block is not compiled: React leaves the raw key
in its `style` object and CSS targets emit mangled rules such as `media-max-width: 500px)': {`.

## Scope

- `crates/core/src/codegen/` style emission per target: emit a real `@media` block for CSS targets,
  and for React either hoist to a class or emit the media rule through the target's idiom.
- Start with React, Vue, Svelte, Solid and the `html`/CSS targets; note any target that cannot
  express it.

## Acceptance

- Fixture with a media query produces valid CSS/JS per target (checked by eye and by the golden
  comparison where a golden exists).
- `docs/content/JSX-LITE.md` row `css` moves from *partial* to *supported* (or names the one target
  that still cannot).
- `scripts/check.sh` green.
