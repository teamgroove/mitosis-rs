---
# mitosis-rs-4mh7
title: 'useStyle: unnamed targets silently drop stylesheet'
status: completed
type: task
priority: low
created_at: 2026-12-27T02:11:01Z
updated_at: 2026-12-27T02:35:27Z
---

Review finding P3 for mitosis-rs-sedv. Lit, Alpine, Liquid, Marko, template and mitosis passthrough silently drop useStyle; React Native and Swift have no CSS stylesheet model. Track target coverage or document clearly; docs row names limits.

## Summary of Changes

Closed in lane use-style-4mh7 (merged into main as 015a4e4; verdict pass in reviews/4mh7-use-style-4mh7.md; gate 172 tests pass, clippy 0 warnings, 36/36 goldens identical). useStyle now wired for Lit (modern static styles / compat style tag), Alpine, Liquid (static rules preserved, dynamic css-prop values omitted), Marko, template and mitosis passthrough; fixture use-style-combined added; React Native and Swift remain omitted (no CSS stylesheet model); unit tests per target.
