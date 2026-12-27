---
# mitosis-rs-w8ib
title: useRef fixture emits invalid Solid assignment syntax
status: in-progress
type: task
priority: normal
created_at: 2026-12-27T01:45:32Z
updated_at: 2026-12-27T01:45:32Z
---

Review finding P2 from use-ref-forward-sf31, testdata/challenges/use-ref.lite.tsx and crates/core/src/codegen/solid.rs. Solid output has onInput={(event) => (label() = event.target.value)}, fails scripts/validity.sh Cannot assign to this expression. Fix Solid assignment transform or fixture handler so fixture compiles validly.
