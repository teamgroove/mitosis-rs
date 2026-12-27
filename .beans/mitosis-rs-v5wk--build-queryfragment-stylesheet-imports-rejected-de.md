---
# mitosis-rs-v5wk
title: 'build: query/fragment stylesheet imports rejected despite extension stripping'
status: in-progress
type: task
priority: low
created_at: 2026-12-27T15:32:42Z
updated_at: 2026-12-27T15:52:07Z
---

Review finding P3 from fyzb project-css-fyzb, build.rs:330. is_stylesheet_import strips ?query/#fragment before extension check, but resolve_relative_import_path/dependency_order resolve raw specifier so import ./q.css?inline aborts Missing import. Resolve stripped path consistently or drop stripping.
