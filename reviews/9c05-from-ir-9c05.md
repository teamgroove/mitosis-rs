# Review 9c05 from-ir-9c05

- lane: feat/from-ir-9c05 → not merged (tip 8f1a5d6, merged main 7cfc054)
- range: git diff main...feat/from-ir-9c05      (files touched: 8)
- reviewer: fresh general subagent, read-only (wrote this file only)
- date: 2026-12-31T20:55Z

## Gate, run by the reviewer itself

| step | command | result |
|---|---|---|
| 0/7 build | cargo build --workspace --locked --bins | ok |
| 1/7 test | cargo test --workspace --quiet | 267 tests, 267 pass, 0 fail (0 ignored, 24 binaries) |
| 2/7 clippy | ./scripts/clippy.sh | ok / 0 warnings |
| 3/7 goldens | python3 scripts/compare.py | green (6 IR + 5 targets × 6 components) |
| 4/7 bundled wasm | ./scripts/check-python-component.sh --source-only | NOTE expected on branch (older than branch core) |
| 5/7 types | ./scripts/check-types.sh | ok (tsc / vue-tsc / svelte-check) |
| 6/7 paths | python3 scripts/check-no-local-paths.py | ok (123 published files) |
| docs | cd docs && npm run build | exit 0, 15 page(s) built |
| component | cargo check -p mitosis-rs-component | ok |

`env -u CARGO_TARGET_DIR ./scripts/check.sh` exited 0 with `GREEN — mergeable.`

## Acceptance (from the bean)

- [x] `--from-ir <file>` and `--from-ir -` (stdin) deserialise `ir::Component` then run the same codegen path as `-t` — `input_component` calls `from_ir`, serialises the typed value back and feeds the same `codegen::generate` call used by source input; file and stdin `-t vue` outputs byte-match source, and an independent run over all 65 fixtures × 21 targets matched 1354 successful outputs byte-for-byte for both file and stdin. `--out-dir` and `--emit-types` (`-t vue`, typed fixture) compose and emit `card.vue` + `card.d.ts`; the `.d.ts` differs from source only in its header path (`card.json` vs `card.lite.tsx`). Usage errors for missing value, `--emit-ir` combination, positional files and missing `-t` exit 2 in standard mode.
- [x] Malformed IR fails non-zero naming field/JSON path; missing file handled — verified independently: bad JSON `invalid IR JSON: key must be a string at line 1 column 2` (exit 1); missing `name` → `name: missing field` (1); `children[0].name = 42` → `children[0].name: expected string, found number` (1); unknown version `999` → `version: unsupported IR version 999 (this build supports version 1)` (1); string `"1"` refused naming `version`; missing file → `cannot read <path>: No such file or directory (os error 2)` (1).
- [x] Version field / compat omission / goldens invariant — standard `--emit-ir` output carries top-level numeric `"version": 1`; `--from-ir` accepts version 1 and version-less IR and refuses unknown/wrong-typed versions. `--compat --emit-ir` has no `version`; `scripts/compare.py` is green and `git diff main...feat/from-ir-9c05 -- testdata/golden` is empty (golden bytes unchanged; compat stdout is JSON-equal to the golden, with the same key-order formatting difference as main because compare.py parses JSON).
- [x] Strict roundtrip test is real and complete — `crates/cli/tests/from_ir.rs` has 5 tests, none ignored/filtered; the roundtrip test recursively collects all 65 `.lite.tsx` fixtures under `testdata` (golden components, components/, challenges/, project*/ and typed*/ included), asserts ≥65 fixtures and 21 targets, dumps real `--emit-ir` output per fixture, and compares raw stdout bytes plus exit status against `-t X` source output for all 1365 fixture × target cases via stdin. Independent review run confirms 65 fixtures, 1365 cases, 0 mismatches; 11 cases are source-codegen rejections (`context-provider-basic` on 11 targets that forbid context providers) and `--from-ir` reproduces the identical exit 1, empty stdout and identical stderr. (Test asserts status+stdout, not stderr or source success — see P3.)
- [x] WASM component exposes `compile-ir` — `wit/compiler.wit` adds `compile-ir: func(ir: string, path: string, target: string) -> result<string, string>`; `crates/component/src/lib.rs` implements it with `from_ir` → `to_value` → `codegen::generate(MODERN)` and the same single-trailing-newline shape as `compile`, keeps `compile`/`compile-project`/`emit-ir`/`targets` signatures, and `emit-ir` now stamps version 1. `cargo check -p mitosis-rs-component` passes. `docs/content/ADAPTERS.md` WIT snippet and boundary sentence updated (including previously omitted `compile-project`). Bundled wasm/source untouched (`git diff` vs main empty).
- [x] `docs/content/CLI.md` — created with frontmatter matching `docs/src/content.config.ts` (`title`, `description`, `group: Reference`, `order: 4`), documents `--emit-ir`/`--from-ir`, composable flags, error behavior, version field/value 1 and compat omission; docs build exits 0 with 15 pages including `/docs/cli/`.
- [x] Scope clean — diff touches exactly the 8 allowed files: `crates/cli/src/cli.rs`, `crates/cli/tests/from_ir.rs`, `crates/component/src/lib.rs`, `crates/core/src/ir.rs`, `crates/core/src/lib.rs`, `docs/content/ADAPTERS.md`, `docs/content/CLI.md`, `wit/compiler.wit`. No changes under `.beans`, `scripts`, `testdata/golden`, `testdata/components`, `adapters`, or bundled Python wasm; `git status --porcelain` is empty before and after review (only ignored build dirs exist).
- [x] Gate green all 7 steps (step 4 NOTE expected), goldens byte-identical, docs build exit 0 / 15 pages.

## Findings

- P3: `--from-ir --emit-ir -t react` consumes `--emit-ir` as the value of `--from-ir` and reports `cannot read --emit-ir: No such file or directory` with exit 1 instead of a usage error (exit 2) for a missing option value/conflicting flag. Low severity; parser already rejects `--from-ir` with no following arg and `--from-ir=` with an empty value.
- P3: The roundtrip regression test compares only exit code and stdout, not stderr or success, so 11/1365 cases where source codegen itself rejects (`context-provider-basic` on targets without context providers) pass solely on matching non-zero exit and empty stdout. Independent verification confirmed stderr is also identical; asserting stderr (or asserting success when source succeeds) would harden the test.

## VERDICT: pass

All acceptance criteria and the full gate (including docs build) pass; the two P3 notes are non-blocking CLI edge/test-hardening items and every roundtrip output that source codegen produces matches `--from-ir` byte-for-byte.
