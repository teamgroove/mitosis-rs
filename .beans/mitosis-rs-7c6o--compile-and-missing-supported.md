---
# mitosis-rs-7c6o
title: compile `createContext` and `*.context.lite.ts` (missing -> supported)
status: completed
type: feature
priority: normal
created_at: 2026-12-27T00:38:00Z
updated_at: 2026-12-27T01:27:42Z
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

## Summary of Changes

Lane create-context-7c6o merged into main as e240fa9 after first review fail (reviews/7c6o-create-context-7c6o.md): fix commit 9891535 emits valid .js context modules for react/solid/vue/svelte/html, rewrites consumer context imports, strips TS annotations and preserves apostrophe strings via oxc; HTML consumer declares theme. Re-review verdict pass in reviews/7c6o-create-context-7c6o.md (gate on lane and main: 112 tests passed, clippy 0 warnings, 36/36 goldens identical). Fixture testdata/project-context/ builds for five targets. Follow-up P3 beans z49h/cc73 created; docs row createContext updated on main (13 supported, 5 partial, 2 missing).
