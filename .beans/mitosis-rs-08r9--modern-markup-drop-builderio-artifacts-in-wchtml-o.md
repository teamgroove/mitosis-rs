---
# mitosis-rs-08r9
title: 'Modern markup: drop Builder.io artifacts in WC/HTML output'
status: completed
type: task
priority: normal
created_at: 2026-12-25T16:09:01Z
updated_at: 2026-12-25T16:36:08Z
---

Remove data-el, template placeholder comments, and auto element-name class in modern mode; compat byte-identical. Tests in crates/core/tests/modern_markup.rs.


## Summary of Changes

- Webcomponent modern mode uses `data-bind` instead of `data-el` in markup and binding queries; compat keeps `data-el`.
- Modern html/webcomponent templates omit placeholder `<!-- ... -->` comments; compat keeps them byte-identically.
- Modern css handling drops element-name generated classes when no explicit css-namespace exists (inlining flat declarations), preserving author and explicit classes; compat unchanged.
- Added `crates/core/tests/modern_markup.rs` with modern and compat regression tests for all three items.
- Verified `cargo test -p mitosis-rs-core` (18+6+6 passed) and `bash scripts/gate.sh` green (90/90).
