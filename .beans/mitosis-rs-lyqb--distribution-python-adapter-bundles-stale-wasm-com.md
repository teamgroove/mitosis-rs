---
# mitosis-rs-lyqb
title: 'distribution: Python adapter bundles stale wasm component'
status: in-progress
type: task
priority: high
created_at: 2026-12-27T02:22:45Z
updated_at: 2026-12-27T02:30:27Z
parent: mitosis-rs-jg4c
---

Epic jg4c drift 2: adapters/python/mitosis_rs/mitosis_rs_component.wasm is older than the current core and can stay green against a stale artifact. Refresh it from a current wasm32-wasip2 build where possible and add a stale-copy check/script or CI step that fails when the bundled component does not match current core behavior/hash; report any build limitation.
