---
# mitosis-rs-jahi
title: 'docs: benchmark page vs original JS CLI'
status: completed
type: task
priority: normal
created_at: 2026-12-26T14:23:23Z
updated_at: 2026-12-26T14:37:21Z
---

Add scripts/bench-compare.py and docs/BENCHMARK.md comparing mitosis-rs to @builder.io/mitosis-cli on this machine, verify site build and /docs/benchmark.

## Summary of Changes

- Added scripts/bench-compare.py (stdlib) measuring 6 components x 5 targets, 15 warm runs + warm-up, wall ms and peak RSS via /proc VmHWM, startup-only, install size, JSON, host header.
- Added docs/BENCHMARK.md with measured tables, startup-only evidence, caveats, gate parity link, reproduce commands.
- Verified site build and /docs/benchmark renders h1 Benchmark with 4 tables.
