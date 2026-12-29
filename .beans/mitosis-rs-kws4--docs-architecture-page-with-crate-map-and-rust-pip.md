---
# mitosis-rs-kws4
title: 'Docs: architecture page with crate map and Rust pipeline'
status: completed
type: task
priority: normal
created_at: 2026-12-29T14:23:57Z
updated_at: 2026-12-29T14:49:07Z
---

## Goal

Add an architecture page to the docs site: how the codebase is organised (crates, dependencies) and
how the pipeline works *inside Rust* — from input to emitted code.

## Why

René asked for an explanation plus a structure diagram. The docs currently explain what the tool does
(BUILD, ADAPTERS, COMPAT, JSX-LITE) but nowhere how the code is put together — so every reader (human
or agent) reconstructs it from the tree.

## Constraints

- One new page `docs/content/ARCHITECTURE.md`, Guide group, placed before BUILD (renumber the Guide
  orders; document the shift in the report).
- Every crate, module, type and file path named in the page must be verified in this session against
  the repository — no invented modules, no "probably in core".
- Diagrams as ASCII box diagrams in fenced code blocks: the site has no Mermaid and no diagram
  pipeline, and a hand-made PNG that does not match the code is worse than none.
- Numbers (crate count, test count, lines) only if measured by a command in this session.
- The docs build must still pass (`npm run build` in `docs/`).

## Summary of Changes

Closed in lane docs-architecture-kws4 (merged into main as 6402f77; verdict pass in reviews/kws4-docs-architecture-kws4.md; gate 7/7 green and docs build exit 0 14 pages). Added docs/content/ARCHITECTURE.md (Guide order 1) with verified crate map from Cargo.toml, Rust pipeline, ASCII structure+dataflow diagrams, Where do I change X table, non-goals; renumbered Guide orders BUILD 2, ADAPTERS 3, ADAPTER-TESTS 4, COMPAT 5; docs build artifacts ignored/clean; P3 follow-ups tracked 15zu/6xjf/ey5e/hy8e.

## Summary of Changes

Closed during run r11: docs/validate follow-ups 15zu/ey5e/hy8e/6xjf landed in merge fe1f060 with verdict pass in reviews/15zu-docs-followups-15zu.md; architecture page kws4 merged 6402f77 with verdict pass in reviews/kws4-docs-architecture-kws4.md. Gate 7/7 green, docs build 14 pages, goldens unchanged; validate re-exports core TARGETS 21 entries; ARCHITECTURE/BUILD/dmayor docs corrected.
