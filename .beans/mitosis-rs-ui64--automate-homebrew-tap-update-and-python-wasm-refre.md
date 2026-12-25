---
# mitosis-rs-ui64
title: Automate Homebrew tap update and Python wasm refresh
status: completed
type: task
priority: normal
created_at: 2026-12-25T18:15:16Z
updated_at: 2026-12-25T18:16:33Z
---

DRIFT 1: release workflow job updates teamgroove/homebrew-tap formula after release using TAP_TOKEN and fails loudly if missing. DRIFT 2: release job commits freshly built wasm component to main with [skip ci]. Validate actionlint and brew-formula script.

## Summary of Changes
- Added homebrew-tap job in release.yml (needs release, requires TAP_TOKEN with explicit failure, downloads SHA256SUMS, regenerates formula, prints version/sha256 lines, commits and pushes to teamgroove/homebrew-tap).
- Release job now commits freshly built wasm component to adapters/python/mitosis_rs/ on main with [skip ci].
- Validated: actionlint no new findings (2 pre-existing), brew-formula script unchanged and works, gate green (90/90).
