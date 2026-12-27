---
# mitosis-rs-xldm
title: 'stencil: closing style backtick indentation differs from golden'
status: in-progress
type: bug
priority: high
created_at: 2026-12-27T02:41:58Z
updated_at: 2026-12-27T02:45:57Z
---

Review finding P2 from pywasm-lyqb/lyqb. After refreshing Python bundled wasm from current core, Python adapter test_t9_all_targets_parity fails: target stencil first differing line 11 expected closing backtick at col 0 in testdata/golden/targets/counter/stencil.txt, current core emits 8 leading spaces before closing backtick in Stencil styles template literal. Old wasm masked drift; compare.py only covers 5 targets. Reconcile core Stencil emitter or golden through proper golden process (existing goldens currently must stay byte-identical; coordinate).
