# Lane from-ir-followups-ev4b — --from-ir parser edge and roundtrip stderr assertions (ev4b, ew5o)

## Why

Two P3 review follow-ups from lane from-ir-9c05:

- `mitosis-rs-ev4b`: `--from-ir --emit-ir -t react` currently consumes `--emit-ir` as the
  filename and fails with `cannot read --emit-ir` (exit 1) instead of a usage error (exit 2)
  for a missing option value / conflicting flag. Tighten `parse_args`.
- `mitosis-rs-ew5o`: `crates/cli/tests/from_ir.rs` roundtrip compares only exit code and stdout;
  11/1365 cases where source codegen rejects (`context-provider-basic` on targets without
  context providers) pass solely on matching non-zero exit + empty stdout. Assert stderr
  equality (and source-success where applicable) to harden.

Read both beans with `beans show mitosis-rs-ev4b mitosis-rs-ew5o`.

## Read with lean-ctx — mandatory

Use ctx_read / ctx_multi_read, ctx_search, ctx_shell summaries, ctx_delta, codegraph first for
structural questions, raw grep bounded only if ctx cannot answer; in opencode hang off execute;
run codegraph sync after edits. If no ctx tools exist, stop and report.

## Where the code is

- `crates/cli/src/cli.rs` (`parse_args`, `--from-ir`/`--from-ir=` handling, option value
  consumption and conflict checks; around `Options`/`usage_error`).
- `crates/cli/tests/from_ir.rs` (roundtrip test and CLI error tests).
- `crates/cli/tests/cli.rs` maybe add/adjust CLI usage tests if appropriate.

## Rules

1. **Allowed files.** Touch only `crates/cli/src/cli.rs` and `crates/cli/tests/from_ir.rs`
   (and `crates/cli/tests/cli.rs` if a CLI usage test belongs there). No other source/docs/
   scripts/.beans/goldens/adapters. Do not touch `blood/**`.
2. **Acceptance.**
   - `--from-ir --emit-ir ...`, `--from-ir -t ...` (next token is a known flag, not a file),
     `--from-ir` with no value, `--from-ir=` empty all produce a standard-mode usage error
     (exit 2, clear message) rather than treating a flag as filename/exit 1. Keep legitimate
     filename starting with `-`? If `--from-ir --something` is a flag conflict, distinguish
     paths or document; at minimum `--from-ir --emit-ir` and missing value handled. Compat
     mode exits 1 per existing convention where applicable; preserve `--compat` behavior.
   - Roundtrip test in `crates/cli/tests/from_ir.rs` compares source vs `--from-ir` stderr
     too (and asserts success vs expected failure so rejected-source cases are explicit, not
     merely non-zero). All 65 fixtures × 21 targets (1365) still pass; no fixtures/filters
     removed. Add focused test for ev4b usage edge cases.
   - `env -u CARGO_TARGET_DIR ./scripts/check.sh` green all 8 steps (step 4 NOTE expected on
     branch); goldens byte-identical; cargo test counts reported.
3. **Commit** English conventional prefix (`fix(cli):` / `test(cli):`), mention both bean ids,
   do not push. Run `git merge main` before reporting; conflicts stop/report.

## Report

Call horch done with one short paragraph, no backticks/$(): parser behavior changed with exit
codes/messages, stderr/assertion hardening and test counts, gate numbers.
