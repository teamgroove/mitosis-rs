---
# mitosis-rs-zbh1
title: 'pywasm: wire check-python-component into CI or release workflow'
status: completed
type: task
priority: low
created_at: 2026-12-27T02:41:58Z
updated_at: 2026-12-27T02:54:34Z
---

Review finding P3 from pywasm-lyqb/lyqb. scripts/check-python-component.sh exists and works but is not invoked by any CI step or scripts/check.sh; release.yml only refreshes wasm on tags. Add CI/release invocation on a runner with wasm32-wasip2 (or before publish) so bundled component drift fails loudly.

## Summary of Changes

Closed in lane pywasm-ci-zbh1 (merged into main as b0193b6; verdict pass in reviews/zbh1-pywasm-ci-zbh1.md; gate 175 tests pass, clippy 0 warnings, 36/36 goldens identical). .github/workflows/release.yml runs scripts/check-python-component.sh in test job after clippy and extras job before packaging, installs wasm32-wasip2 in both, adds pull_request trigger for main; docs ADAPTERS.md and packaging/README.md updated; script unchanged and catches stale wasm.
