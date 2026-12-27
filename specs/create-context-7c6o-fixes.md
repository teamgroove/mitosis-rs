# Lane create-context-7c6o fixes — valid context modules and emitted JS (7c6o)

## Why

The fresh review of feat/create-context-7c6o failed:
`reviews/7c6o-create-context-7c6o.md`. The gate is green, but the emitted context
modules are not valid usable JS/SFC output and several emitted code paths are invalid.
Fix them in the same lane worktree and branch. Bean: `mitosis-rs-7c6o` (read with
`beans show mitosis-rs-7c6o`).

## Read with lean-ctx — mandatory

In opencode the ctx servers are reached through the `execute` tool, for example
`await tools["lean-ctx"].ctx_read({ path: "/abs/file.rs" })`,
`await tools["lean-ctx"].ctx_search({ pattern: "createContext", path: "/abs/repo" })`,
`await tools["lean-ctx"].ctx_shell({ command: "./scripts/check.sh", cwd: "/abs/repo" })`.
For structural questions use `await tools["codegraph"].codegraph_explore({ query: "...", projectPath: "/home/agents/workspace/projects/mitosis-rs-wt/create-context-7c6o" })`
first, then `ctx_search`. After edits run `codegraph sync` in the worktree.

- Files: `ctx_read` / `ctx_multi_read`, never `cat` / `head` / `sed -n`.
- Searches: `ctx_search`, never `grep -rn` / `find` over the tree.
- Build and test output: `ctx_shell` (summary only), not raw shell.
- Large diffs: `ctx_delta`.
- Raw `grep` only when ctx cannot answer the question, and then with a bounded pattern.

If the spawned agent has no ctx tools at all, stop and report it instead of reading raw.

## Findings to fix

1. **P1 invalid Svelte/Vue context modules.** `.context.lite.ts` is written with
   component extensions `.svelte`/`.vue` but contains plain top-level JS
   (`const key = Symbol(); export default {...};`) with no SFC blocks, while consumers
   import those files directly. Emit context modules as valid modules for each target:
   for Svelte use a `.js` module (Svelte components cannot export an arbitrary default
   object), for Vue either a `*.js` module or wrap in a valid `<script>` SFC; rewrite
   the consumer's context import path to the actual emitted file (see
   `crates/core/src/codegen/mod.rs` `rewrite_import_path` /
   `crates/core/src/project.rs` output naming and `crates/build/src/build.rs`).
   Keep the five-target fixture build green and make imports resolve to real files.
2. **P2 HTML consumer is broken at runtime.** `html/src/ThemeCard.html` emits
   `renderTextNode(el, theme.foo);` without declaring `theme` (only
   `let context = null`). Either emit a valid HTML context/consumer or an explicitly
   valid no-op placeholder path without undefined identifiers; document HTML as no
   runtime context in your report.
3. **P2 quote normalization corrupts apostrophes.** Getter/method code passes through
   naive quote normalization in `crates/core/src/codegen/mod.rs` (and Vue/Svelte).
   Reproduced: `label() { return "it's fine"; }` becomes invalid
   `label() { return "it"s fine\"; }",`. Use a safe JS/TS printer (e.g. oxc) or proper
   escaping so valid strings stay valid.
4. **P2 TypeScript annotations leak into JS output.** Context getters/methods like
   `get fooUpper(): string` / `format(prefix: string): string` are copied verbatim into
   `.jsx`/`.vue`/`.svelte` output, which is invalid JS/JSX. Strip TypeScript types from
   emitted context methods/getters (oxc codegen or equivalent) while preserving
   runtime semantics.
5. **P2/P3 tests are too weak.** `crates/build/tests/project_context.rs` only checks
   file existence/substrings, which let invalid Svelte/Vue modules and the undefined
   HTML `theme` pass. Strengthen tests to check valid module/SFC shape, resolved
   imports, no TS annotations, apostrophe strings, and HTML has no undefined identifier.
6. **P3 follow-ups become beans (coordinator does this).** Top-level declarations/imports
   in context modules dropped and computed keys flattened; `createContext(..., { reactive:
   true })` ignored inconsistently across targets and Svelte consumer uses plain object.
   If cheap to fix within scope, do; otherwise leave for the follow-up beans and report.

The docs row `createContext` is coordinator-owned after merge (do not edit
`docs/content/JSX-LITE.md`); in your report give the exact supported targets/limits.

## Allowed files and rules

1. **Allowed files:** `crates/core/src/project.rs`, `crates/core/src/builder/mod.rs`
   (createContext parsing only), `crates/core/src/ir.rs` (context fields only),
   `crates/core/src/codegen/*.rs` (context emission/import rewriting only; preserve
   css/media, ref, hook, Show/For/useTarget behavior), `crates/build/src/build.rs`
   (context file output/import handling only), `crates/build/tests/project_context.rs`,
   `testdata/project-context/**`, unit tests inside allowed files. Do not touch
   `docs/content/JSX-LITE.md`, `.beans/**`, `docs/src/**`, `scripts/check.sh`,
   `testdata/golden/**`, `testdata/components/**`.
2. **Gate:** `./scripts/check.sh` must be green (build, tests, clippy `-D warnings`,
   goldens, no machine-local paths). Paste the step results in your report.
3. **Existing goldens must stay byte-identical.** If a golden changes, stop and report
   why instead of regenerating it. Existing fixture inputs stay unchanged.
4. **Commit** in English with conventional prefix (`fix(core):` / `feat(core):`) and
   mention `mitosis-rs-7c6o`. Do not push. Before reporting run `git merge main` inside
   your branch; if it conflicts, stop and report instead of dropping either side.
   After touching `crates/`, run `codegraph sync` in the worktree.

## Report

Call `horch done` with one short paragraph, no backticks or `$()` (the pane shell
evaluates them): what you fixed, the emitted module extensions/imports per target,
how strings/TS annotations are handled, HTML behavior, follow-ups left, and gate numbers.
