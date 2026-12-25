---
# mitosis-rs-4dwf
title: Add live /examples page to docs site
status: completed
type: feature
priority: normal
created_at: 2026-12-25T20:07:37Z
updated_at: 2026-12-25T20:13:05Z
---

Port demo playground as static bundle under site/public/playground (built by prebuild), embed local playground + deployed islands demo iframe on /examples, link /targets, add header nav, verify build + browser at 1440/420.

## Summary of Changes
- Added /examples page with local /playground/ iframe, deployed islands iframe, and /targets scale section.
- Ported the vanilla playground templates and added site/scripts/sync-playground.mjs (cargo wasm + jco transpile + shims + sizes) wired to predev/prebuild.
- Ignored site/public/playground/ and added Examples to header nav.
- Verified build, browser iframe load/compile at 1440 and 420, no horizontal overflow, and missing-tool static notice fallback.
