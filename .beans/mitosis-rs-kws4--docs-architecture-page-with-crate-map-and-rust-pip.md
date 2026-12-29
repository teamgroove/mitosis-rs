---
# mitosis-rs-kws4
title: 'Docs: architecture page with crate map and Rust pipeline'
status: in-progress
type: task
priority: normal
created_at: 2026-12-29T14:23:57Z
updated_at: 2026-12-29T14:24:31Z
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
