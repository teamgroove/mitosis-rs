# Lane docs-followups-15zu — architecture/docs and validate target follow-ups

## Why

Four P3 follow-up beans from the architecture docs review are still todo:
`mitosis-rs-15zu` (crate diagram edge box ambiguous), `mitosis-rs-ey5e` (IR extra-map
sentence overstates), `mitosis-rs-hy8e` (BUILD.md still says three crates), and
`mitosis-rs-6xjf` (validate TARGETS has 16 entries missing alpine/liquid/mitosis/swift/
template). Read all four bean bodies with `beans show <id>`.

## Read with lean-ctx — mandatory

Use ctx_read / ctx_multi_read, ctx_search, ctx_shell summary, ctx_delta, codegraph first
for structural questions, raw grep bounded only if ctx cannot answer; in opencode tools
hang off execute; run codegraph sync after edits. If no ctx tools, stop and report.

## Where the code is

- `docs/content/ARCHITECTURE.md` (diagrams/IR wording), `docs/content/BUILD.md` (crate
  count/text).
- `crates/validate/src/lib.rs` (`TARGETS`, validate CLI/tests) — check if it can import
  `mitosis_rs_core::codegen::TARGETS` or must stay duplicate; read crate dependency.
- Docs build: `cd docs && npm run build`.

## Rules

1. **Allowed files.** Touch only `docs/content/ARCHITECTURE.md`, `docs/content/BUILD.md`,
   `crates/validate/src/lib.rs`, `crates/validate/tests/regression.rs` (or new test in
   crates/validate/tests), and `crates/validate/Cargo.toml` only if adding a core
   dependency is required (core already likely dependency). Do not touch other crates,
   docs order/frontmatter, `.beans/**`, `scripts/check.sh`, `testdata/**`, adapters
   artifact.
2. **Acceptance.**
   - `15zu`: crate structure diagram in ARCHITECTURE.md draws `crates/edge` as its own
     box with arrow to core (no ambiguous arrow under cli column).
   - `ey5e`: qualify IR sentence that Types/PropField do not preserve unknown fields in
     flattened extra maps.
   - `hy8e`: BUILD.md says six workspace crates (core, cli, build, component, validate,
     edge) accurately.
   - `6xjf`: validate target list covers the 21 targets from core `codegen::TARGETS`
     (consolidate by using core TARGETS if dependency allows, or update list and add a
     regression test/check against core list); `validate --list` / unknown target behavior
     consistent; architecture page wording matches actual behavior.
   - `env -u CARGO_TARGET_DIR ./scripts/check.sh` 7 steps green; `cd docs && npm run
     build` exit 0; goldens byte-identical (if golden changes stop/report); report paths
     verified.
3. **Commit** English conventional prefix (`docs:` / `fix(validate):`), mention bean ids,
   do not push. Run `git merge main` before reporting; conflicts stop/report.

## Report

Call horch done with one short paragraph, no backticks/$(): what changed for each of the
four beans, validate target verification, docs build and check.sh numbers.
