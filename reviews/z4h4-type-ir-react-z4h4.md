# Review z4h4 type-ir-react-z4h4

- lane: feat/type-ir-react-z4h4 → not merged
- range: git diff main...feat/type-ir-react-z4h4      (files touched: 19)
- reviewer: fresh general subagent, read-only (wrote only this file)
- date: 2026-12-27T06:20Z

## Gate, run by the reviewer itself

Command: `CARGO_TARGET_DIR=/tmp/opencode/cargo-target-review-z4h4 ./scripts/check.sh` in
`/home/agents/workspace/projects/mitosis-rs-wt/type-ir-react-z4h4` (fresh target dir; git status
clean before and after; overall exit 0, `GREEN — mergeable.`).

| step | command | result |
|---|---|---|
| 0/6 build binaries | `cargo build --workspace --locked --bins` (via check.sh) | ok (fresh compile 27.75s) |
| 1/6 test | `cargo test --workspace` (via check.sh) | 253 tests, 253 pass, 0 fail |
| 2/6 clippy | `./scripts/clippy.sh` via check.sh (`-D warnings`) | ok, 0 warnings |
| 3/6 goldens | `python3 scripts/compare.py` via check.sh | 36/36 identical (IR + react/svelte/vue/html/solid × 6 fixtures), GREEN |
| 4/6 bundled Python component | check.sh step 4 | NOTE: bundled component older than branch core (expected off main) |
| 5/6 machine-local paths | check.sh step 5 | ok: no absolute paths in 60 published files |

Additional checks run by the reviewer:

- `./scripts/check-types.sh`: exit 0, typescript Version 5.9.3; output:
  `layout A: emitted .tsx + valid usage accepted (exit 0)`;
  `layout A: wrong prop usage rejected with 3 TS2322 error(s)`;
  `layout B: .jsx + .d.ts + valid usage accepted (exit 0)`;
  `layout B: wrong prop usage rejected with 4 TS2322 error(s)`.
- Independent exact `npx -y -p typescript@5 tsc --noEmit --strict` checks in fresh temp dirs
  (with `@types/react@18` installed outside the repo):
  - **Layout A** (`testdata/project-types` build, `types: true` +
    `options.react.typescript: true`, emitted `.tsx` + `.d.ts` side by side):
    positive consumer exit **0**; wrong-prop consumer exit **2** with exactly **3 TS2322**
    (`heading={42}`, `align="middle"`, `rows={[1]}`). `--listFiles` resolves `panel.tsx` and
    `note.tsx` (not the shadowed `.d.ts`). `panel.tsx` carries `interface PanelProps` with
    `align: "start" | "center"`, `collapsed?: boolean`, `heading: string`,
    `onToggle: (...args: any[]) => any`, `rows: string[]` matching the IR/source types; `note.tsx`
    has `function Note(props: any)` and `note.d.ts` header says props are `any` with
    `export type NoteProps = any;`.
  - **Layout B** (CLI `--emit-types -t react --out-dir`, `.jsx` + `.d.ts`): positive consumer
    exit **0**; wrong-prop consumer exit **2** with exactly **4 TS2322** (`title={42}`,
    `status="maybe"`, `tags={[1]}`, `variant="tertiary"`). `--listFiles` resolves
    `card.d.ts`/`toggle.d.ts`/`badge.d.ts`/`plain.d.ts` and not the `.jsx`; declarations match
    IR (`Card.meta: Record<string, unknown>`, function prop, literal union, `Toggle.items:
    number[]`, optional `selected?: string`, metadata props optional on `Badge`, `PlainProps = any`
    with header saying so).
- BLOCKED path: with a PATH containing no `npx`, `./scripts/check-types.sh` prints
  `BLOCKED: npx is not available, so typescript@5 cannot be fetched` and exits **77**; with an
  empty npm cache and `npm_config_offline=true` it prints `BLOCKED: typescript@5 could not be
  fetched (no network?)` and exits **77**. `.github/workflows/release.yml` catches 77, emits
  `::warning::check-types.sh is BLOCKED...` and exits 0; non-77 failures propagate (checked the
  shell logic: 77 -> 0, 1 -> 1).
- Compat byte-identity vs a fresh binary built from `git archive main` (main tip `ae3c0a8`):
  `--compat` output (stdout+stderr) for `testdata/components` across react/vue/svelte/html is
  identical for **24/24** artifacts; `--compat --emit-ir` is identical for **10/10** inputs
  (6 components + 4 typed fixtures). `--compat -t react --emit-types --out-dir ...` exits **1**
  refusing the flag and writes no output/sidecar; `-t svelte --emit-types` exits **2** naming
  svelte; `-t react --emit-types --out-dir` exits **0** writing `card.jsx` + `card.d.ts`.
  `Options::COMPAT.with_types(true)` is byte-identical to `Options::COMPAT` in tests.
