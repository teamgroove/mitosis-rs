# Lane vue-emitter-spike-guab — Blood Vue emitter spike (guab)

## Why

Answers one question: can Blood host compiler code at all? Port `crates/core/src/codegen/vue.rs`
to Blood only — no parser, no IR, no other target. Input is the IR JSON printed by
`mitosis-rs --emit-ir`; output is the Vue component. Read the bean: `beans show mitosis-rs-guab`.
This is a measurement, not a merge-gated product; partial byte parity is a finding and must be
reported honestly (outcome may be "do not port").

## Read with lean-ctx — mandatory

Use ctx_read / ctx_multi_read for files, ctx_search for searches, ctx_shell for build/test
summaries, ctx_delta for large diffs, codegraph_explore first for structural questions, raw
grep only bounded if ctx cannot answer; in opencode tools hang off execute; run codegraph
sync after edits. If no ctx tools exist, stop and report.

## Blood skill — mandatory before any .blood edit

Read the installed skill `/home/agents/.config/opencode/skills/blood/SKILL.md` (or via the
opencode `blood` skill) before writing Blood. Its rules apply: `blood pkg search` /
`blood map --sig` before hand-rolling helpers, `pub`/`priv`, no `let mut`, no `match (try f())`,
`blood test` inner loop, finish with `blood check` + `blood lint` (and `blood build` if a
binary is needed). Toolchain verified on this host: `blood 0.0.28` at `~/.local/bin/blood`,
Clang 16+ available. If `blood` is missing, stop and report instead of substituting.

## Where the code is

- Source to port: `crates/core/src/codegen/vue.rs` (and any helper it calls in
  `crates/core/src/codegen/css.rs` / shared modules — read them; reproducing needed helper
  logic inside the spike is allowed, changing Rust is not).
- IR contract and inputs: `crates/core/src/ir.rs`, `testdata/golden/{button,counter,form,list,repro,slots}.ir.json`
  and matching `.lite.tsx`; there are 6 Vue goldens (`testdata/golden/*.vue.txt`).
- Rust CLI reference emitter: `target/debug/mitosis-rs` (build with
  `env -u CARGO_TARGET_DIR cargo build --locked -p mitosis-rs-cli` if absent). Standard
  `-t vue <source>` stdout is the byte reference; `--emit-ir <source>` produces the IR JSON
  input. (Standard `--emit-ir` may gain a version field from parallel bean 9c05; the Blood
  emitter should ignore/accept extra root `version` field and read the rest of the IR.)
- New Blood package directory: `blood/vue-emitter/` (choose Blood's package layout; add an
  internal `.gitignore` for build artifacts if needed instead of touching root `.gitignore`).

## Rules

1. **Allowed files.** Create/touch only new files under `blood/vue-emitter/**` (package
   manifest/source/tests, compare script, `REPORT.md`). Do NOT modify Rust code, core, CLI,
   `scripts/*`, `docs/**`, `.github/**`, `.beans/**`, `testdata/**`, or adapters. Existing
   goldens are read-only. If you need a path outside `blood/vue-emitter/`, ask the
   coordinator instead of widening scope.
2. **Deliverable.**
   - Blood package under `blood/vue-emitter/` implementing the Vue emitter from IR JSON to
     Vue source (port `vue.rs`; keep behavior/structure as faithful as useful; document
     unsupported branches explicitly if partial). No parser/IR/other target.
   - A reproducible compare script or Blood test (inside `blood/vue-emitter/`) that for every
     Vue golden (`button`, `counter`, `form`, `list`, `repro`, `slots`): obtains IR JSON
     (`mitosis-rs --emit-ir <fixture>`), runs the Blood emitter, runs the Rust reference
     (`mitosis-rs -t vue <fixture>`), compares stdout bytes exactly (including trailing
     newline), and prints one line per fixture (identical/differ, with sizes or first diff).
     Also note relation of Rust CLI standard output to the checked-in `.vue.txt` golden
     (compat vs standard) so the reference is unambiguous.
   - `REPORT.md` in the package with: count of Vue goldens byte-identical (X/6, names and
     differing byte details/names of any that differ), how much of `vue.rs` (lines/features)
     had to be reproduced, what Blood made easier, what it made harder, and whether a full
     port would be maintainable (honest verdict, may be "do not port"). Numbers from a
     command you ran, no estimates presented as measurements.
   - `blood check blood/vue-emitter` and `blood lint blood/vue-emitter` clean; `blood test`
     in the package passes (or report exact failure if Blood itself blocks an acceptance
     item; do not fake it). Do not add the spike to `scripts/check.sh` (measurement only).
3. **Gate/regression.** `env -u CARGO_TARGET_DIR ./scripts/check.sh` remains green if you
   run it (should be untouched by this lane; report if any baseline failure). Goldens
   byte-identical; never regenerate them.
4. **Commit** English conventional prefix (`spike(blood):` / `docs(blood):`), bean id in
   body, do not push. Run `git merge main` before reporting; conflicts stop/report.

## Report

Call horch done with one short paragraph, no backticks/$(): package path, emitter scope,
blood check/lint/test results, per-golden byte comparison count/details (X/6 identical and
which differ), and the maintainability verdict from REPORT.md.
