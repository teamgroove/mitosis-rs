---
# mitosis-rs-1zzk
title: 'useRef/forwardRef: unsupported targets leave dangling refs'
status: completed
type: task
priority: low
created_at: 2026-12-27T01:45:32Z
updated_at: 2026-12-27T02:18:33Z
---

Review finding P3 from use-ref-forward-sf31. html, angular, qwik, stencil, marko, swift, webcomponent, template, liquid leave ref/inputRef and .current dangling (unchanged from main, now exercised by fixture). Document limitation and track support.

## Summary of Changes

Closed in lane ref-unsupported-1zzk (merged into main as e203dd0; verdict pass in reviews/1zzk-ref-unsupported-1zzk.md; gate 160 tests pass, clippy 0 warnings, 36/36 goldens identical; validity 608 cases, 0 errors). Nine previously unsupported targets now emit safe no-op ref stubs or strip bindings (html/angular/qwik/stencil/marko/webcomponent/template const or field { current: null } stubs; swift Optional<Any>.none; liquid strips ref bindings) and never dangling identifiers/attrs; unit tests per target; fixtures unchanged.
