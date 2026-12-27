---
# mitosis-rs-2hy3
title: 'useTarget: nested call inside template literal still leaks'
status: in-progress
type: task
priority: normal
created_at: 2026-12-27T01:38:19Z
updated_at: 2026-12-27T01:38:19Z
---

Review finding P2 from use-target-fixes-g49n, crates/core/src/builder/mod.rs:786-850. scan_use_targets skips backticks wholesale, so nested useTarget inside a template-literal interpolation in a branch is not detected by the recursive check and leaks unresolved without import. Collect or reject explicitly and add a regression test.
