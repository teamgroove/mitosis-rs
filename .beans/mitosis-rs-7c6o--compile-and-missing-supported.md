---
# mitosis-rs-7c6o
title: compile `createContext` and `*.context.lite.ts` (missing -> supported)
status: in-progress
type: feature
priority: normal
created_at: 2026-12-27T00:38:00Z
updated_at: 2026-12-27T01:03:42Z
parent: mitosis-rs-ks9p
---

`createContext` has no builder handling, and `is_component_path` accepts only `.lite.tsx` /
`.lite.jsx`, so a `.context.lite.ts` file is never compiled at all.

## Scope

- `crates/core/src/project.rs`: accept `.context.lite.ts` as a context module.
- `crates/core/src/builder/mod.rs`: parse the context object and register it for codegen.
- Codegen: emit each target's context primitive (React context, Vue inject/provide, Svelte context,
  Solid context).

## Acceptance

- A fixture project with a context file and one component consuming it builds for five targets.
- `docs/content/JSX-LITE.md` row `createContext` says *supported*.
- `scripts/check.sh` green.
