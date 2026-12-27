---
# mitosis-rs-1zzk
title: 'useRef/forwardRef: unsupported targets leave dangling refs'
status: in-progress
type: task
priority: low
created_at: 2026-12-27T01:45:32Z
updated_at: 2026-12-27T02:05:08Z
---

Review finding P3 from use-ref-forward-sf31. html, angular, qwik, stencil, marko, swift, webcomponent, template, liquid leave ref/inputRef and .current dangling (unchanged from main, now exercised by fixture). Document limitation and track support.
