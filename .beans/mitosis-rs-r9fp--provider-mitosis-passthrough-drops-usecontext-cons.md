---
# mitosis-rs-r9fp
title: 'Provider: Mitosis passthrough drops useContext consumer'
status: in-progress
type: task
priority: normal
created_at: 2026-12-27T15:38:24Z
updated_at: 2026-12-27T15:38:24Z
---

Review finding P2 from t4q7 provider-portable-t4q7. -t mitosis context-provider-basic drops const theme = useContext(Context) and import leaving theme.label undefined. Carry context.get/useContext in mitosis.rs or classify mitosis as clear error; fixture must work for every supporting target.
