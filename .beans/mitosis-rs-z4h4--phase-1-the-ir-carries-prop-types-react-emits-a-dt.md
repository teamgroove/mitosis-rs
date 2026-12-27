---
# mitosis-rs-z4h4
title: 'Phase 1: the IR carries prop types, React emits a .d.ts'
status: completed
type: task
priority: high
created_at: 2026-12-27T17:44:07Z
updated_at: 2026-12-27T18:14:16Z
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

## Summary of Changes

Closed in lane type-ir-react-z4h4 (merged into main as 1efe70d; final verdict pass in reviews/z4h4-type-ir-react-z4h4.md; gate 253 tests pass, clippy 0 warnings, 36/36 goldens identical). Parser proven on three typed fixtures plus untyped fallback; IR types replaced with typed Types/PropType (Any fallback, serde omitted when absent); shared codegen/types.rs emitter; CLI --emit-types and build types config; React typed .tsx carries shared interface or .jsx gets .d.ts sidecar; untyped any header; strict npx typescript@5 tsc positive 0/negative TS2322 in both layouts; scripts/check-types.sh + release.yml CI step with exit 77 BLOCKED warning; T|null->Any; global types unsupported target errors; compat bytes and goldens unchanged. Coordinator refreshed bundled wasm on main.
