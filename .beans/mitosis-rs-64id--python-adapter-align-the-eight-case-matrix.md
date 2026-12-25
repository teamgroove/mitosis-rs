---
# mitosis-rs-64id
title: 'python adapter: align the eight-case matrix'
status: in-progress
type: task
priority: high
tags:
    - adapters
    - adapter-py
created_at: 2026-12-25T11:40:33Z
updated_at: 2026-12-25T11:40:33Z
parent: mitosis-rs-c8ct
---

Repo: a mitosis-rs worktree (branch `feature/adapter-tests-py`).
`mitosis-rs` compiles Mitosis `.lite.tsx` components to 21 targets through a WebAssembly
component (WIT `mitosis:compiler/compile`: `compile`, `compile-project`, `emit-ir`, `targets`).
Python is the reference adapter and is bound with `wasmtime-py`.

READ FIRST, it is authoritative: `docs/ADAPTER-TESTS.md` — one matrix of eight cases (t1..t8)
that every language integration must prove. Do not change that file, `scripts/`, `crates/`,
`testdata/`, or any other adapter.

YOUR FILES (only these):
- `adapters/python/tests/test_adapter.py`
- `adapters/python/README.md`
- `adapters/python/conftest.py`
- `adapters/python/pyproject.toml`
- deleting committed bytecode from the index (see step 3)

TASK
1. The suite already covers all eight cases but names carry no case ids. Rename so each carries
   its id, assertions unchanged:
   `test_targets`→`test_t1_targets`, `test_compile_react`→`test_t2_compile_react`,
   `test_compile_svelte`→`test_t3_compile_svelte`,
   `test_compile_unknown_target`→`test_t4_compile_unknown_target`,
   `test_compile_invalid_source`→`test_t5_compile_invalid_source`,
   `test_emit_ir`→`test_t6_emit_ir`, `test_compile_project`→`test_t7_compile_project`,
   `test_compile_project_error`→`test_t8_compile_project_error`.
2. Compare each test against the assertion column of the matrix. Where the test is weaker than the
   doc, tighten the test (e.g. t7 must assert `function Header` in `Header.jsx`, t5 must assert a
   non-empty message). Where the doc is wrong, say so in your report — do not silently change it.
3. `__pycache__`/`*.pyc` are committed by accident. Untrack them, keep the files on disk:
   `git rm -r --cached adapters/python/mitosis_rs/__pycache__ adapters/python/__pycache__ adapters/python/tests/__pycache__ 2>/dev/null || true`
   `.venv/` and `__pycache__/` already sit in `.gitignore`; add `uv.lock` only if `uv` writes one.
4. `adapters/python/README.md`: add the test command and one sentence on the case ids.
5. Run exactly:
   `cd adapters/python && uv run --with wasmtime --with pytest --python 3.13 pytest -q tests`
   Must report 8 passed. Do not install anything globally, do not touch the system python.
6. Commit (message in English) and `git push -u github HEAD`.

RULES
- Do not merge into `main`. Leave the branch; the orchestrator merges.
- One adapter only: no edits outside `adapters/python/`.
- No new dependencies beyond `wasmtime` and `pytest`.

ANSWER ONLY WITH (no prose):
adapter: python
cases: <n>/8
command: cd adapters/python && uv run --with wasmtime --with pytest --python 3.13 pytest -q tests
exit: <0|1>
head: <git rev-parse --short HEAD>
