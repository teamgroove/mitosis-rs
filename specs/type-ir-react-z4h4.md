# Lane type-ir-react-z4h4 — IR carries prop types, React emits .d.ts (z4h4)

## Why

Epic `mitosis-rs-9i23` (type information): `crates/core/src/ir.rs` declares
`pub types: Option<Value>` but nothing reads or writes it; the builder touches
`type_annotation` only to record spans, so annotations are stripped while re-emitting
source. Phase 1 proves the parser sees types and the IR carries the public prop surface,
then emits a TypeScript `.d.ts` sidecar for React. Read the bean bodies with
`beans show mitosis-rs-z4h4` and `beans show mitosis-rs-9i23`.

## Read with lean-ctx — mandatory

- Files: `ctx_read` / `ctx_multi_read`, never `cat` / `head` / `sed -n`.
- Searches: `ctx_search`, never `grep -rn` / `find` over the tree.
- Build and test output: `ctx_shell` (summary only), not raw shell.
- Large diffs: `ctx_delta`.
- Raw `grep` only when ctx cannot answer the question, and then with a bounded pattern.
- In opencode tools hang off the `execute` tool (`tools["lean-ctx"].ctx_*`); structural
  questions via `tools["codegraph"].codegraph_explore({ query: "...", projectPath: "/home/agents/workspace/projects/mitosis-rs-wt/type-ir-react-z4h4" })`
  first; run `codegraph sync` after edits. If no ctx tools, stop and report.
If the spawned agent has no ctx tools at all, stop and report it instead of reading raw.

## Step 0 — prove the parser sees annotations FIRST

Before designing any emitter, verify on **three real components** with typed props
(e.g. `props: { title: string; count?: number }`, optional/required, functions/events,
arrays/objects/unions/literals) that oxc's AST actually exposes the annotations for:
1. TS type annotation on the component `props` parameter,
2. `useMetadata({ props: ... })` prop declarations,
3. default/untyped props fallback.
Record what the AST exposes and where in your report; only then design the IR PropType
shape and emitter. Do not assume annotations are reachable — prove it.

## Where the code is

- Builder parser: `crates/core/src/builder/mod.rs` (`find_component_function`/params
  ~45-330, `collect_metadata` ~297-410, current `type_annotation` span stripping ~595-622).
- IR: `crates/core/src/ir.rs` (`Component.types: Option<Value>` line ~42).
- New shared emitter: `crates/core/src/codegen/types.rs` (register in
  `crates/core/src/codegen/mod.rs`) — `PropType` to TypeScript syntax in one place.
- React codegen: `crates/core/src/codegen/react.rs` (only if a small hook/helper is needed
  for component signature/name) and `codegen/mod.rs` public type-sidecar API.
- CLI: `crates/cli/src/cli.rs` (new `--emit-types` flag or equivalent standard-mode-only
  option; must not change `--compat` bytes).
- Project build: `crates/build/src/build.rs` (config option to request sidecar files next
  to emitted components).
- Fixtures/tests: new `testdata/typed/**` (three typed components + maybe untyped
  fallback), `crates/core/tests/type_emission.rs`, `crates/build/tests/type_emission.rs`.

## Rules

1. **Allowed files.** Touch only:
   - `crates/core/src/builder/mod.rs`, `crates/core/src/ir.rs` (types/IR only; preserve
     all existing IR JSON when no types are present — `types` must stay omitted/absent for
     existing fixtures so goldens remain byte-identical),
   - `crates/core/src/codegen/types.rs` (new shared module) and
     `crates/core/src/codegen/mod.rs` (module wiring + type-sidecar entry points),
     `crates/core/src/codegen/react.rs` only if needed for signature/metadata,
   - `crates/cli/src/cli.rs` and `crates/build/src/build.rs` for requesting/writing
     `.d.ts` sidecars (standard mode only; `--compat` output byte-identical and no
     sidecar changes),
   - new tests/fixtures under `crates/core/tests/`, `crates/build/tests/`,
     `testdata/typed/**`, `testdata/project-types/**`.
   - `.github/workflows/release.yml` and a focused script under `scripts/` (e.g.
     `scripts/check-types.sh`): add a CI test-job step that emits typed fixtures and
     checks emitted .d.ts against emitted components with TypeScript.
   Do **not** touch `docs/content/JSX-LITE.md` or other docs (coordinator updates after
   merge; report suggested wording), `.beans/**`, `scripts/check.sh`,
   `testdata/golden/**`, `testdata/components/**`, existing challenge fixtures,
   `adapters/python/**` artifact (gate step 4 runs --source-only; on feature branch it
   prints expected NOTE; never refresh/merge the wasm artifact).
2. **IR shape.** Replace the unused `types: Option<Value>` with a documented typed
   representation, deliberately small: `String | Number | Boolean | Function | Node |
   Array(Box<PropType>) | Object | Literal(Vec<String>) | Ref | Any`. `Any` is the honest
   fallback, not a failure. Capture only the public prop surface (props parameter TS
   annotation and `useMetadata({ props })`), not internal state/locals. Keep serde
   representation backward-compatible: components without types must serialize exactly
   as before (existing IR goldens byte-identical).
3. **Shared emitter.** `crates/core/src/codegen/types.rs` converts `PropType` to
   TypeScript syntax in one place so Phase 2 targets reuse it. Unknown/complex forms
   (generics, conditional/mapped types, event-handler signatures, polymorphic `as`)
   fall back to `Any`, not a compile failure.
4. **React sidecar.** When types are requested (CLI flag and/or project build config —
   choose a clear interface and document it), write `<name>.d.ts` next to the emitted
   React component declaring the props interface and the component's signature. Untyped
   props yield `any` and the file header comment says so instead of inventing a type.
   Do not inline types into compat output; `--compat` bytes must not change.
5. **Acceptance verification.** Three real components with typed props produce a `.d.ts`
   that passes the exact command `npx -y -p typescript@5 tsc --noEmit --strict` against the
   emitted `.tsx` (alongside its `.d.ts`; a negative test with a wrong type must fail with
   e.g. TS2322). TypeScript is not globally installed; npx caches outside the repo, keeping
   the worktree clean. If TypeScript cannot be reached (no network), report BLOCKED with
   that reason rather than dropping the acceptance. Add a test-job step in
   `.github/workflows/release.yml` that runs the emitted-type check on the typed fixtures
   in CI (script under `scripts/`). Add Rust tests asserting IR prop types,
   d.ts content, untyped `any` header, and compat byte-identity; run the tsc check in
   your report with exact command/exit code. Goldens byte-identical; if a golden changes,
   stop and report instead of regenerating it.
6. **Gate:** `./scripts/check.sh` green all 6 steps (step 4 NOTE expected on feature
   branch). If shared CARGO_TARGET_DIR has stale paths from deleted worktrees, rerun with
   fresh `CARGO_TARGET_DIR=/tmp/opencode/cargo-target-review-z4h4`. Paste results.
7. **Commit** in English with conventional prefix (`feat(core):` / `feat(cli):` /
   `feat(build):`) and mention `mitosis-rs-z4h4`. Do not push. Before reporting run
   `git merge main` inside your branch; if it conflicts, stop and report instead of
   dropping either side.

## Report

Call `horch done` with one short paragraph, no backticks or `$()` (the pane shell
evaluates them): parser proof on three components, PropType/IR schema, CLI/build request
interface and `.d.ts` emission shape, tsc verification numbers/exit codes, untyped `any`
behavior, compat byte-identity proof, limitations, suggested docs wording, and check.sh
numbers.
