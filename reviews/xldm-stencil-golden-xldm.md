# Review xldm stencil-golden-xldm

- lane: feat/stencil-golden-xldm → not merged
- range: git diff main...feat/stencil-golden-xldm      (files touched: 1)
- reviewer: fresh general subagent, read-only except this artifact
- date: 2026-12-27T03:40Z

## Gate, run by the reviewer itself

Ran in `/home/agents/workspace/projects/mitosis-rs-wt/stencil-golden-xldm` via `./scripts/check.sh` (exit 0, shared target cache reused without testdata-path failure).

| step | command | result |
|---|---|---|
| build | cargo build --workspace --locked --bins | ok |
| test | cargo test --workspace | 175 tests, 175 pass, 0 fail |
| clippy | ./scripts/clippy.sh | ok, 0 warnings |
| goldens | python3 scripts/compare.py | 36/36 identical |

Extra gate step 4/4 (`python3 scripts/check-no-local-paths.py`) reported ok: no machine-local absolute paths in 60 published files.

## Acceptance (from the bean)

- [x] Stencil closing styles backtick at col 0, no 8 leading spaces — `crates/core/src/codegen/stencil.rs:1038` changed `"        `,\n"` to `"`,\n"`; unit test `styles_closing_backtick_has_no_indentation` asserts `\n`,\n` and absence of `\n        `,\n`.
- [x] Scope limited to stencil.rs + unit test; goldens/components/adapters/tests/scripts/docs/.beans untouched — diff is 1 file, +20/-1; `git diff --quiet main...feat/stencil-golden-xldm -- .beans docs scripts adapters testdata` empty; `git diff --name-only main...HEAD -- testdata/golden testdata/components` empty; SHA-256 of `testdata/golden/targets/counter/stencil.txt` and `testdata/components/counter.lite.tsx` identical to main; worktree clean before and after (`git status --short` empty).
- [x] CLI stencil output byte-identical to golden — `target/debug/mitosis-rs -t stencil testdata/components/counter.lite.tsx` is 551 bytes, `diff` exit 0, `cmp` exit 0 against `testdata/golden/targets/counter/stencil.txt`; line 11 is bare `` `, `` at col 0.
- [x] Gate green — `./scripts/check.sh` exit 0, all four steps green (numbers above).
- [x] Python adapter parity attempted and reported — `PYTHONDONTWRITEBYTECODE=1 uv run --offline --with wasmtime --with pytest --python 3.13 pytest -q -p no:cacheprovider tests` in `adapters/python`: 8 passed, 1 failed. Failure: `test_t9_all_targets_parity` target stencil `first differing line 11: expected '`,', got '        `,'`. Cause: bundled `mitosis_rs_component.wasm` is still the pre-fix main binary (not refreshed; out of lane scope), so it reproduces the old 8-space output; refreshed wasm must be validated after merge/refresh. uv-generated ignored `.venv`, `.egg-info`, `uv.lock` were removed, worktree clean.

## Findings

- P1: none.
- P2: none.
- P3: The bundled Python wasm on disk still emits the old 8-space closing backtick and fails `test_t9_all_targets_parity` once compared to the immutable golden; this lane correctly did not touch `adapters/` per its scope. The refresh is already tracked by `mitosis-rs-lyqb` (and `mitosis-rs-s10z` for release bundling); no new code defect in this lane.

## VERDICT: pass

The one-file core fix resolves the golden discrepancy exactly, the new test locks the behavior, the house gate and byte-for-byte CLI comparison are green, and the only Python parity failure is the known stale bundled wasm outside this lane's allowed scope.
