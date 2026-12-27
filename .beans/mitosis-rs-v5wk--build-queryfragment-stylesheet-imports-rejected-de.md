---
# mitosis-rs-v5wk
title: 'build: query/fragment stylesheet imports rejected despite extension stripping'
status: completed
type: task
priority: low
created_at: 2026-12-27T15:32:42Z
updated_at: 2026-12-27T15:59:03Z
---

Review finding P3 from fyzb project-css-fyzb, build.rs:330. is_stylesheet_import strips ?query/#fragment before extension check, but resolve_relative_import_path/dependency_order resolve raw specifier so import ./q.css?inline aborts Missing import. Resolve stripped path consistently or drop stripping.

## Summary of Changes

Closed in lane build-css-followups-f80d (merged into main as e481c45; verdict pass in reviews/f80d-build-css-followups-f80d.md; gate 231 tests pass, clippy 0 warnings, 36/36 goldens identical). Non-Mitosis JS/TS sources now copy relative stylesheet imports via shared helper with per-target dedup and missing rejection; query/fragment stylesheet imports resolve/copy against stripped path while emitted specifier stays verbatim, plain and queried copies dedup to one file; four tests added, positive ones verified failing pre-fix; non-stylesheet queried imports remain a core resolver limitation outside lane.
