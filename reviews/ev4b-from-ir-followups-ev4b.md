# Review ev4b from-ir-followups-ev4b

- lane: feat/from-ir-followups-ev4b → not merged
- range: git diff main...feat/from-ir-followups-ev4b      (files touched: 2)
- reviewer: fresh general subagent, read-only (wrote only this file)
- date: 2026-12-31T21:25Z

## Gate, run by the reviewer itself

Workdir: `/home/agents/workspace/projects/mitosis-rs-wt/from-ir-followups-ev4b` at `05c987c`; command `env -u CARGO_TARGET_DIR ./scripts/check.sh`.

| step | command | result |
|---|---|---|
| build | cargo build --workspace --locked --bins | ok (finished 0.15s, step 0/8) |
| test | cargo test --workspace | 281 tests, 281 pass, 0 fail |
| clippy | ./scripts/clippy.sh | ok, 0 warnings with -D warnings |
| goldens | python3 scripts/compare.py | 36/36 identical (6 fixtures × 6 modes) |

All 8/8 check.sh steps green (step 4/8: bundled Python component fingerprint `9f4ae5a0a42f` matches source, no build; no branch NOTE emitted). `cargo test -p mitosis-rs-cli --test from_ir` independently run: 6 passed, 0 failed.

## Acceptance (from the bean)

### ev4b — `--from-ir` parser edge cases

- [x] `--from-ir --emit-ir`, `--from-ir -t ...`, bare `--from-ir`, empty `--from-ir=` all exit 2 in standard mode with clear message — verified by running the binary in the lane worktree: exit=2, stdout empty, stderr respectively `missing value for --from-ir (got option --emit-ir); use --from-ir=<file> for a file name starting with '-'`, `missing value for --from-ir (got option -t); ...`, `missing value for --from-ir`, `missing value for --from-ir`.
- [x] Compat mode preserves exit 1 — `--compat --from-ir --emit-ir -t react` exit=1 with same message; `--compat --from-ir=` exit=1; focused tests assert these.
- [x] Dash-prefixed filenames still usable via attached form — `--from-ir=-input.json -t react` succeeds (exit=0, 236 bytes stdout) in an isolated dir; covered by new test `from_ir_attached_form_allows_dash_prefixed_filename`.
- [x] No legitimate-path regression — `--from-ir <file> -t react` exit=0, `--from-ir - -t react` from stdin exit=0 (236 bytes, byte-identical to source output), combined `--from-ir <file> --emit-ir` exits 2 with `--emit-ir and --from-ir cannot be combined`, `--from-ir <file> -t react extra.lite.tsx` exits 2 with `--from-ir cannot be combined with input files`, malformed stdin IR exits 1 with `invalid IR JSON: key must be a string at line 1 column 2` and empty stdout.
- [x] Parser diff in `crates/cli/src/cli.rs` is limited to the `--from-ir` branch (14 lines changed); `-` remains stdin, other dash-prefixed next tokens are rejected with the option name in the message, attached `--from-ir=<value>` path unchanged.
- [x] Focused parser edge tests added in `from_ir_flag_usage_errors` (5 standard cases + 3 compat cases, checks exit code, message, and option token).

### ew5o — roundtrip test hardening

- [x] `crates/cli/tests/from_ir.rs` roundtrip now compares stderr byte-for-byte (`source_output.stderr != ir_output.stderr`) in addition to exit code and stdout; mismatch diagnostics list all three separately.
- [x] Explicit success/failure intent — asserts source exit `Some(0)` implies `--from-ir` status success, and `Some(1)` requires non-empty stderr on both paths; any other exit code is a mismatch.
- [x] 1365 fixture-target cases still exercised — `collect_fixtures` over `testdata` with 65 fixtures × 21 targets, asserted `fixtures.len() >= 65`, `TARGETS.len() == 21`, `total_cases == inputs.len() * 21`; no filters or fixtures removed (`git diff main...branch -- testdata/` empty).
- [x] 6/6 `from_ir` tests pass; workspace total 281 tests, 281 pass, 0 fail (independently run).

### Scope / hygiene

- [x] Only `crates/cli/src/cli.rs` and `crates/cli/tests/from_ir.rs` touched (2 files); no docs, scripts, `.beans`, goldens, adapters, or `blood/**` changes.
- [x] `testdata/golden` and `testdata/components` unchanged vs main (`git diff --stat main 05c987c -- testdata/` empty); goldens byte-identical via compare.py.
- [x] Worktree `git status --porcelain` clean before review (only this review artifact added afterward by the reviewer).

## Findings

- None.

## VERDICT: pass

All ev4b/ew5o acceptance criteria and every gate step pass with measured evidence, scope is exactly the two allowed files, and the parser change introduces no regression in legitimate `--from-ir` usage.
