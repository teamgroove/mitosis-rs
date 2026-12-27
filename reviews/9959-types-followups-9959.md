# Review 9959 types-followups-9959

- lane: feat/types-followups-9959 → not merged
- range: git diff main...feat/types-followups-9959      (files touched: 6)
- reviewer: fresh general subagent, read-only (wrote only this file)
- date: 2026-12-27T07:00Z

## Gate, run by the reviewer itself

Command: `env -u CARGO_TARGET_DIR ./scripts/check.sh` in
`/home/agents/workspace/projects/mitosis-rs-wt/types-followups-9959` on tip `417a852`
(git status clean before and after; overall exit 0, `GREEN — mergeable.`).

| step | command | result |
|---|---|---|
| 0/7 build binaries | `cargo build --workspace --locked --bins` (via check.sh) | ok |
| 1/7 test | `cargo test --workspace` (via check.sh) | 260 tests, 260 pass, 0 fail (23 test binaries) |
| 2/7 clippy | `./scripts/clippy.sh` via check.sh (`-D warnings`) | ok, 0 warnings |
| 3/7 goldens | `python3 scripts/compare.py` via check.sh | 36/36 identical (IR + react/svelte/vue/html/solid × 6 fixtures), GREEN |
| 4/7 bundled Python component | `./scripts/check-python-component.sh --source-only` | NOTE: bundled component older than branch core (expected off main) |
| 5/7 emitted type declarations | `./scripts/check-types.sh` via check.sh | ok (exit 0; details below) |
| 6/7 machine-local paths | `python3 scripts/check-no-local-paths.py` | ok: no absolute paths in 60 published files |

Step 5 details (toolchains reported by the run: TypeScript 5.9.3, vue-tsc 5.9.3,
svelte-check 4.8.2):

- layout A (React project build `.tsx` + `.d.ts`): valid usage exit 0; wrong usage rejected
  with **3 TS2322** errors.
- layout B (React CLI `.jsx` + `.d.ts`): valid usage exit 0; wrong usage rejected with
  **4 TS2322** errors.
- Solid (CLI `.jsx` + `.d.ts`, tsc): valid usage exit 0; wrong usage rejected with
  **5 TS2322** errors.
- Solid project build (`types: true`, `options.solid.typescript: true`, emitted `.tsx` +
  `.d.ts`, tsc --strict): valid usage exit 0; wrong usage rejected with **5 TS2322**
  errors.
- Vue (`.vue` defineProps + `.d.ts`, vue-tsc): valid usage exit 0; wrong usage rejected
  with **3 TS2322** errors.
- Vue defaults (`withDefaults` fixture + `.d.ts`, vue-tsc): valid usage exit 0; wrong
  usage rejected with **3 TS2322** errors.
- Svelte (`.svelte` `lang="ts"` + `.d.ts`, svelte-check): valid usage exit 0; wrong usage
  rejected with **5 type errors**; `.d.ts` sidecar accepted by tsc exit 0.
- Angular (`.ts` `@Input()` class + `.d.ts`, tsc): valid usage exit 0; wrong usage rejected
  with **5 TS2322** errors; `.d.ts` sidecar accepted by tsc exit 0; wrong sidecar usage
  rejected with **6 TS2322** errors.
- Final line: `prop-type declarations type-check for react, solid, vue, svelte, angular
  (tsc, vue-tsc, svelte-check)`, exit 0.

Additional checks run by the reviewer:

- Fresh generated outputs inspected from the lane binaries: Angular `profile.ts` emits
  `@Input() level!: "basic" | "pro";`, `@Input() name!: string;`, `@Input() age?: number;`,
  `@Input() active!: boolean;`, `@Input() tags!: string[];` and
  `@Output() onSave = new EventEmitter<any>();` with no `children` member; its sidecar
  `profile.d.ts` declares `export interface ProfileProps` and `export declare class
  Profile` with exactly those five input fields, no `onSave`, no `children`, no callback
  signature, plus the header note "Angular sidecar contract: inputs only; event outputs
  and child content are not class fields." The sidecar is built from the same
  `angular::collect_props` input list as the emitted class (made `pub(crate)`) and reuses
  the emitted class's optionality/default logic.
- Vue `withDefaults`: `testdata/typed-targets/vue-defaults.lite.tsx` emits
  `withDefaults(defineProps<DefaultsProps>(), { active: true, count: 2, });` and sidecar
  `DefineComponent<DefaultsProps>`.
- Solid project build emits `profile.tsx` carrying `interface ProfileProps` and
  `function Profile(props: ProfileProps)` next to `profile.d.ts`.
- Independent toolchain spot checks on fresh outputs in `/tmp/opencode/rev-9959`:
  Angular emitted `.ts` + consumer `tsc --noEmit --strict` exit 0; Angular sidecar
  positive `tsc` exit 0; sidecar bad usage exit 2 with 5 TS2322 errors; Vue withDefaults
  positive `vue-tsc --noEmit` exit 0.
- BLOCKED path: `PATH=<dir without npx> ./scripts/check-types.sh` prints
  `BLOCKED: npx is not available, so typescript@5 cannot be fetched` and exits **77**;
  `.github/workflows/release.yml` still catches 77 and emits the visible `::warning::`
  while any non-77 exit propagates.
- Scope/cleanliness: all 6 touched files
  (`crates/build/tests/type_emission.rs`, `crates/core/src/codegen/angular.rs`,
  `crates/core/src/codegen/types.rs`, `crates/core/tests/type_emission.rs`,
  `scripts/check-types.sh`, new `testdata/typed-targets/vue-defaults.lite.tsx`) are within
  the allowed set; existing `testdata/typed-targets/profile.lite.tsx` unchanged; `git diff
  --exit-code main...HEAD -- testdata/golden testdata/components scripts/check.sh .beans
  docs` clean; no generated artifacts or secrets added; no docs/beans/scripts/check.sh
  changes in the lane diff.

## Acceptance (from the bean)

- [x] 9959 Angular sidecar class shape — `profile.d.ts` declares only the emitted
  `@Input()` fields (`level`, `name`, `age?`, `active`, `tags`) matching `profile.ts`;
  `onSave` (`@Output() EventEmitter`) and `children` are absent from the interface and
  class fields; header states the inputs-only contract; Rust core/build tests assert the
  shape and check-types.sh asserts no `onSave`/`children`/callback in the sidecar plus
  positive and negative (6 TS2322) tsc checks.
- [x] jha6 checked-in fixtures/checks for Vue `withDefaults` and Solid project-build `.tsx`
  — new `testdata/typed-targets/vue-defaults.lite.tsx`; Rust core/build tests cover both
  emissions; check-types.sh layout D compiles the Solid project-build `.tsx` with
  `tsc --noEmit --strict` positive (exit 0) and negative (5 TS2322), and Vue defaults
  positive/negative checks run with vue-tsc (3 TS2322 on wrong usage); existing
  Vue/Svelte/Angular/React/Solid checks remain green.
- [x] Gate green on tip `417a852` — 7/7 steps passed, exit 0 `GREEN — mergeable.`,
  expected step 4 NOTE off main, 36/36 goldens identical, toolchains TS 5.9.3 / vue-tsc
  5.9.3 / svelte-check 4.8.2, exit-77 BLOCKED warning path preserved.

## Findings

- None.

## VERDICT: pass

All acceptance criteria and the full 7-step gate pass on `417a852`, with the Angular
sidecar matching the emitted class inputs only, checked-in Vue withDefaults and Solid
`.tsx` fixtures/checks working, and scope/goldens clean.
