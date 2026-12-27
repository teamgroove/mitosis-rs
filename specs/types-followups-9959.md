# Lane types-followups-9959 — Angular sidecar shape and extra type fixtures (9959, jha6)

## Why

Two P3 follow-up beans from the qtk8 review are still todo: `mitosis-rs-9959`
(Angular sidecar class shape diverges from emitted class) and `mitosis-rs-jha6` (add
checked fixtures for Vue `withDefaults` and Solid project-build `.tsx` tsc path). Read
both bean bodies with `beans show <id>`.

## Read with lean-ctx — mandatory

Use ctx_read / ctx_multi_read for files, ctx_search for searches, ctx_shell for build/test
summaries, ctx_delta for large diffs, codegraph_explore first for structural questions,
raw grep only bounded if ctx cannot answer; in opencode tools hang off execute; run
codegraph sync after edits. If no ctx tools, stop and report.

## Where the code is

- Shared declaration emitters: `crates/core/src/codegen/types.rs` (Angular sidecar class
  fields / props contract) and `angular.rs` type emission.
- Type check script/CI: `scripts/check-types.sh`, `.github/workflows/release.yml`.
- Fixtures/tests: `testdata/typed-targets/**`, `crates/core/tests/type_emission.rs`,
  `crates/build/tests/type_emission.rs`, `crates/cli/tests/types.rs`.

## Rules

1. **Allowed files.** Touch only `crates/core/src/codegen/types.rs` and
   `crates/core/src/codegen/angular.rs` (Angular declaration sidecar shape only, if
   changing it), `scripts/check-types.sh`, new fixtures under
   `testdata/typed-targets/**` (existing `profile.lite.tsx` stays unchanged; add new
   Vue-defaults fixture if needed), and existing type-emission tests under
   `crates/core/tests/type_emission.rs` / `crates/build/tests/type_emission.rs`.
   Do not touch docs (report wording if needed), `.beans/**`, `scripts/check.sh`,
   `testdata/golden/**`, `testdata/components/**`, adapters/python artifact (gate step 5
   NOTE expected on branch; never refresh/merge it).
2. **Acceptance.**
   - `9959`: Angular `.d.ts` sidecar should describe the props contract honestly: do not
     declare `onSave` as `(...args:any[])=>any` or `children?: any` when emitted Angular
     class has `@Output() onSave = new EventEmitter<any>()` and no children member; omit
     outputs/children from sidecar class fields or clearly make sidecar props-only.
     Add/adjust test asserting Angular sidecar shape matches emitted class semantics and
     still type-checks positive+negative.
   - `jha6`: add checked-in fixture/check coverage for Vue `withDefaults` branch and for
     Solid project-build `.tsx` path compiled by `tsc --noEmit --strict` (not only CLI
     `.jsx`+.d.ts). Extend multi-target fixture or add new fixture under
     `testdata/typed-targets/` and `scripts/check-types.sh` validation with positive
     valid usage and wrong-usage negative. Keep existing Vue/Svelte/Angular/React/Solid
     checks green and exit 77 BLOCKED visible-warning behavior.
3. **Gate:** `env -u CARGO_TARGET_DIR ./scripts/check.sh` (or plain `./scripts/check.sh`
   if no CARGO_TARGET_DIR) must be green all 7 steps incl type checks. If shared
   CARGO_TARGET_DIR stale paths, use fresh target dir and unset for check-types if
   needed; paste step results. Existing goldens byte-identical; compat unchanged.
4. **Commit** English conventional prefix (`fix(core):` / `test(types):`), mention both
   bean ids, do not push. Run `git merge main` before reporting; conflicts stop/report.

## Report

Call horch done with one short paragraph, no backticks/$(): Angular sidecar change,
new fixtures/script checks and exact toolchain results, gate numbers.
