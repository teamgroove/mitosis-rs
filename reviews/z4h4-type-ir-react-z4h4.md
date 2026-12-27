# Review z4h4 type-ir-react-z4h4

- lane: feat/type-ir-react-z4h4 → not merged
- range: git diff main...feat/type-ir-react-z4h4      (files touched: 18)
- reviewer: fresh general subagent, read-only (wrote only this file)
- date: 2026-12-27T06:10Z

## Gate, run by the reviewer itself

Command: `CARGO_TARGET_DIR=/tmp/opencode/cargo-target-review-z4h4 ./scripts/check.sh` in
`/home/agents/workspace/projects/mitosis-rs-wt/type-ir-react-z4h4` (fresh target dir; git status
clean before and after; overall exit 0, `GREEN — mergeable.`).

| step | command | result |
|---|---|---|
| 0/6 build binaries | `cargo build --workspace --locked --bins` (via check.sh) | ok (fresh compile 27.09s) |
| 1/6 test | `cargo test --workspace` (via check.sh) | 249 tests, 249 pass, 0 fail |
| 2/6 clippy | `./scripts/clippy.sh` via check.sh (`-D warnings`) | ok, 0 warnings |
| 3/6 goldens | `python3 scripts/compare.py` via check.sh | 36/36 identical (IR + react/svelte/vue/html/solid × 6 fixtures), GREEN |
| 4/6 bundled Python component | check.sh step 4 | NOTE: bundled component older than branch core (expected off main) |
| 5/6 machine-local paths | check.sh step 5 | ok: no absolute paths in 60 published files |

Additional checks run by the reviewer:

- `./scripts/check-types.sh`: exit 0; typescript Version 5.9.3; `wrong prop usage rejected: 4
  type error(s)`; prints `prop-type declarations type-check (tsc --noEmit --strict)`.
- BLOCKED path: running `./scripts/check-types.sh` with `PATH` containing no `npx` printed
  `BLOCKED: npx is not available, so typescript@5 cannot be fetched` and exited **77**.
  `.github/workflows/release.yml` catches 77 in the test job, emits `::warning::check-types.sh
  is BLOCKED...`, and exits 0; non-77 failures propagate.
- Compat byte-identity vs a binary freshly built from `git archive main` (main tip 52d890e):
  `--compat` output for testdata/components across react/vue/svelte/html is identical for
  **24/24** artifacts (`diff -r` empty), and `--compat --emit-ir` is identical for **10/10**
  components (6 components + 4 testdata/typed fixtures). `mitosis-rs --compat -t react
  --emit-types ...` exits **1** refusing the flag and writes no sidecar; `-t svelte
  --emit-types` exits **2** naming svelte; `-t react --emit-types --out-dir` exits **0** and
  writes `card.jsx` + `card.d.ts`.
- Protected paths unchanged vs main: `testdata/components`, `testdata/golden`, `.beans`,
  `scripts/check.sh`, `docs` all `git diff --exit-code` clean. No secrets or generated
  artifacts added.

## Acceptance (from the bean)

- [x] Step 0 parser proof on three real components — fixtures/tests prove oxc 0.158 exposes
  props-parameter TS annotation (`card.lite.tsx`, `toggle.lite.tsx`,
  `crates/core/tests/type_emission.rs`), `useMetadata({ props })` (`badge.lite.tsx`), and
  untyped fallback (`plain.lite.tsx`). Chronological "before emitter design" and the lane's
  oxc `TSTypeLiteral` report are only lane-reported; not an artifact in the repo.
- [x] Parser captures public prop surface only — `types_from_params` (first param,
  `TSTypeLiteral` property signatures) and `types_from_metadata` (`useMetadata.props`); no
  state/locals. Annotation wins conflicts; `T | undefined` becomes optional. Metadata props
  are optional.
- [x] IR replaces `Option<Value>` with documented `PropType` enum (`String|Number|Boolean|
  Function|Node|Array(Box)|Object|Literal(Vec<String>)|Ref|Any`), serde-omits absent types;
  existing IR goldens byte-identical (compare.py IR 6/6 ok; `compat` build records no types).
  `Any` is the fallback for named/generic/unknown forms.
- [x] Shared emitter `crates/core/src/codegen/types.rs` holds all `PropType`→TS mapping
  (`render_prop_type`, `emit_declaration`); `codegen/mod.rs` exposes `generate_types`,
  `supports_type_sidecar`, `type_sidecar_path`.
- [x] React sidecar writes `<name>.d.ts` next to the component: header provenance,
  `export interface CardProps { ... }`, `export declare function Card(props: CardProps): any;`,
  `export default Card;`, no React type imports; untyped yields header saying `any` plus
  `export type PlainProps = any;`. (Caveat: alongside a `.tsx` it is shadowed — see P1.)
