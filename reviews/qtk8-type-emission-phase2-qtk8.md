# Review qtk8 type-emission-phase2-qtk8

- lane: feat/type-emission-phase2-qtk8 → not merged
- range: git diff main...feat/type-emission-phase2-qtk8      (files touched: 16)
- reviewer: fresh general subagent, read-only (wrote only this file)
- date: 2026-12-27T06:40Z

## Gate, run by the reviewer itself

Command: `CARGO_TARGET_DIR=/tmp/opencode/cargo-target-review-qtk8 ./scripts/check.sh` in
`/home/agents/workspace/projects/mitosis-rs-wt/type-emission-phase2-qtk8` (fresh target dir;
git status clean before and after; overall exit 0, `GREEN — mergeable.`).

| step | command | result |
|---|---|---|
| 0/7 build binaries | `cargo build --workspace --locked --bins` (via check.sh) | ok (fresh compile 29.25s) |
| 1/7 test | `cargo test --workspace` (via check.sh) | 256 tests, 256 pass, 0 fail (23 test binaries) |
| 2/7 clippy | `./scripts/clippy.sh` via check.sh (`-D warnings`) | ok, 0 warnings |
| 3/7 goldens | `python3 scripts/compare.py` via check.sh | 36/36 identical (IR + react/svelte/vue/html/solid × 6 fixtures), GREEN |
| 4/7 bundled Python component | `./scripts/check-python-component.sh --source-only` | NOTE: bundled component older than branch core (expected off main) |
| 5/7 emitted type declarations | `./scripts/check-types.sh` via check.sh | ok (exit 0; details below) |
| 6/7 machine-local paths | `python3 scripts/check-no-local-paths.py` | ok: no absolute paths in 60 published files |

Step 5 details (npx toolchains: typescript Version 5.9.3, vue-tsc Version 5.9.3,
svelte-check 4.8.2):

- layout A (React project build, emitted `.tsx` + `.d.ts`): valid usage exit 0; wrong usage
  rejected with **3 TS2322** errors.
- layout B (React CLI `.jsx` + `.d.ts`): valid usage exit 0; wrong usage rejected with **4
  TS2322** errors.
- Solid (`.jsx` + `.d.ts`, tsc): valid usage exit 0; wrong usage rejected with **5 TS2322**.
- Vue (`.vue` defineProps + `.d.ts`, vue-tsc): valid usage exit 0; wrong usage rejected with
  **3 TS2322**.
- Svelte (`.svelte` `lang="ts"` + `.d.ts`, svelte-check): valid usage exit 0; wrong usage
  rejected with **5** assignability errors; `.d.ts` sidecar accepted by tsc exit 0.
- Angular (`.ts` `@Input()` class + `.d.ts`, tsc): valid usage exit 0; wrong usage rejected
  with **5 TS2322**; `.d.ts` sidecar accepted by tsc exit 0.
- Final line: `prop-type declarations type-check for react, solid, vue, svelte, angular
  (tsc, vue-tsc, svelte-check)`, exit 0.

Additional checks run by the reviewer:

- Fresh-binary spot checks: built with `CARGO_TARGET_DIR=/tmp/opencode/cargo-target-review-qtk8`;
  its generated outputs for all five targets are byte-identical (`diff -rq`, no output) to the
  outputs checked in step 5. Independent invocations on fresh outputs: `vue-tsc --noEmit`
  positive exit 0, wrong usage exit 2 with 1 `error TS2322`, tsc sidecar exit 0; Angular
  `tsc --noEmit --strict` with fresh CLI output exit 0; Solid project-build typed `.tsx`
  (`options.solid.typescript: true`) compiled by `tsc --noEmit --strict` with `solid-js`
  installed outside the repo, exit 0.
- Vue `withDefaults`: no checked-in typed fixture has defaults, so verified manually with a
  temp component using `useDefaultProps`: `-t vue --emit-types` emits
  `<script setup lang="ts">` + `interface DefProps` +
  `withDefaults(defineProps<DefProps>(), { count: 3, title: "Hello" });`; sidecar declares
  `DefineComponent<DefProps>`.
- BLOCKED path: running `./scripts/check-types.sh` with a PATH that has no `npx` prints
  `BLOCKED: npx is not available, so typescript@5 cannot be fetched` and exits **77**.
  `.github/workflows/release.yml` catches 77, emits `::warning::check-types.sh is BLOCKED...`
  and exits 0; any non-77 exit propagates.
