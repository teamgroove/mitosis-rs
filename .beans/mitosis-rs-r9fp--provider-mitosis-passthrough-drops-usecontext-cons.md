---
# mitosis-rs-r9fp
title: 'Provider: Mitosis passthrough drops useContext consumer'
status: completed
type: task
priority: normal
created_at: 2026-12-27T15:38:24Z
updated_at: 2026-12-27T15:51:40Z
---

Review finding P2 from t4q7 provider-portable-t4q7. -t mitosis context-provider-basic drops const theme = useContext(Context) and import leaving theme.label undefined. Carry context.get/useContext in mitosis.rs or classify mitosis as clear error; fixture must work for every supporting target.

## Summary of Changes

Closed during run r7; Provider fixes and tests landed in main merge 78bd3a2, final review pass in reviews/t4q7-provider-portable-t4q7.md; docs/content/JSX-LITE.md compatibility section updated with per-target Provider behavior. fyzb project CSS copy merged in d7f2ada; epic lnon complete.
