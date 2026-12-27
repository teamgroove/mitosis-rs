---
# mitosis-rs-s7mm
title: 'Provider: Svelte/Vue missing prop declaration and compat raw props'
status: completed
type: task
priority: normal
created_at: 2026-12-27T15:38:24Z
updated_at: 2026-12-27T15:51:41Z
---

Review finding P1 from t4q7 provider-portable-t4q7. apply_context_provider moves Provider value into context.set; svelte scan_props/vue scan_refs skip context.set so label undeclared (modern) and compat keeps raw props.label invalid. Fix prop discovery/normalization modern+compat and add tests.

## Summary of Changes

Closed during run r7; Provider fixes and tests landed in main merge 78bd3a2, final review pass in reviews/t4q7-provider-portable-t4q7.md; docs/content/JSX-LITE.md compatibility section updated with per-target Provider behavior. fyzb project CSS copy merged in d7f2ada; epic lnon complete.
