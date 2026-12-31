# Review guab vue-emitter-spike-guab

- lane: feat/vue-emitter-spike-guab (tip 56b0b99) → not merged
- range: git diff main...feat/vue-emitter-spike-guab      (files touched: 10)
- reviewer: fresh general subagent, read-only (wrote only this file)
- date: 2026-12-31T21:15Z

## Gate, run by the reviewer itself

All commands run from the lane worktree `/home/agents/workspace/projects/mitosis-rs-wt/vue-emitter-spike-guab`.

| step | command | result |
|---|---|---|
| build | `env -u CARGO_TARGET_DIR ./scripts/check.sh` (step 0/7) | ok |
| test | `env -u CARGO_TARGET_DIR ./scripts/check.sh` (step 1/7) | 267 tests, 267 pass, 0 fail |
| clippy | `env -u CARGO_TARGET_DIR ./scripts/check.sh` (step 2/7) | ok, 0 warnings with `-D warnings` |
| goldens | `env -u CARGO_TARGET_DIR ./scripts/check.sh` (step 3/7) | 36/36 identical (6 fixtures × 6 targets) |
| blood check | `blood check .` (cwd `blood/vue-emitter`) | ok |
| blood lint | `blood lint .` (cwd `blood/vue-emitter`) | ok, 0 findings |
| blood test | `BLOOD_NO_VERDICT_CACHE=1 blood test .` (cwd `blood/vue-emitter`) | 3 listed, 3 executed, 3 passed, 0 failed, 0 skipped, 0 refused |
| compare | `./blood/vue-emitter/compare.sh` | standard stdout 6/6 identical, `--compat` 6/6 identical, Rust compat == golden 6/6, Blood compat == golden 6/6; exit 0 |

`check.sh` printed `GREEN — mergeable.` (step 4/7 bundled component matches current source: OK; step 5/7 type declarations check OK; step 6/7 no machine-local paths in 62 published files OK). Blood 0.0.28 is at `~/.local/bin/blood` (not on default PATH; placed on PATH for the run). `git status --porcelain` was clean before and after the runs.

Per-fixture compare output (fresh `--emit-ir` IR, Rust CLI stdout reference):

- button: identical (rust=261B blood=261B); compat-identical (blood-compat=311B); std!=golden(compat-golden) (golden=311B)
- counter: identical (rust=557B blood=557B); compat-identical (blood-compat=651B); std!=golden(compat-golden) (golden=651B)
- form: identical (rust=299B blood=299B); compat-identical (blood-compat=319B); std!=golden(compat-golden) (golden=319B)
- list: identical (rust=357B blood=357B); compat-identical (blood-compat=345B); std!=golden(compat-golden) (golden=345B)
- repro: identical (rust=494B blood=494B); compat-identical (blood-compat=418B); std!=golden(compat-golden) (golden=418B)
- slots: identical (rust=189B blood=189B); compat-identical (blood-compat=173B); std!=golden(compat-golden) (golden=173B)

Independent `cmp` of `.build/tmp/<name>.blood.compat` and `.rust.compat` against `testdata/golden/<name>.vue.txt` confirmed 6/6 for both. The six golden files are indeed `--compat` output, not standard CLI output.

## Acceptance (from the bean)

- [x] Blood package `blood/vue-emitter` ports `crates/core/src/codegen/vue.rs` only (no parser/IR/other target) — new Blood package only (`package.blood`, `main.blood`, `emitter.blood`, `css.blood`, `json.blood`, tests, compare script, REPORT); no parser/IR/other target implementations. Required CSS/JSON helper subsets were reproduced inside the package as the spec allows.
- [x] Every Vue golden compared byte-identically against the Rust emitter; partial result allowed but reported — `compare.sh` uses fresh `mitosis-rs --emit-ir <fixture>`, real Rust `mitosis-rs -t vue <fixture>` stdout, Blood stdin→stdout, exact `cmp -s`, no fixture filtering; exits 1 unless standard and `--compat` are both 6/6. Reviewer run: 6/6 standard and 6/6 `--compat`, exit 0. All 6 goldens are byte-identical in `--compat` mode and match checked-in goldens; standard CLI output differs from the compat goldens as documented.
- [x] `blood check`, `blood lint`, `blood test` clean from the package directory — check ok, lint 0 findings, fresh test run 3/3 passed, 0 skipped/refused. `blood test . --list` shows the 3 tests; `BLOOD_NO_VERDICT_CACHE=1` executed all 3 (no hidden skips).
- [x] REPORT.md counts, names, reproduction scope, easier/harder, maintainability, and partial branches are honest — claims verified by commands: `vue.rs` 2386 lines total / 2214 before `#[cfg(test)]` (test attr line 2215), `css.rs` 1353 / 768 before tests; Blood lines 2577+594+237+63+5 = 3476; function counts 90 (`emitter.blood`), 28 (`css.blood`), 22 (`json.blood`) match `fn ` declaration counts. Unported branches explicitly listed (typed prop interfaces/`options.types`, `.context.lite` context module emission, pre-dispatch transforms outside `vue.rs`, unused CSS helpers); none of those symbols exist in the Blood code, and no TODO/stub/unimplemented markers or silent stubs were found. Implemented standard/compat paths are substantive (provide/inject, refs, state/computed/methods, hooks, CSS, imports, modern/compat template and script rewriting).
- [x] Scope and provenance — diff is exactly 10 added files under `blood/vue-emitter/**` (3645 insertions); no edits to Rust, scripts, docs, goldens, components, `.beans`, `.github`, or adapters. `.gitignore` ignores `/.build/`; `git ls-files` shows only the 10 intended files; no tracked build artifacts. `testdata/golden` and `testdata/components` unchanged vs `main`. No secrets, network URLs, or personal paths in committed package files. `env -u CARGO_TARGET_DIR ./scripts/check.sh` is green.

## Findings

- None.

## VERDICT: pass

The spike delivers a scoped, honest Blood Vue emitter with verified 6/6 byte parity in both standard and compat modes, clean Blood checks/tests, documented limits, and a green repository gate.