- Global `types: true` with `targets: ["react","svelte"]`: build exits **1**, stderr names
  `src/comp.lite.tsx (svelte): prop-type sidecars are not implemented for this target
  (supported: react)`, and the react target still writes its `.d.ts`.
- `T | null`: test asserts `label: string | null` becomes IR kind `any` and required (not
  optional), while `other: number | undefined` becomes `number` + optional; workspace tests pass.
- Scope/cleanliness: all 19 touched files are within the fix-spec allowed set; protected paths
  (`testdata/golden`, `testdata/components`, `docs`, `.beans`, `scripts/check.sh`) have empty
  `git diff --exit-code` vs main; no generated artifacts or secrets added; worktree `git status`
  clean before/after.

## Acceptance (from the bean)

- [x] Step 0 parser proof on three real components — fixtures/tests prove oxc 0.158 exposes
  props-parameter TS annotation (`card.lite.tsx`, `toggle.lite.tsx`,
  `crates/core/tests/type_emission.rs`), `useMetadata({ props })` (`badge.lite.tsx`), and
  untyped fallback (`plain.lite.tsx`).
- [x] Parser captures public prop surface only — `types_from_params` and
  `types_from_metadata`; no state/locals; annotation wins conflicts; `T | undefined` optional;
  metadata props optional; `T | null` falls back to `Any` rather than dropping `null`.
- [x] IR replaces `Option<Value>` with typed `PropType` enum (`String|Number|Boolean|Function|
  Node|Array(Box)|Object|Literal(Vec<String>)|Ref|Any`), serde-omits absent types; existing IR
  goldens byte-identical (compare.py IR 6/6 ok; compat records no types).
- [x] Shared emitter `crates/core/src/codegen/types.rs` holds all `PropType`→TS mapping
  (`render_prop_type`, `emit_declaration`, `props_interface`, `props_parameter_type`);
  `codegen/mod.rs` exposes `generate_types`, `supports_type_sidecar`, `type_sidecar_path`.
- [x] React sidecar writes `<name>.d.ts` with provenance header, `export interface <Name>Props`,
  `export declare function <Name>(props: <Name>Props): any;`, `export default <Name>;`, no React
  type imports; untyped yields `any` header + `export type <Name>Props = any;`. When output is
  `.tsx`, the emitted component itself carries the same shared interface and typed props
  parameter (`panel.tsx` / `note.tsx`), so the `.d.ts` shadowing bug is gone.
- [x] `--compat` bytes unchanged; types are separate and compat ignores the types flag (core
  test); 24/24 compat artifacts + 10/10 compat IR identical to main; CLI refuses
  `--emit-types` with `--compat`; emitted component unaffected by sidecar in `.jsx` mode.
- [x] Three typed components produce declarations passing exact `npx -y -p typescript@5 tsc
  --noEmit --strict` against emitted `.tsx` (layout A positive exit 0, wrong-prop exit 2 with
  3 TS2322) and against `.jsx` + `.d.ts` (layout B positive exit 0, wrong-prop exit 2 with
  4 TS2322: title/status/tags/variant).
- [x] CI test-job step + `scripts/check-types.sh` cover both layouts, build the fixture through
  `crates/build` with `options.react.typescript: true` into a temp dir, install `@types/react`
  there, require TS2322 specifically, assert untyped `any` header, and exit 77 BLOCKED (visible
  warning in `release.yml`) when typescript or types cannot be fetched.
- [x] Global `types: true` with an unsupported target reports the naming file/target error and
  test added (same target check as per-target `options.<target>.types`); `T | null` maps to
  `any` with test added.
- [x] Goldens byte-identical; `./scripts/check.sh` all 6 steps green (step 4 NOTE expected).

## Findings

- No open findings. Prior fail findings are resolved and independently verified:
  - **P1 fixed** — typed `.tsx` carries its props interface from the shared emitter; exact
    strict tsc layout A positive exit 0 / wrong-prop exit 2 with 3 TS2322; compat ignores types.
  - **P2 fixed** — `scripts/check-types.sh` and CI now exercise emitted `.tsx` and `.jsx` +
    `.d.ts`, assert TS2322 with the expected counts (3 and 4), and preserve exit 77 BLOCKED with
    a visible workflow warning.
  - **P3 fixed** — `T | null` maps to `Any` (not a narrower required type); global `types: true`
    no longer silently skips unsupported targets; both have tests.
- Docs were intentionally not touched per the fix spec (coordinator updates after merge).
  Suggested wording to add: set `types: true` or `options.<target>.types` in the project config,
  or use `--emit-types` with `-t react` and `--out-dir`; a typed `.tsx` carries its interfaces
  itself, and an untyped component is `any` and says so in its header/sidecar.

## VERDICT: pass

All prior P1/P2/P3 findings are fixed and independently verified (both tsc layouts pass with the
required TS2322 failures, compat and goldens are byte-identical, and the reviewer-run gate is
green with 253 tests, 0 clippy warnings and 36/36 goldens).
