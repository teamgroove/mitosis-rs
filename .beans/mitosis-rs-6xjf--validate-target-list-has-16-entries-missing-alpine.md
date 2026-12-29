---
# mitosis-rs-6xjf
title: 'Validate: target list has 16 entries missing alpine/liquid/mitosis/swift/template'
status: in-progress
type: task
priority: low
created_at: 2026-12-29T14:34:57Z
updated_at: 2026-12-29T14:36:55Z
---

Review finding P3 from kws4 docs-architecture-kws4, crates/validate/src/lib.rs TARGETS has 16 entries missing alpine, liquid, mitosis, swift, template relative to codegen::TARGETS 21; CLI/component also duplicate 21-entry lists. Consolidate on codegen::TARGETS or clarify architecture page wording.
