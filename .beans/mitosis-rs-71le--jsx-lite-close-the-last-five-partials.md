---
# mitosis-rs-71le
title: 'JSX-Lite: close the last five partials'
status: in-progress
type: epic
priority: high
created_at: 2026-12-27T03:04:36Z
updated_at: 2026-12-27T03:05:35Z
---

The JSX-Lite reference now reads 15 supported, 5 partial, 0 missing. This epic closes the five
that are still partial, so the page can claim 20 supported. Each is one concrete, documented
hole in the compiler, not a wish: onUpdate without a dependency array, useDefaultProps outside
the component body, plain-text Slot fallback, Fragment in Angular and Vue compat, and class plus
className on a single element.
