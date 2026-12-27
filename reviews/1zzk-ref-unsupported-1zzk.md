# Review 1zzk ref-unsupported-1zzk

- lane: feat/ref-unsupported-1zzk → not merged
- range: git diff main...feat/ref-unsupported-1zzk      (files touched: 9)
- reviewer: fresh general subagent, read-only (except this review file)
- date: 2026-12-27T02:40Z

## Gate, run by the reviewer itself

Worktree: `/home/agents/workspace/projects/mitosis-rs-wt/ref-unsupported-1zzk` at tip `81863e0` (worker commit `1304402` + merge main `81863e0`). `./scripts/check.sh .` exited 0 with `GREEN — mergeable.`

| step | command | result |
|---|---|---|
| build | cargo build --workspace --locked --bins | ok |
| test | cargo test --workspace | 160 tests, 160 pass, 0 fail |
| clippy | ./scripts/clippy.sh | ok (0 warnings, `-D warnings`) |
| goldens | python3 scripts/compare.py | 36/36 identical (6 IR + 30 target outputs) |

Additional verification:
- `./scripts/validity.sh` exited 0: `38 components × 15 targets checked (608 cases, 0 errors; not checked, own syntax: marko)`. The previously noted `media-query-dynamic` svelte error is not present on this tip.
- `git status --porcelain` in the lane worktree was clean before and after all checks.
- `diff -rq` against main's `testdata/golden` and `testdata/components`: both exit 0 (byte-identical).
- `git diff main...HEAD -- testdata/challenges/use-ref.lite.tsx testdata/challenges/forward-ref.lite.tsx`: empty.
- `1304402` touches only the 9 allowed `crates/core/src/codegen/*.rs` files; merge `81863e0` introduces no extra branch delta outside those files. No artifacts, secrets, or machine-local paths in the delta.

## Acceptance (from the bean)

- [x] Unsupported targets emit no dangling `ref`/`inputRef` identifiers and no invalid attributes — inspected actual CLI output of `testdata/challenges/use-ref.lite.tsx` and `forward-ref.lite.tsx` for all nine targets; all exit 0, none contains `data-ref`, `undefined-inputRef`, `ref={...}`, or an unresolved ref identifier. Behavior: html emits `const inputRef/ref = { current: null };` inside the script IIFE and drops `ref`; angular emits `inputRef: any = { current: null };` / `ref: any = { current: null };` fields, rewrites body references to `this.inputRef`, drops attr ref; qwik emits `const inputRef/ref = { current: null };` (helper `focus` receives `inputRef` as parameter) and drops ref prop; stencil emits module-level `const inputRef/ref: any = { current: null };` and drops ref attr; marko assigns `this.inputRef/this.ref = { current: null };` in `onCreate` and rewrites refs to `this.` and drops ref attr; swift rewrites ref uses to `Optional<Any>.none` safe no-op, drops ref attr; webcomponent emits module-level `const inputRef/ref = { current: null };` and drops `data-ref`; template emits `const inputRef/ref = { current: null };` inside the template function and drops ref attr; liquid strips ref bindings and bindings mentioning ref names, emitting neither stubs nor dangling identifiers.
- [x] Safe no-op/valid fallback or explicit clear unsupported-target error, consistent per target — each target uses its established syntax for `{ current: null }` stubs (or liquid's binding removal / swift's `Optional<Any>.none` no-op) and never emits a DOM ref attribute. Swift output avoids any `inputRef`/`ref.current` identifier.
- [x] Unit tests added for `useRef` and `forwardRef` on all nine targets — `codegen::{angular,html,qwik,stencil,marko,swift,webcomponent,template,liquid}::tests::use_ref_and_forward_ref_emit_*`, all pass in the gate.
- [x] `use-ref` / `forward-ref` fixtures unchanged; existing goldens byte-identical — verified via git diff and recursive directory diff against main; compare.py 36/36 ok.
- [x] Scope limited to allowed 9 files under `crates/core/src/codegen/`; no edits to `ir.rs`, `builder/mod.rs`, `codegen/mod.rs`, other codegen targets, docs, beans, scripts, or goldens — verified by `git diff --name-status main...HEAD`. Docs update is coordinator-owned post-merge; branch correctly leaves docs untouched.
- [x] Gate green in the reviewer's own run — `./scripts/check.sh .` exit 0, plus validity 608 cases / 0 errors.

## Findings

- None. No P1/P2/P3 issues found. Docs wording note: the nine targets provide no-op ref stubs (or strip ref bindings for liquid, `Optional<Any>.none` for swift) rather than real DOM ref binding; liquid and swift intentionally emit no stubs.

## VERDICT: pass

The lane stays within its 9 allowed files, removes all dangling refs/attributes across the nine unsupported targets with tested per-target no-ops, leaves fixtures and goldens unchanged, and passes the full gate plus validity with zero errors.
