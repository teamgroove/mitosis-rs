---
# mitosis-rs-6xjf
title: 'Validate: target list has 16 entries missing alpine/liquid/mitosis/swift/template'
status: completed
type: task
priority: low
created_at: 2026-12-29T14:34:57Z
updated_at: 2026-12-29T14:49:07Z
---

Review finding P3 from kws4 docs-architecture-kws4, crates/validate/src/lib.rs TARGETS has 16 entries missing alpine, liquid, mitosis, swift, template relative to codegen::TARGETS 21; CLI/component also duplicate 21-entry lists. Consolidate on codegen::TARGETS or clarify architecture page wording.

## Summary of Changes

Closed during run r11: docs/validate follow-ups 15zu/ey5e/hy8e/6xjf landed in merge fe1f060 with verdict pass in reviews/15zu-docs-followups-15zu.md; architecture page kws4 merged 6402f77 with verdict pass in reviews/kws4-docs-architecture-kws4.md. Gate 7/7 green, docs build 14 pages, goldens unchanged; validate re-exports core TARGETS 21 entries; ARCHITECTURE/BUILD/dmayor docs corrected.
