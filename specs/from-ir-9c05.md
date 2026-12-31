# Lane from-ir-9c05 — `--from-ir` input path with IR version (9c05)

## Why

Input is one-way today: `--emit-ir` prints Mitosis IR as JSON, but nothing reads IR back in
because the only input is `.lite.tsx` on disk/stdin. Tools that already hold a component tree
have to generate JSX source text and let us parse it again. Read the bean with
`beans show mitosis-rs-9c05`; the contract is our own `ir::Component`, already `Deserialize`,
with no second IR or normalisation pass.

## Read with lean-ctx — mandatory

Use ctx_read / ctx_multi_read for files, ctx_search for searches, ctx_shell for build/test
summaries, ctx_delta for large diffs, codegraph_explore first for structural questions, raw
grep only bounded if ctx cannot answer; in opencode tools hang off execute; run codegraph
sync after edits. If no ctx tools exist, stop and report.

## Where the code is

- CLI: `crates/cli/src/cli.rs` (`Options`, `usage`, `parse_args`, `load_sources`,
  `build_component`, `run`; `--emit-ir` body around line 862, target/out-dir/emit-types
  code after it) and existing tests `crates/cli/tests/cli.rs` / `types.rs`.
- Typed IR: `crates/core/src/ir.rs` (`Component`, `Types`, `PropType`, existing
  goldens round-trip tests); builder entry `crates/core/src/builder/mod.rs`
  (`build` returns `serde_json::Value`); `crates/core/src/lib.rs` exports.
- WASM component: `wit/compiler.wit`, `crates/component/src/lib.rs` (implements the
  exported `compile` interface; `emit_ir` serialises builder Value).
- Docs: `docs/content/CLI.md` does not exist yet — create it with collection frontmatter
  (`title`, `description`, `group: Reference`, `order: 4`, matching
  `docs/src/content.config.ts`); update the WIT snippet/boundary sentence in
  `docs/content/ADAPTERS.md` for the new export.
- Goldens compatibility gate: `scripts/compare.py` runs `--compat --emit-ir` and compares
  byte-for-byte against `testdata/golden/*.ir.json`.

## Rules

1. **Allowed files.** Touch only:
   - `crates/cli/src/cli.rs`, `crates/cli/tests/cli.rs`, and a new/extended integration test
     under `crates/cli/tests/` (e.g. `from_ir.rs` or extend `types.rs` if needed);
   - `crates/core/src/ir.rs`, `crates/core/src/lib.rs` (IR version field / `from_ir`
     helper only; prefer keeping the deserialise+codegen path in cli/core without changing
     builder semantics);
   - `crates/component/src/lib.rs`, `wit/compiler.wit`;
   - `docs/content/CLI.md` (new), `docs/content/ADAPTERS.md` (WIT snippet/boundary only);
   - README/spec wording only if the bean requires it; do not touch other docs.
   Do not touch `.beans/**`, `scripts/check.sh`, `scripts/check-types.sh`,
   `testdata/golden/**`, `testdata/components/**`, other adapters, or
   `adapters/python/mitosis_rs/mitosis_rs_component.{wasm,source}` (gate step 4 NOTE is
   expected on branch; never refresh/merge artifacts).
2. **Acceptance (strict).**
   - `--from-ir <file>` and `--from-ir -` (stdin) deserialise `ir::Component`, then run
     the same codegen path `-t <target>` uses for source input (stdout and `--out-dir`,
     `--emit-types` where target supports it, usage errors consistent). Same flags compose:
     `--from-ir x.json -t vue --out-dir out`.
   - Malformed IR (bad JSON, missing/wrong-typed field, unknown/new future version if
     version is present) fails with a non-zero exit and a message naming the offending
     field/JSON location — not just raw serde line/column. Missing file/IO errors behave
     like other input errors.
   - Version field: standard `--emit-ir` output carries a machine-readable `version`
     (choose e.g. numeric `1` and document it); `--from-ir` refuses an unknown version
     with a clear error. **Compat invariant:** `--compat --emit-ir` output compared by
     `scripts/compare.py` to `testdata/golden/*.ir.json` must stay byte-identical, so
     either omit version in compat mode or use a shape that keeps golden comparison
     identical — verify `scripts/compare.py` passes.
   - **Round-trip acceptance:** for every fixture in `testdata` (at least every valid
     `.lite.tsx` component fixture; include golden components, components/, typed/,
     typed-targets/, transpile/ etc. where parseable), `--emit-ir` then
     `--from-ir -t X` must produce output **byte-identical** to `-t X` from source for
     all 21 targets. Add a regression test/script under the allowed test files that
     exercises this across the real fixtures and all 21 targets (stdout and/or out-dir);
     a difference is a finding — if IR does not carry what codegen needs (e.g. some
     codegen reads attributes not present in serialised IR), fix the IR serialisation or
     report the specific gap; do not normalise output.
   - WASM component exposes the same entry: add a WIT export (e.g.
     `compile-ir: func(ir: string, path: string, target: string) -> result<string, string>`)
     implemented in `crates/component/src/lib.rs` using the same deserialise/version-check
     + codegen path and matching CLI standard-output newline shape; keep existing
     `compile`/`compile-project`/`emit-ir`/`targets` signatures working. Update
     `docs/content/ADAPTERS.md` WIT snippet and boundary sentence.
   - Docs: `docs/content/CLI.md` documents the pair `--emit-ir` / `--from-ir`, flags that
     compose, error behavior, and names the version field/value.
3. **Gate:** `env -u CARGO_TARGET_DIR ./scripts/check.sh` must be green all 7 steps
   (step 4 NOTE expected off main; type checks require repo-local target/debug binaries,
   so use `env -u CARGO_TARGET_DIR`). Also run `cd docs && npm run build` and report page
   count/exit. Recorded goldens stay byte-identical; if any golden changes stop and report
   instead of regenerating. Paste gate step summaries and round-trip result numbers.
4. **Commit** English conventional prefix (`feat(cli):` / `feat(core):` / `docs:`), bean id
   in body, do not push. Run `git merge main` before reporting; conflicts stop/report.

## Report

Call horch done with one short paragraph, no backticks/$(): what `--from-ir` accepts,
version field/value and compat behavior, exact error examples, round-trip fixture/target
counts, WASM export name, docs created/updated, gate numbers and docs build.
