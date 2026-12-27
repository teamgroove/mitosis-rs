---
# mitosis-rs-xldm
title: 'stencil: closing style backtick indentation differs from golden'
status: completed
type: bug
priority: high
created_at: 2026-12-27T02:41:58Z
updated_at: 2026-12-27T02:51:17Z
---

Review finding P2 from pywasm-lyqb/lyqb. After refreshing Python bundled wasm from current core, Python adapter test_t9_all_targets_parity fails: target stencil first differing line 11 expected closing backtick at col 0 in testdata/golden/targets/counter/stencil.txt, current core emits 8 leading spaces before closing backtick in Stencil styles template literal. Old wasm masked drift; compare.py only covers 5 targets. Reconcile core Stencil emitter or golden through proper golden process (existing goldens currently must stay byte-identical; coordinate).

## Summary of Changes

Closed in lane stencil-golden-xldm (merged into main as 708a468; verdict pass in reviews/xldm-stencil-golden-xldm.md; gate 175 tests pass, clippy 0 warnings, 36/36 goldens identical). Stencil styles emission emits closing backtick at col 0, matching testdata/golden/targets/counter/stencil.txt byte-for-byte; unit test added. After merge coordinator refreshed bundled Python wasm via scripts/check-python-component.sh --refresh (sha256 7515ef52...b7c8, 2816474 bytes) and Python adapter pytest now 9 passed in 0.50s.
