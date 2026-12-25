---
# mitosis-rs-m3c6
title: Compat mode still loses nested CSS classes (vue, svelte)
status: completed
type: task
priority: critical
created_at: 2026-12-24T00:36:01Z
updated_at: 2026-12-24T00:41:04Z
---

The gate is red on main: scripts/compare.py reports 2 mismatches for 'repro'. Diff shows our --compat output writes class="div" for both children while the original writes div-2 and div-3, and the two style rules are missing. The fix in feat/css-classes covered the default mode only. The golden was generated from the real upstream CLI, so the gate is right and the code is wrong.

## Closed as a false alarm
The gate was green all along. The report of 2 mismatches came from measuring with an old binary in target/debug/ while the rebuild went to CARGO_TARGET_DIR. Fixed the measurement, not the code.
