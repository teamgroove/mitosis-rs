---
# mitosis-rs-lyqb
title: 'distribution: Python adapter bundles stale wasm component'
status: completed
type: task
priority: high
created_at: 2026-12-27T02:22:45Z
updated_at: 2026-12-27T02:45:18Z
parent: mitosis-rs-jg4c
---

Epic jg4c drift 2: adapters/python/mitosis_rs/mitosis_rs_component.wasm is older than the current core and can stay green against a stale artifact. Refresh it from a current wasm32-wasip2 build where possible and add a stale-copy check/script or CI step that fails when the bundled component does not match current core behavior/hash; report any build limitation.

## Summary of Changes

Closed in lane pywasm-lyqb (merged into main as 7259c49; verdict pass in reviews/lyqb-pywasm-lyqb.md; gate 174 tests pass, clippy 0 warnings, 36/36 goldens identical). Rebuilt adapters/python/mitosis_rs/mitosis_rs_component.wasm from current core (2816474 bytes, sha256 846756da...95bb); added scripts/check-python-component.sh (rebuild compare hash/size, exit 1 with both hashes on stale, --refresh rebuilds; validates wasm magic); docs/content/ADAPTERS.md and packaging/README.md document check/refresh. Follow-ups: mitosis-rs P2 stencil golden/core backtick indentation drift (masked by old wasm; Python adapter pytest 8 passed 1 failed); P3 wire check-python-component into CI/release.
