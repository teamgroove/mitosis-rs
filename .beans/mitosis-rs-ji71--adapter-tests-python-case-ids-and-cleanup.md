---
# mitosis-rs-ji71
title: Adapter tests python case ids and cleanup
status: completed
type: task
priority: normal
created_at: 2026-12-25T11:40:51Z
updated_at: 2026-12-25T11:41:11Z
---

Rename python adapter tests with t1..t8 ids, verify against docs/ADAPTER-TESTS.md, untrack bytecode, document test command, run uv pytest and push.

## Summary of Changes\n\n- Renamed python tests to test_t1..test_t8 matching docs/ADAPTER-TESTS.md; assertions already matched the matrix (t5 asserts non-empty message).\n- Untracked committed __pycache__ bytecode while keeping files on disk.\n- Added test command and case-id note to adapters/python/README.md; ignored uv.lock.\n- uv pytest: 8 passed.
