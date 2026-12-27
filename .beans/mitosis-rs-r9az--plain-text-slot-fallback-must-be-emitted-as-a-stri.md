---
# mitosis-rs-r9az
title: plain-text `<Slot>` fallback must be emitted as a string
status: completed
type: task
priority: low
created_at: 2026-12-27T03:04:37Z
updated_at: 2026-12-27T03:33:32Z
parent: mitosis-rs-71le
---

`<Slot>` with an element fallback works; a plain-text fallback is emitted unquoted in React
(`{props.children || Default child}`, invalid JS), so a component with text fallback does not
compile in the most common target.

## Scope

- `crates/core/src/codegen/react.rs` (and any other target that concatenates a text fallback raw):
  emit a JS string literal.
- Fixture `slot-text-fallback`; keep `slot-fallback` and `slot-named` byte-identical.

## Acceptance

- The React output for a text fallback parses (the fixture runs through `node --check` or the
  existing syntax check).
- `docs/content/JSX-LITE.md`: `Slot` row moves to supported.
- Gate green.

## Summary of Changes

Closed in lane slot-text-r9az (merged into main as df5feab; verdict pass in reviews/r9az-slot-text-r9az.md; gate 176 tests pass, clippy 0 warnings, 36/36 goldens identical, validity checks clean). React-family render_slot_fallback emits plain-text Slot fallbacks as quoted/escaped JS string literals via serde_json; element fallback/named slots unchanged; fixture slot-text-fallback added and verified across targets; existing goldens byte-identical. Coordinator refreshed bundled wasm on main after merge.
