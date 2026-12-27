---
# mitosis-rs-vc73
title: 'css: media-query challenge fixtures are not asserted by tests'
status: todo
type: task
priority: low
created_at: 2026-12-27T01:19:59Z
updated_at: 2026-12-27T01:19:59Z
---

Review finding P3 for mitosis-rs-ulv4, crates/core/src/codegen/css.rs:892-940. Unit test builds in-memory IR and omits Swift; testdata/challenges/media-query.lite.tsx and media-query-dynamic.lite.tsx are not referenced by tests or scripts. Add fixture-driven assertions and Swift behavior coverage.
