# Review 15zu docs-followups-15zu

- lane: feat/docs-followups-15zu → not merged
- range: git diff main...feat/docs-followups-15zu      (files touched: 4)
- reviewer: fresh general subagent, read-only except this file
- date: 2026-12-29T15:10Z UTC

## Gate, run by the reviewer itself

Worktree: `/home/agents/workspace/projects/mitosis-rs-wt/docs-followups-15zu`, tip `4a50503`.

| step | command | result |
|---|---|---|
| 0/7 build binaries | `env -u CARGO_TARGET_DIR ./scripts/check.sh` | ok (dev binaries built) |
| 1/7 test | `cargo test --workspace` | 262 tests, 262 pass, 0 fail (0 ignored) |
| 2/7 clippy | `./scripts/clippy.sh` | ok, 0 warnings with `-D warnings` |
| 3/7 goldens | golden comparison | 36/36 identical (IR, react, svelte, vue, html, solid × button/counter/form/list/repro/slots) |
| 4/7 bundled Python component | fingerprint check | ok: matches current source (3e6539f89193) |
| 5/7 emitted types type-check | tsc / vue-tsc / svelte-check matrix | ok: all 20 accept/reject cases as expected |
| 6/7 no machine-local paths | published-content check | ok: 122 published files |
| docs build | `cd docs && npm run build` | exit 0, 14 pages built |

`git status --porcelain` before and after the gate/build: empty.
`git diff --quiet main -- testdata/golden testdata/components`: exit 0 (unchanged).

## Acceptance (from the beans)

- [x] 15zu: ARCHITECTURE.md crate diagram draws `crates/edge` as its own box with arrow to `crates/core` — verified in `docs/content/ARCHITECTURE.md`: separate `crates/edge / mitosis-edge` box with `----->` to core; cli/build/component/validate each also have their own boxes and arrows to core, no stray arrow under the cli column.
- [x] ey5e: IR extra-map sentence qualified — ARCHITECTURE.md now states camelCase serde names, lists the eight structs carrying `extra` (`Component`, `Node`, `Binding`, `StateProperty`, `Meta`, `Scope`, `Context`, `Hooks`) with `#[serde(flatten)]`, and says `Types` and `PropField` are fixed camelCase shapes without a flattened extra map. Verified against `crates/core/src/ir.rs`: those eight have `pub extra: Map<String, Value>` with flatten; `Types` and `PropField` do not.
- [x] hy8e: BUILD.md says six workspace crates accurately — `docs/content/BUILD.md` says "six crates" and lists core, cli, build, component, validate, edge with artifacts/responsibilities; matches `Cargo.toml` members (6) and `ls crates`.
- [x] 6xjf: validate target list covers 21 targets — `crates/validate/src/lib.rs` replaces the 16-entry duplicate with `pub use mitosis_rs_core::codegen::TARGETS;`; core `TARGETS` has 21 entries including alpine/liquid/mitosis/swift/template. New regression tests in `crates/validate/tests/regression.rs`: `targets_match_core_codegen_list` asserts `TARGETS == mitosis_rs_core::codegen::TARGETS`, `len() == 21`, and presence of the five missing targets; `unknown_target_is_reported` asserts `validate_output("no-such-target", ...)` returns `["no validity check for target no-such-target"]`.
  - `./target/debug/mitosis-rs --list` exits 0 with 21 targets.
  - `./target/debug/mitosis-rs -t nope testdata/components/counter.lite.tsx` exits 2, prints `unknown target: nope (known: <all 21>)`.
  - `./target/debug/mitosis-rs-validate -t nope /dev/null` exits 2, lists all 21 known targets; `--help` documents `[--target TARGET] FILE...` (validate binary has no `--list` option; `--list` belongs to `mitosis-rs`, pre-existing and unchanged in this lane).
  - `./target/debug/mitosis-rs-validate -t marko testdata/components/counter.lite.tsx` reports "not checked, own syntax: marko", matching ARCHITECTURE.md's skipped-target wording (`NICHT_JS_GEPRUEFT` is exactly marko/alpine/liquid/swift/mitosis/template and `validate_output` returns `UEBERSPRUNGEN` for them).
  - ARCHITECTURE.md Validity gate and "Add a target" rows updated to say validate re-exports core `TARGETS` and skip behavior matches implementation.

Scope: only 4 files touched — `crates/validate/src/lib.rs`, `crates/validate/tests/regression.rs`, `docs/content/ARCHITECTURE.md`, `docs/content/BUILD.md`. No Cargo.toml, other crates, docs, `.beans`, scripts, `testdata`, adapters, or secrets; no build artifacts tracked (`git status` clean).

## Findings

- None (no P1/P2/P3).

## VERDICT: pass

All four bean fixes verified against the code, scope is clean with unchanged goldens, and the independent gate plus docs build passed (262/262 tests, 0 clippy warnings, 36/36 goldens, 14 pages).
