---
# mitosis-rs-f80d
title: 'build: copy stylesheets imported by non-Mitosis JS/TS files'
status: completed
type: task
priority: low
created_at: 2026-12-27T15:32:42Z
updated_at: 2026-12-27T15:59:03Z
---

Review finding P3 from fyzb project-css-fyzb, crates/build/src/build.rs:649-684. build.rs copies local stylesheet imports only in component branch; non-Mitosis js/ts transpile branch emits imports but does not copy existing relative css. Invoke copy_for_component for non-component sources or shared pass.

## Summary of Changes

Closed in lane build-css-followups-f80d (merged into main as e481c45; verdict pass in reviews/f80d-build-css-followups-f80d.md; gate 231 tests pass, clippy 0 warnings, 36/36 goldens identical). Non-Mitosis JS/TS sources now copy relative stylesheet imports via shared helper with per-target dedup and missing rejection; query/fragment stylesheet imports resolve/copy against stripped path while emitted specifier stays verbatim, plain and queried copies dedup to one file; four tests added, positive ones verified failing pre-fix; non-stylesheet queried imports remain a core resolver limitation outside lane.
