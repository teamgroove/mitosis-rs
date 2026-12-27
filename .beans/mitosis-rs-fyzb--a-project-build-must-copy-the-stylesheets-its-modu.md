---
# mitosis-rs-fyzb
title: a project build must copy the stylesheets its modules import
status: completed
type: task
priority: normal
created_at: 2026-12-27T15:24:22Z
updated_at: 2026-12-27T15:33:26Z
parent: mitosis-rs-lnon
---

A `.lite.tsx` may import a stylesheet (`import './card.css'`). The emitted module keeps that
import, but a project build copies no assets at all: `crates/build` contains no reference to
`.css` (measured: `grep -rn '\.css' crates/build/src crates/cli/src` is empty), so the output
directory contains a module importing a file that does not exist there. The consumer discovers
it at runtime, in the browser, as a 404.

## Scope

- `crates/build`: while transpiling a source file, collect the relative stylesheet imports and
  copy those files into the output directory next to the emitted module, preserving the relative
  path the import already uses.
- Deduplicate: two components importing `./styles/base.css` produce one copy.
- Leave absolute and package imports (`@scope/pkg/style.css`) alone — they belong to the
  consumer's bundler, not to us. Say so in the docs.
- Do not rewrite import specifiers; the emitted code is already correct, the file was missing.

## Acceptance

- A fixture project with a component importing a local `.css` builds into a directory where
  that stylesheet exists at the path the module imports.
- A second component importing the same stylesheet does not produce a duplicate.
- `docs/content/JSX-LITE.md` compatibility section loses the "imported CSS is not copied" limit.
- Gate green.

## Summary of Changes

Closed in lane project-css-fyzb (merged into main as d7f2ada; verdict pass in reviews/fyzb-project-css-fyzb.md; gate 223 tests pass, clippy 0 warnings, 36/36 goldens identical). crates/build/src/build.rs collects relative stylesheet imports of components (css/scss/sass/less/styl) and copies them per target tree at exact relative path emitted imports use, deduplicated per target/output path; absolute/package imports left alone; missing relative stylesheet aborts; import specifiers not rewritten. Fixture testdata/project-css and four tests in crates/build/tests/project_css.rs added; existing tests/goldens unchanged. Docs compatibility/import-CSS sections updated; P3 follow-ups f80d/v5wk tracked for non-Mitosis JS/TS css copy and query/fragment specifier resolution.
