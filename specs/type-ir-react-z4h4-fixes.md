# Lane type-ir-react-z4h4 fixes — usable React .d.ts against emitted .tsx (z4h4)

## Why

The fresh review of feat/type-ir-react-z4h4 failed:
`reviews/z4h4-type-ir-react-z4h4.md`. IR/parser/shared emitter/gate/compat are good, but
the React `.d.ts` sidecar is shadowed by emitted `.tsx` (TypeScript resolves `.tsx`
before `.d.ts`), so the exact strict tsc acceptance fails against emitted `.tsx`
(positive has TS7006, wrong-prop usage yields 0 TS2322). Fix in the same lane
worktree/branch. Bean: `mitosis-rs-z4h4`.

## Read with lean-ctx — mandatory

Use ctx_read / ctx_multi_read, ctx_search, ctx_shell summary, ctx_delta, codegraph first
for structural questions, raw grep only bounded if ctx cannot answer; tools hang off
execute in opencode; run codegraph sync after edits. If no ctx tools, stop/report.

## Findings to fix

1. **P1 `.d.ts` unusable next to emitted `.tsx` / strict tsc acceptance fails.**
   Build with `types: true` + `options.react.typescript: true` emits `<stem>.tsx` and
   `<stem>.d.ts` side-by-side; TS module resolution prefers `.tsx` over `.d.ts`, so
   consumers importing `./card` get untyped props; exact
   `npx -y -p typescript@5 tsc --noEmit --strict` on the positive fixture exits 2 with
   TS7006 in emitted `.tsx` and a wrong-prop consumer has 0 TS2322. Make the acceptance
   actually pass against the emitted component: e.g. emit the component in a form whose
   public module resolves to the typed declaration (separate implementation file /
   declaration-first layout or `.jsx` + `.d.ts` with `.tsx` path handled) and/or make the
   standard-mode emitted `.tsx` type-correct with typed props from the shared emitter.
   Do not regress compat output (compat never selects types); do not weaken tests.
2. **P2 `scripts/check-types.sh`/CI never exercises emitted `.tsx`; wrong-usage count
   too loose.** Extend script/CI to build the fixture via `crates/build` with
   `options.react.typescript: true` and run the exact npx tsc command on the emitted
   `.tsx` + sidecar + a wrong-prop consumer, asserting positive exit 0 and negative
   failure contains TS2322 (not just any TS error). Keep exit 77 BLOCKED visible warning.
3. **P3 `T | null` loses null.** `builder/mod.rs` `union_prop_type` skips TSNullKeyword
   like undefined while `allows_undefined` only marks undefined/void optional, so
   `label: string | null` becomes required string. Preserve `null` in the union or map to
   `Any`/optional as honest fallback; add test.
4. **P3 global `types: true` with unsupported target silently skips.** `build.rs`
   `sidecar_requested` only errors for per-target `options.<target>.types`; global
   `types: true` with svelte-only should error naming target/file (or emit supported?)
   consistent with contract; add test.

## Allowed files and rules

1. **Allowed files:** `crates/core/src/builder/mod.rs` (type parsing/union fix only),
   `crates/core/src/ir.rs` (types IR only), `crates/core/src/codegen/types.rs`,
   `crates/core/src/codegen/mod.rs`, `crates/core/src/codegen/react.rs` (typed standard
   emission/signature only if needed), `crates/cli/src/cli.rs`,
   `crates/build/src/build.rs`, new tests/fixtures under `crates/core/tests/`,
   `crates/build/tests/`, `crates/cli/tests/`, `testdata/typed/**`,
   `testdata/project-types/**`, `scripts/check-types.sh`,
   `.github/workflows/release.yml` type-check step only. Do not touch docs (coordinator
   updates after merge; report wording), `.beans/**`, `scripts/check.sh`,
   `testdata/golden/**`, `testdata/components/**`, existing challenge fixtures,
   adapters/python artifact (never refresh/merge; branch gate step4 NOTE expected).
2. **Acceptance:** exact `npx -y -p typescript@5 tsc --noEmit --strict` against the emitted
   `.tsx` fixture passes positive (exit 0) and wrong-prop usage fails with TS2322;
   TypeScript unreachable -> BLOCKED (exit 77 in script, visible workflow warning), never
   drop acceptance. All three typed components verified; untyped `any` header preserved;
   compat bytes identical; goldens byte-identical; `./scripts/check.sh` 6 steps green.
   Use fresh `CARGO_TARGET_DIR=/tmp/opencode/cargo-target-review-z4h4` if shared cache
   has stale paths. Paste all results and exact tsc/script commands with exit codes.
3. **Commit** English conventional prefix, mention `mitosis-rs-z4h4`, do not push. Run
   `git merge main` before reporting; conflicts stop and report.

## Report

Call horch done with one short paragraph, no backticks/$(): chosen layout/emission fix
and why tsc resolves typed declaration, exact positive/negative tsc results, script/CI
changes, T|null and global target errors, compat/golden proof, check.sh numbers.
