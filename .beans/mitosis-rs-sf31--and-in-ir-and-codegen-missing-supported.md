---
# mitosis-rs-sf31
title: '`useRef` and `forwardRef` in IR and codegen (missing -> supported)'
status: in-progress
type: feature
priority: normal
created_at: 2026-12-27T00:38:00Z
updated_at: 2026-12-27T01:27:51Z
parent: mitosis-rs-ks9p
---

`useRef` is accepted and dropped (`refs` stays empty, `ref={inputRef}` emits a dangling
identifier); `forwardRef` has no parser or IR representation at all.

## Scope

- `crates/core/src/ir.rs`: ref slots and a forwarded-ref flag on the component.
- `crates/core/src/builder/mod.rs`: collect `useRef` calls and `forwardRef(...)` wrappers.
- Codegen: each target's ref idiom (React `useRef`, Vue `ref`, Svelte `let`, Solid signal).

## Acceptance

- Fixture binding a ref to an input and reading `.current` / `.value` compiles per target.
- `docs/content/JSX-LITE.md` rows `useRef` and `forwardRef` say *supported*.
- `scripts/check.sh` green.
