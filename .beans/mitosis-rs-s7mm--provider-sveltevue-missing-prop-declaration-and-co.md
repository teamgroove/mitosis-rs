---
# mitosis-rs-s7mm
title: 'Provider: Svelte/Vue missing prop declaration and compat raw props'
status: in-progress
type: task
priority: normal
created_at: 2026-12-27T15:38:24Z
updated_at: 2026-12-27T15:38:24Z
---

Review finding P1 from t4q7 provider-portable-t4q7. apply_context_provider moves Provider value into context.set; svelte scan_props/vue scan_refs skip context.set so label undeclared (modern) and compat keeps raw props.label invalid. Fix prop discovery/normalization modern+compat and add tests.