- [x] `--compat` bytes unchanged; types are a separate artifact and compat never selects them
  — 24/24 compat artifacts + 10/10 compat IR identical to main, CLI refuses `--emit-types`
  with `--compat`, tests assert emitted component output is identical with/without types.
- [ ] Three typed components produce `.d.ts` passing exact `npx -y -p typescript@5 tsc
  --noEmit --strict` **against emitted `.tsx`**, negative wrong-type fails with TS2322 —
  **FAILS against emitted `.tsx`**. In a temp project (card/toggle/badge/plain,
  `types: true`, `options.react.typescript: true`) the build emitted `.tsx` + `.d.ts`. Running
  the exact command with those `.tsx` files in the program: positive exited **2** with
  implicit-any `TS7006` errors in the emitted `.tsx` (11 TS7006 with a minimal React/JSX
  shim); wrong-prop usage exited **2** but had **0 TS2322** — only `TS7006` from the emitted
  component. TypeScript resolves `./card` to `card.tsx` before `card.d.ts`, so the sidecar is
  ignored whenever `.tsx` is present. When the same `.d.ts` files are checked **without** the
  `.tsx` beside them, exact npx command gave positive exit **0**, negative exit **2** with
  exactly **4 TS2322** (`title={42}`, `status="maybe"`, `tags={[1]}`, `variant="tertiary"`).
  The lane's claimed 0/2+4 result matches the `.d.ts`-only / `.jsx` case, not emitted `.tsx`.
- [x] CI test-job step + `scripts/check-types.sh` — step added to `.github/workflows/release.yml`
  `test` job after Python check; script executable, checks emitted types vs components via
  npx `typescript@5`, wrong usage fails, untyped header asserted, exit 77 BLOCKED with visible
  warning in workflow. (It checks CLI-emitted `.jsx`, not build-emitted `.tsx` — P2.)
- [x] Goldens byte-identical; `./scripts/check.sh` 6 steps green (step 4 NOTE expected).

## Findings

- **P1 — `.d.ts` sidecar is unusable next to emitted `.tsx` and fails the stated tsc acceptance.**
  `crates/build/src/build.rs` writes `<stem>.d.ts` beside `<stem>.tsx` when
  `testdata/project-types/mitosis.config.json` has both `types: true` and
  `options.react.typescript: true`. TypeScript module resolution prefers `.tsx` over `.d.ts`,
  so consumers importing `./panel` get the untyped `function Panel(props)` source and none of
  the declared prop types. Measured in temp dir: positive `npx -y -p typescript@5 tsc
  --noEmit --strict` exits 2 with `TS7006` in emitted `.tsx`; wrong-prop usage has **0 TS2322**
  because the `.tsx` shadows the sidecar. This contradicts the acceptance criterion and the
  lane's "positive exit 0, negative exit 2 with 4 TS2322" claim for emitted `.tsx`. Either
  don't emit the `.tsx` next to the `.d.ts` in that mode / route declarations via package types
  or a separate types dir, or emit the component in a form that resolves the declaration first
  (and make the emitted `.tsx` strict-clean if it is intended to be checked).
- **P2 — `scripts/check-types.sh` (and CI) never exercises emitted `.tsx`.** It invokes the CLI
  with `-t react`, which emits `.jsx`, then puts `allowJs: true` `.jsx` in the tsc program so
  they are not type-checked; `"types": []` and no React shim avoid the emitted-component
  strict errors. It therefore returned exit 0 while the acceptance against emitted `.tsx`
  fails. Also its wrong-usage branch only counts any `error TS`, not specifically `TS2322`.
  Extend the script/CI to cover the build's `options.<target>.typescript` `.tsx` output (with
  the resolution/shadowing fixed).
- **P3 — `T | null` loses `null` instead of falling back to `Any`.** In
  `crates/core/src/builder/mod.rs`, `union_prop_type` skips `TSNullKeyword` like
  `undefined`, while `allows_undefined` only marks `undefined`/`void` optional. A required
  prop `label: string | null` becomes required `label: string`, rejecting `null` that the
  source accepts. Either keep `null` in the emitted union (and add `null` to optional/
  union handling) or map the union to `Any` as the honest fallback.
- **P3 — top-level `types: true` silently skips unsupported targets.** `crates/build/src/build.rs`
  only reports an error for per-target `options.<target>.types` (`sidecar_requested`); a global
  `types: true` with `targets: ["svelte"]` writes nothing and reports nothing, contradicting
  the "caller asking for types on another target gets an error" contract. Apply the same
  target check to global `config.types`.

## VERDICT: fail

The IR/parser/emitter design is sound and the gate and compat byte-identity pass, but the
required tsc acceptance against emitted `.tsx` fails (strict errors and `.tsx` shadowing the
`.d.ts`, zero `TS2322` on wrong props), so the lane must be fixed and re-reviewed.
