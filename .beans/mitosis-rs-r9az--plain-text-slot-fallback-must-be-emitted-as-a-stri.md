---
# mitosis-rs-r9az
title: plain-text `<Slot>` fallback must be emitted as a string
status: in-progress
type: task
priority: low
created_at: 2026-12-27T03:04:37Z
updated_at: 2026-12-27T03:05:35Z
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
