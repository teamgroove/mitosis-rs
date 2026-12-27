---
# mitosis-rs-qtk8
title: 'Phase 2: type emission for Vue, Svelte, Solid, Angular'
status: completed
type: task
priority: normal
created_at: 2026-12-27T17:44:07Z
updated_at: 2026-12-27T18:41:01Z
parent: mitosis-rs-9i23
---

Phase 2 of the type work: fan the type emission out beyond React.

## Scope

- **Vue**: `defineProps` typing plus a `.d.ts` for the component module.
- **Svelte**: `<script lang="ts">` prop annotations and a `.d.ts` beside the component.
- **Solid**: same shape as React (the emitter is shared).
- **Angular**: `@Input()` fields with types on the generated class.
- Every other target: no type artifact, and that is stated in the docs rather than emitted
  as an empty file.
- `docs/content/JSX-LITE.md` or the build page gains a table: which target emits which type
  artifact, and what stays `Any`.

## Limits to document, not to solve

Generics, conditional and mapped types, event-handler signatures, and polymorphic `as` props
remain `Any`. A consumer who needs them writes that target by hand.

## Acceptance

- For each of the five targets a component with typed props yields both output and a type
  artifact that a real toolchain accepts (`tsc --noEmit` for React/Solid, `vue-tsc` for Vue,
  `svelte-check` for Svelte, `ngc`/`tsc` for Angular) - run in CI, not claimed.
- The docs table exists and matches what the code does.
- Goldens byte-identical, `./scripts/check.sh` green.

## Summary of Changes

Closed in lane type-emission-phase2-qtk8 (merged into main as aa61873; verdict pass in reviews/qtk8-type-emission-phase2-qtk8.md; final 7-step gate green incl type checks). Vue standard emits script lang ts + defineProps/withDefaults + DefineComponent .d.ts; Svelte lang=ts typed export let + class .d.ts; Solid typed .tsx or .jsx+.d.ts; Angular typed @Input fields/@Output EventEmitter + class .d.ts; other targets no type artifact and explicit errors; docs JSX-LITE/BUILD table matches code and Any limits; scripts/check-types.sh runs real tsc/vue-tsc/svelte-check positive+negative for all five and release.yml runs it with exit77 visible warning; compat 1323/1323 byte-identical, goldens unchanged. Coordinator refreshed bundled wasm on main after merge.
