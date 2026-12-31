# Review xg2s blood-package-xg2s

- lane: feat/blood-package-xg2s → not merged
- range: git diff main...feat/blood-package-xg2s      (files touched: 9)
- reviewer: fresh general subagent, read-only (wrote only this file)
- date: 2026-12-31T21:35Z

## Gate, run by the reviewer itself

Run in the lane worktree `/home/agents/workspace/projects/mitosis-rs-wt/blood-package-xg2s` unless noted.

| step | command | result |
|---|---|---|
| build | cargo build --workspace --locked --bins | ok |
| test | cargo test --workspace | 280 tests, 280 pass, 0 fail, 0 ignored |
| clippy | ./scripts/clippy.sh | ok, 0 warnings with -D warnings |
| goldens | python3 scripts/compare.py | 36/36 identical (IR/react/svelte/vue/html/solid × 6 fixtures), GREEN |
| blood check | test.sh (from clean state, cwd /home/agents) → blood check | ok: check |
| blood lint | test.sh → blood lint | ok: 0 lint findings |
| blood test | test.sh → blood test | ok listed=0 picked=5 executed=5 passed=5 failed=0 skipped=0 refused=0 |
| full gate | env -u CARGO_TARGET_DIR ./scripts/check.sh | all 8 steps green; step 4 "OK: bundled component matches the current source (fingerprint 9f4ae5a0a42f, no build)", step 5 type-checks pass, step 6 62 files no local paths, step 7 capi harness OK (21 targets, Lite 6/6, IR 3/3), GREEN — mergeable |

`blood test --list` showed exactly the 5 tests: compiles card to vue and svelte byte-identically to CLI; compile_ir matches CLI for vue and svelte; bad target returns an error naming the target without aborting; targets returns the 21 core target names; version matches capi crate version.

`test.sh` clean-state evidence: removed ignored `vendor/lib/libmitosis_rs_capi.a` and `.build` before running, ran from `/home/agents` (outside the repo), and it rebuilt capi+cli, copied the static archive to package-relative `vendor/lib`, and passed check/lint/test. After running, tracked `git status --porcelain` is empty; ignored status shows only `blood/mitosis/vendor/lib/libmitosis_rs_capi.a`; only `vendor/lib/.gitkeep` is tracked. No machine-local paths or secrets found in `blood/mitosis/**`.

## Acceptance (from the bean)

- [x] Package `blood/mitosis` is `Package { name: "mitosis" }` for Blood 0.0.28, exposing public `compile(lite, target)`, `compile_ir(ir_json, target)`, `targets()`, and `version()` — `package.blood`, `mitosis.blood`, `error.blood`; API equivalence is documented in README lines 24–37 (Blood 0.0.28 requires threading the service via `needs { mitosis.ffi.Backend }`, default layer `mitosis.ffi.Live`; callers still never see pointers).
- [x] Raw pointers confined to `ffi.blood`; nothing above sees `CPtr` — only `ffi.blood` declares `extern service C`, `std.ffi.CStr`, and free helpers. All non-NULL results from compile/compile_ir/targets/last_error are copied via owning `to_str()` and freed exactly once with `mitosis_rs_free`, including invalid-UTF-8 catch paths; static version pointer is never freed; `version()` NULL/invalid-UTF-8 defensively returns documented `"unknown"`. `last_error` NULL/empty/invalid-UTF-8 yields a named fallback; real C ABI message is copied before free. Interior NUL in source/target/ir_json rejected via `CStr.from_str` with explicit `Err` before any C call. Bad target error test confirms the actual C ABI message names `not-a-target` and execution continues.
- [x] Blood tests compare `testdata/typed/card.lite.tsx` → vue/svelte byte-for-byte against live CLI output — `mitosis_tests.blood` reads the fixture, runs `std.sys.Process.run` on the CLI for each target, asserts equal length and exact string equality plus trailing newline; IR test runs `--emit-ir` live and compares both targets. No hardcoded output copies, no skips/refused. Bad-target test asserts error contains `not-a-target` for both compile and compile_ir and then successfully compiles vue (no abort).
- [x] `blood check` and `blood lint` clean, `blood test` passes via `blood/mitosis/test.sh`, honoring `CARGO_TARGET_DIR`/`MITOSIS_CLI`/`MITOSIS_FIXTURE` — measured above (check ok, 0 lint findings, 5/5 passed). Script inspected: handles absolute/relative `CARGO_TARGET_DIR`, exports absolute `MITOSIS_CLI`/`MITOSIS_FIXTURE`, prunes stale `.so`, copies static archive into package-relative `vendor/lib`, runs from package cwd; works from any cwd (verified from `/home/agents`).
- [x] README documents Blood 0.0.28 (store vintage `#b6a0044a`), public API, service requirement/example, build/link/test steps, relative paths, error behavior including last_error fallback, interior NUL rejection, malformed targets JSON errors, static version non-free, and no unported APIs.
- [x] Scope clean — 9 new files only under `blood/mitosis/**` (`.gitignore`, `README.md`, `error.blood`, `ffi.blood`, `mitosis.blood`, `mitosis_tests.blood`, `package.blood`, `test.sh`, `vendor/lib/.gitkeep`); no changes to Rust/crates/scripts/docs/testdata/goldens/.beans/.github/other Blood packages; `testdata/typed/card.lite.tsx` byte-identical to main and goldens unchanged (36/36).
- [x] `env -u CARGO_TARGET_DIR ./scripts/check.sh` green all 8 steps with numbers recorded in the table above.

## Findings

- None.

## VERDICT: pass

All acceptance criteria and all eight gate steps pass, the Blood package cleanly wraps the C ABI with single-owner free paths and live byte-for-byte CLI tests, and the scope is exactly the nine new files under `blood/mitosis/`.
