---
# mitosis-rs-opbi
title: 'modern mode: markup cleanups'
status: completed
type: task
priority: high
tags:
    - codegen
    - modern
created_at: 2026-12-25T16:08:46Z
updated_at: 2026-12-25T18:14:15Z
---

Repo: a mitosis-rs worktree (branch `feature/modern-markup`).
`mitosis-rs` compiles Mitosis `.lite.tsx` components to 21 targets. Every generator has two modes:
`--compat` reproduces the original Mitosis output byte for byte (that is what `scripts/gate.sh`
records and checks, 90/90), and the default "modern" mode drops the original's quirks.

YOUR FILE SET (only these):
- `crates/core/src/codegen/webcomponent.rs`
- `crates/core/src/codegen/html.rs`
- `crates/core/tests/modern_markup.rs` (new)

TASK — modern output still carries artifacts that mean nothing outside Builder.io:

1. **`data-el="…"` attributes in the web component generator.** The HTML generator already
   solved this: `html.rs` around line 398 returns `if self.modern { "data-bind" } else { "data-el" }`.
   The web component generator emits `data-el` unconditionally (sites around lines 983, 1012, 1017,
   1062, 1094). Make it follow the same rule — modern emits the same attribute name the HTML
   generator uses, compat keeps `data-el`.
2. **Placeholder comments inside `<template>`**, e.g. `<template data-el="div-1"><!-- state.count --></template>`
   (`html.rs` ~680/686, `webcomponent.rs` ~1012/1018). In modern mode the comment content is a
   runtime artifact and must not be emitted; the template element itself must stay (it carries the
   binding). Compat keeps the comments exactly as they are.
3. **`class="div"`** — an element-name class that the CSS namespace logic produces when no explicit
   namespace exists (`class="div"` on a `<div>`, `class="div-counter"` in Vue). It collides with
   real author classes. In modern mode do not emit that auto-generated class when there is no
   explicit `css-namespace`; never remove a class that came from the author or from `css={…}`.

HARD RULES
- `--compat` output must be **byte-identical** to before your change. That is the gate; if you
  change compat, the whole project's parity claim dies.
- Run, and paste the numbers in your answer:
  - `cargo test -p mitosis-rs-core`
  - `bash scripts/gate.sh` → must print `gate: green (90/90)`
  - `./target/debug/mitosis-rs -t webcomponent testdata/components/counter.lite.tsx` (rebuild first)
    → modern output must contain no `data-el`, no `<!--`, no `class="div"`
  - `./target/debug/mitosis-rs --compat -t webcomponent testdata/components/counter.lite.tsx`
    → must still contain `data-el` and `class="div"`
- Tests go in the new file `crates/core/tests/modern_markup.rs`: one modern assertion per item and
  one compat regression assertion per item, driven through `mitosis_rs_core::codegen::generate`
  (look at `crates/core/tests/builder_fehler.rs` for the call shape).
- Do not merge into `main`. Leave the branch; the orchestrator merges.
- Commit message in English. `git push -u github HEAD`.

If an item cannot be fixed without changing compat output, stop and report that instead of
weakening the assertion.

ANSWER ONLY WITH (no prose):
adapter: markup
modern-data-el: <yes|no>
modern-comments: <yes|no>
modern-class: <yes|no>
gate: <90/90 | other>
compat-unchanged: <yes|no>
head: <git rev-parse --short HEAD>
