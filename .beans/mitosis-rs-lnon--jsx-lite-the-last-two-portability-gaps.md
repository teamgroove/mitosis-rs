---
# mitosis-rs-lnon
title: 'JSX-Lite: the last two portability gaps'
status: completed
type: epic
priority: normal
created_at: 2026-12-27T15:24:21Z
updated_at: 2026-12-27T15:51:41Z
---

The JSX-Lite reference now reads 15 supported, 5 partial, 0 missing. This epic closes the five
that are still partial, so the page can claim 20 supported. Each is one concrete, documented
hole in the compiler, not a wish: onUpdate without a dependency array, useDefaultProps outside
the component body, plain-text Slot fallback, Fragment in Angular and Vue compat, and class plus
className on a single element.

## Summary of Changes

Closed during run r7; Provider fixes and tests landed in main merge 78bd3a2, final review pass in reviews/t4q7-provider-portable-t4q7.md; docs/content/JSX-LITE.md compatibility section updated with per-target Provider behavior. fyzb project CSS copy merged in d7f2ada; epic lnon complete.
