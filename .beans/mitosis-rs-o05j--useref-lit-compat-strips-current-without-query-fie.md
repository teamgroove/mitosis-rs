---
# mitosis-rs-o05j
title: 'useRef: lit compat strips .current without query field'
status: in-progress
type: task
priority: low
created_at: 2026-12-27T01:45:32Z
updated_at: 2026-12-27T01:45:32Z
---

Review finding P3 from use-ref-forward-sf31, crates/core/src/codegen/lit.rs:16-33. --compat lit output transforms inputRef.current to inputRef without emitting @query declaration; restrict rewrite to modern or emit query field in compat.
