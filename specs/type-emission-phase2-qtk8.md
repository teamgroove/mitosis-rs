# Lane type-emission-phase2-qtk8 — type emission Vue/Svelte/Solid/Angular (qtk8)

## Why

Epic `mitosis-rs-9i23` Phase 2 (`mitosis-rs-qtk8`): fan type emission beyond React,
reusing the shared `PropType`/TypeScript vocabulary and `crates/core/src/codegen/types.rs`
from Phase 1 (merged in 1efe70d). Read bean bodies with `beans show mitosis-rs-qtk8` and
`beans show mitosis-rs-9i23`. Hard constraint inherited: `--compat` output stays
byte-identical; types are sidecar files or a mode compat never selects; existing goldens
stay byte-identical.

## Read with lean-ctx — mandatory

- Files: `ctx_read` / `ctx_multi_read`, never `cat` / `head` / `sed -n`.
- Searches: `ctx_search`, never `grep -rn` / `find` over the tree.
- Build and test output: `ctx_shell` (summary only), not raw shell.
- Large diffs: `ctx_delta`.
- Raw `grep` only when ctx cannot answer the question, and then with a bounded pattern.
- In opencode tools hang off `execute` (`tools["lean-ctx"].ctx_*`); structural questions
  with `tools["codegraph"].codegraph_explore({ query: "...", projectPath: "/home/agents/workspace/projects/mitosis-rs-wt/type-emission-phase2-qtk8" })`
  first; run `codegraph sync` after edits. If no ctx tools, stop and report.
If the spawned agent has no ctx tools at all, stop and report it instead of reading raw.

## Where the code is

- Shared type emitter: `crates/core/src/codegen/types.rs` (`render_prop_type`,
  `props_interface`, `props_parameter_type`, `emit_declaration`, `types_of`),
  `codegen/mod.rs` (`generate_types`, `supports_type_sidecar`, `type_sidecar_path`,
  `Options`/types flag).
- Targets: `crates/core/src/codegen/{react,solid,vue,svelte,angular}.rs`; React typed
  `.tsx` pattern from Phase 1.
- Request interface: CLI `--emit-types` in `crates/cli/src/cli.rs` (currently only react);
  project build `types`/`options.<target>.types` in `crates/build/src/build.rs`.
- Fixtures: `testdata/typed/*` (Phase 1: card/toggle/badge/plain), `testdata/project-types/`;
  add new fixtures under `testdata/typed/**` or `testdata/typed-targets/**` as needed.
- Checks/CI: `scripts/check-types.sh` (Phase 1 version), `.github/workflows/release.yml`
  test job type-check step.
- Docs: `docs/content/JSX-LITE.md` and/or `docs/content/BUILD.md` (own the new table).

## Rules

1. **Allowed files.** Touch only:
   - `crates/core/src/codegen/types.rs` and `codegen/mod.rs` shared type/sidecar helpers;
     `crates/core/src/codegen/{solid,vue,svelte,angular}.rs` only type/props emission for
     these targets (do not alter unrelated template/component output or compat bytes);
     `crates/core/src/builder/mod.rs`/`ir.rs` only if Phase 1 type capture has a concrete
     bug for these targets (report).
   - `crates/cli/src/cli.rs`, `crates/build/src/build.rs` (enable/route type requests and
     sidecar filenames for the five targets; unsupported targets still error or emit no
     artifact as documented).
   - New/extended tests under `crates/core/tests/`, `crates/build/tests/`,
     `crates/cli/tests/`, new fixtures under `testdata/typed/**` /
     `testdata/typed-targets/**` / `testdata/project-types/**` (keep Phase 1 fixture inputs
     unchanged where tests depend on exact output).
   - `scripts/check-types.sh` and/or new focused type-check script(s) under `scripts/`,
     and the test-job step in `.github/workflows/release.yml`.
   - `docs/content/JSX-LITE.md` and/or `docs/content/BUILD.md` for the type-artifact table
     and Any-limits documentation (do not touch docs/src/**).
   Do **not** touch `.beans/**`, `scripts/check.sh`, `testdata/golden/**`,
   `testdata/components/**`, existing challenge fixtures, or `adapters/python/**` artifact
   (gate step 4 NOTE expected on feature branch; never refresh/merge artifact).
2. **Target scope and mechanics.**
   - **Vue**: `defineProps` typing in standard mode when types are requested plus a
     `.d.ts` for the component module; compat output byte-identical/no types.
   - **Svelte**: `<script lang="ts">` prop annotations when types are requested plus a
     `.d.ts` beside the component; compat unchanged.
   - **Solid**: same shape as React (shared emitter; typed `.tsx` carries interface or
     `.jsx` + `.d.ts`).
   - **Angular**: `@Input()` fields with prop types on the generated class plus type
     artifact where applicable.
   - Every other target: no type artifact, and docs state that explicitly (not an empty
     file). Untyped props stay `any` with honest header/declaration.
   - Request interface: extend `--emit-types` and build config so all five targets work;
     do not change compat bytes; unsupported target with types request keeps clear
     error/no artifact per documented contract.
3. **Acceptance.**
   - For each of the five targets (React, Vue, Svelte, Solid, Angular), a component with
     typed props yields both output and a type artifact accepted by a real toolchain:
     `tsc --noEmit --strict` for React/Solid, `vue-tsc` for Vue, `svelte-check` for
     Svelte, `ngc`/`tsc` for Angular. Use npx pattern (e.g.
     `npx -y -p typescript@5 tsc`, `npx -y -p vue-tsc -p typescript@5 vue-tsc`, etc.)
     and run them locally now; if a toolchain/package cannot be fetched (no network),
     report BLOCKED with reason and wire CI to warn visibly on exit 77, never silent
     pass. Add a CI test-job step in `.github/workflows/release.yml` that checks all five
     targets; wrong-type negative consumer must fail with a type error (e.g. TS2322).
   - Valid usage positive exit 0, wrong usage negative failure; record exact commands and
     exit codes in report.
   - Docs table exists and matches code: which target emits which type artifact and what
     remains `Any`. Document limits: generics, conditional/mapped types, event-handler
     signatures, polymorphic `as` props remain `Any` (do not solve them).
   - Compat bytes unchanged (prove via before/after diff/tests), existing goldens
     byte-identical (if a golden changes, stop and report instead of regenerating it).
   - `./scripts/check.sh` 6 steps green (step 4 NOTE expected on branch). If shared
     CARGO_TARGET_DIR has stale paths from deleted worktrees, rerun with fresh
     `CARGO_TARGET_DIR=/tmp/opencode/cargo-target-review-qtk8`. Paste results.
4. **Commit** in English with conventional prefix (`feat(core):` / `feat(cli):` /
   `feat(build):` / `docs:` / `ci:`) and mention `mitosis-rs-qtk8`. Do not push. Before
   reporting run `git merge main` inside your branch; if it conflicts, stop and report
   instead of dropping either side.

## Report

Call `horch done` with one short paragraph, no backticks or `$()` (the pane shell
evaluates them): per-target artifact/mechanics, exact toolchain commands + positive/
negative exit codes, CI step and BLOCKED behavior, docs table wording/Any limits, compat
and golden proof, check.sh numbers.
