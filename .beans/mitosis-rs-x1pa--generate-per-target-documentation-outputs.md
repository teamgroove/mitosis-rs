---
# mitosis-rs-x1pa
title: Generate per-target documentation outputs
status: completed
type: task
priority: normal
created_at: 2026-12-24T00:57:28Z
updated_at: 2026-12-24T00:57:44Z
---

Write one .lite.tsx component exercising props/state/event/conditional/loop, run mitosis-rs for every listed target, commit docs/targets outputs and scripts/gen-targets.sh with README table.

## Summary of Changes

- Added docs/targets/tag-list.lite.tsx exercising props, state, event handlers, Show, and For.
- Added scripts/gen-targets.sh to regenerate outputs for every mitosis-rs --list target and write docs/targets/README.md.
- Generated outputs for all 21 targets with 0 failures.
