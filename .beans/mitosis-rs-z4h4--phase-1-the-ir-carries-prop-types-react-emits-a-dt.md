---
# mitosis-rs-z4h4
title: 'Phase 1: the IR carries prop types, React emits a .d.ts'
status: in-progress
type: task
priority: high
created_at: 2026-12-27T17:44:07Z
updated_at: 2026-12-27T17:45:30Z
parent: mitosis-rs-9i23
---

Phase 1 of the type work: make the IR carry prop types, and prove it by emitting a `.d.ts`
for the React target.

## Why one target

The risk is not the emitter, it is the parser: if annotations are stripped before the IR is
built, no amount of codegen fixes it. React is the cheapest place to prove the information
survives the trip, and the target where a sidecar `.d.ts` is trivially checkable with `tsc`.

## Scope

1. **Parser** (`crates/core/src/builder/mod.rs`): capture the public prop surface - TS
   annotations on the props parameter (`props: { title: string; count?: number }`) and
   `useMetadata({ props })`. Not internal state, not locals.
2. **IR** (`crates/core/src/ir.rs`): replace the unused `types: Option<Value>` with a typed
   representation, or fill it with a documented shape. Deliberately small:
   `String | Number | Boolean | Function | Node | Array(Box<PropType>) | Object |
   Literal(Vec<String>) | Ref | Any`. `Any` is the honest fallback, not a failure.
3. **Shared emitter** (new module, e.g. `crates/core/src/codegen/types.rs`): `PropType` to
   TypeScript syntax in one place.
4. **React sidecar**: when types are requested, write `<name>.d.ts` next to the component
   declaring the props interface and the component's signature.

## Non-negotiable

`--compat` bytes do not change. Types are a separate artifact or a separate mode; a compat
artifact must stay byte-identical to the original, whose output contains no types either.

## Acceptance

- Three real components with typed props produce a `.d.ts` that passes `tsc --noEmit` against
  the emitted `.tsx`.
- A component with untyped props yields `any` and says so in the generated file's header
  comment, rather than inventing a type.
- Goldens byte-identical; `--compat` output unchanged (prove it by diffing a compat artifact
  before and after).
- `./scripts/check.sh` green.
