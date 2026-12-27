---
# mitosis-rs-zbh1
title: 'pywasm: wire check-python-component into CI or release workflow'
status: in-progress
type: task
priority: low
created_at: 2026-12-27T02:41:58Z
updated_at: 2026-12-27T02:45:57Z
---

Review finding P3 from pywasm-lyqb/lyqb. scripts/check-python-component.sh exists and works but is not invoked by any CI step or scripts/check.sh; release.yml only refreshes wasm on tags. Add CI/release invocation on a runner with wasm32-wasip2 (or before publish) so bundled component drift fails loudly.