- Compat byte-identity: fresh main binary (built from main tip into
  `/tmp/opencode/cargo-target-main-review-qtk8`) vs fresh branch binary across all **63**
  tracked `.lite.tsx` fixtures on main × **21** targets with `--compat -t <target>`:
  **1323 runs, 0 diffs** in exit code, stdout or stderr. `--emit-types` in `--compat` exits
  1 with the refusal message and writes nothing.
- CLI/build refusals and requests: `--emit-types -t html` exits 2 naming `html` plus the five
  supported targets and writes neither component nor sidecar; `--emit-types` works for all
  five targets (Angular writes `.ts` + `.d.ts`); project `types: true` emits typed
  component + `.d.ts` for all five (Angular `.ts`); untyped components fall back to
  `export type NameProps = any;` with the header saying so.
- Scope/cleanliness: all 16 touched files are within the allowed set; `git diff --exit-code
  main...HEAD -- testdata/golden testdata/components scripts/check.sh .beans` is empty; no
  generated artifacts or secrets added; worktree `git status` clean before and after.

## Acceptance (from the bean)

- [x] Vue defineProps typing in standard mode plus `.d.ts` for the component module — emitted
  `.vue` has `<script lang="ts">` + `<script setup lang="ts">` with `defineProps<NameProps>()`
  (`withDefaults` when defaults exist), runtime props array suppressed for declared props;
  sidecar declares `DefineComponent<NameProps>`; vue-tsc accepts positive usage and
  rejects wrong usage with 3 TS2322.
- [x] Svelte `<script lang="ts">` prop annotations plus `.d.ts` beside component — emitted
  `profile.svelte` has `export let name: string;`, `export let age: number | undefined =
  undefined;`, union annotations; sidecar declares class with `$$prop_def: ProfileProps`,
  constructor, `$set`, `$destroy`.
- [x] Solid same shape as React — project build with `typescript: true` emits `.tsx` carrying
  `interface ProfileProps` and `function Profile(props: ProfileProps)`, CLI emits `.jsx` +
  typed `.d.ts`; both shapes toolchain-checked (tsc).
- [x] Angular `@Input()` fields with types on generated class plus type artifact — emitted
  `.ts` has `@Input() name!: string;`, `@Input() age?: number;`, literal union input,
  `@Output() onSave = new EventEmitter<any>();`; sidecar declares `ProfileProps` and class
  fields and type-checks.
- [x] Every other target no type artifact and docs state explicitly — `generate_types`,
  CLI and build all reject types requests naming the target and supported list; tests cover
  html/qwik/lit/alpine/mitosis errors; JSX-LITE table lists all 16 other targets.
- [x] Docs table exists and matches code, including Any limits — JSX-LITE target table
  matches emitted shapes for all five targets and states no artifact for the other 16;
  generics, conditional/mapped types, event-handler signatures and polymorphic `as` props
  are documented as remaining `Any`; BUILD.md updated for `angular`, `types`, and sidecars.
- [x] Compat bytes unchanged, goldens byte-identical, check.sh green — gate 7/7 green,
  goldens 36/36 identical, compat proof 1323/1323 identical, protected paths unchanged.
- [x] Five-target toolchain acceptance run in CI, not claimed — `scripts/check-types.sh`
  runs all five with real npx toolchains (positive + negative checks, all as scripted),
  runs in `release.yml` test job and in check.sh step 5; exit 77 BLOCKED path emits a visible
  warning rather than silent pass.

## Findings

- P3: Angular sidecar class shape diverges from the emitted class for outputs: `profile.d.ts`
  declares `onSave?: (...args: any[]) => any` and `children?: any`, while emitted
  `profile.ts` has `@Output() onSave = new EventEmitter<any>()` and no `children` member.
  The `.ts` file shadows the `.d.ts` in normal TS resolution and both compile, but the
  fallback declaration would mislead a consumer resolving `profile.d.ts` alone; either omit
  outputs/children from the sidecar class fields or document that it is only the props
  contract.
- P3: No checked-in fixture/test covers the Vue `withDefaults` branch or compiling the Solid
  project-build `.tsx` path with tsc (Solid check-types coverage is the CLI `.jsx` + `.d.ts`
  path); the reviewer verified both manually and they pass, but a regression fixture would
  lock them in.

## VERDICT: pass

All acceptance criteria are met: the five targets emit typed output plus toolchain-accepted
type artifacts with positive and negative checks green in check-types.sh and CI, docs match
the code and documented Any limits, compat output and goldens are byte-identical, the 7/7
gate is green, and scope is clean; the two P3s are non-blocking.
