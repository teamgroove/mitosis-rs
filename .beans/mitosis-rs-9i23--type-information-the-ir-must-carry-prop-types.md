---
# mitosis-rs-9i23
title: 'Type information: the IR must carry prop types'
status: in-progress
type: epic
priority: high
created_at: 2026-12-27T17:44:07Z
updated_at: 2026-12-27T17:45:30Z
---

A design system without types is not shippable: consumers expect completion and checking as
part of the product. Today mitosis-rs emits no TypeScript types for any target, and the reason
is not the code generators - the information is already gone when they run.

Measured 2026-12-27:
  - crates/core/src/ir.rs:42 declares `pub types: Option<Value>`. Nothing reads it, nothing
    writes it: a vestigial field from the original schema.
  - the builder touches `type_annotation` only to record spans, so annotations are stripped
    while re-emitting source. Prop types are never captured.

Two phases. Phase 1 proves the parser can see types at all, on one target. Phase 2 fans out.
The hard constraint for both: `--compat` output stays byte-identical, so types are emitted as
sidecar files or in a mode that compat never selects - never inline in a compat artifact.
