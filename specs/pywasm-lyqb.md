# Lane pywasm-lyqb — Python adapter bundles stale wasm component (lyqb)

## Why

Epic `mitosis-rs-jg4c` drift 2 (`mitosis-rs-lyqb`): `adapters/python/mitosis_rs/mitosis_rs_component.wasm`
is older than the current core and can stay green against a stale artifact. Refresh it
where possible and add a stale-copy check so this drift fails loudly. Read the bean body
with `beans show mitosis-rs-lyqb`.

## Read with lean-ctx — mandatory

In opencode the ctx servers are reached through the `execute` tool, for example
`await tools["lean-ctx"].ctx_read({ path: "/abs/file" })`,
`await tools["lean-ctx"].ctx_search({ pattern: "mitosis_rs_component", path: "/abs/repo" })`,
`await tools["lean-ctx"].ctx_shell({ command: "./scripts/check.sh", cwd: "/abs/repo" })`.
For structural questions use `await tools["codegraph"].codegraph_explore({ query: "...", projectPath: "/home/agents/workspace/projects/mitosis-rs-wt/pywasm-lyqb" })`
first, then `ctx_search`. After edits run `codegraph sync` in the worktree.

- Files: `ctx_read` / `ctx_multi_read`, never `cat` / `head` / `sed -n`.
- Searches: `ctx_search`, never `grep -rn` / `find` over the tree.
- Build and test output: `ctx_shell` (summary only), not raw shell.
- Large diffs: `ctx_delta`.
- Raw `grep` only when ctx cannot answer the question, and then with a bounded pattern.

If the spawned agent has no ctx tools at all, stop and report it instead of reading raw:
that is a misconfigured lane, not a licence to burn context.

## Where the code is

- Bundled artifact: `adapters/python/mitosis_rs/mitosis_rs_component.wasm`.
- Builders/helpers: `scripts/component.sh`, `scripts/build-wasm.sh`,
  `scripts/adapters-test.sh`; `.github/workflows/release.yml` (job `extras` builds
  wasm32-wasip2 and the refresh step on main updates the bundled component).
- Python adapter/tests: `adapters/python/**`.
- Docs: `docs/content/ADAPTERS.md`, `packaging/README.md`.

## Rules

1. **Allowed files.** Touch only what the fix needs: `scripts/` new/updated wasm
   freshness check or test, `adapters/python/mitosis_rs/mitosis_rs_component.wasm` (if
   you can rebuild it with current core), `.github/workflows/release.yml` (only if a
   concrete gap in the refresh/check step is found), `adapters/python/**` tests, and
   `docs/content/ADAPTERS.md`/`packaging/README.md` status wording. Do **not** touch
   `crates/core/src/**`, `testdata/golden/**`, `testdata/components/**`, `.beans/**`,
   `scripts/check.sh` (report proposed gate addition to coordinator).
2. **Acceptance.** (a) Determine whether the bundled component can be rebuilt here
   (`rustup target list --installed`, `scripts/component.sh` or release workflow
   commands); if yes, rebuild it from current core and replace the committed wasm;
   record the resulting size/hash/timestamp and test the Python adapter against it.
   (b) Add a deterministic check (script/test) that detects a stale or mismatched
   bundled component and fails loudly, with a documented refresh command; it must run
   locally without network/external services. If the wasm toolchain/target is
   unavailable, report the exact blocker instead of faking it, and still add the check
   with clear skip/refresh instructions (following repo test-data discipline).
3. **Gate:** `./scripts/check.sh` must be green (build, tests, clippy `-D warnings`,
   goldens, no machine-local paths). Paste the step results and any check script run.
4. **Existing goldens must stay byte-identical.** If a golden changes, stop and report.
5. **Commit** in English with conventional prefix (`fix(adapters):` / `chore:`) and
   mention `mitosis-rs-lyqb`. Do not push. Before reporting run `git merge main` inside
   your branch; if it conflicts, stop and report the conflicted files instead of dropping
   either side's work.

## Report

Call `horch done` with one short paragraph, no backticks or `$()` (the pane shell
evaluates them): whether wasm was rebuilt and its hash/size, the check added and how it
fails on stale copies, any blocker, and gate numbers.
