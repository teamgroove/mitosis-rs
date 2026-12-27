# Lane pywasm-ci-zbh1 — wire Python component stale check into CI/release (zbh1)

## Why

Bean `mitosis-rs-zbh1` (P3 from pywasm-lyqb review): the new
`scripts/check-python-component.sh` verifies the bundled Python wasm against a fresh
build and fails loudly with both hashes, but nothing invokes it automatically, so drift
can again sit on main until a human runs it. Read the bean body with
`beans show mitosis-rs-zbh1`.

## Read with lean-ctx — mandatory

In opencode the ctx servers are reached through the `execute` tool, for example
`await tools["lean-ctx"].ctx_read({ path: "/abs/file" })`,
`await tools["lean-ctx"].ctx_search({ pattern: "check-python-component", path: "/abs/repo" })`,
`await tools["lean-ctx"].ctx_shell({ command: "./scripts/check.sh", cwd: "/abs/repo" })`.
For structural questions use `await tools["codegraph"].codegraph_explore({ query: "...", projectPath: "/home/agents/workspace/projects/mitosis-rs-wt/pywasm-ci-zbh1" })`
first, then `ctx_search`. After edits run `codegraph sync` in the worktree.

- Files: `ctx_read` / `ctx_multi_read`, never `cat` / `head` / `sed -n`.
- Searches: `ctx_search`, never `grep -rn` / `find` over the tree.
- Build and test output: `ctx_shell` (summary only), not raw shell.
- Large diffs: `ctx_delta`.
- Raw `grep` only when ctx cannot answer the question, and then with a bounded pattern.

If the spawned agent has no ctx tools at all, stop and report it instead of reading raw:
that is a misconfigured lane, not a licence to burn context.

## Where the code is

- `.github/workflows/release.yml` — `test and lint` job, `extras` job (wasm32-wasip2
  build), and tag refresh step for `adapters/python/mitosis_rs/mitosis_rs_component.wasm`.
- `scripts/check-python-component.sh` — existing deterministic build/hash/size check
  (also supports `--refresh`).
- `docs/content/ADAPTERS.md` and `packaging/README.md` — document the check/refresh
  commands.
- `scripts/check.sh` (do not edit; report any proposed change).

## Rules

1. **Allowed files.** Touch only `.github/workflows/release.yml`,
   `scripts/check-python-component.sh` (only if invocation in CI needs a flag/quiet
   mode; keep existing behavior), `docs/content/ADAPTERS.md`, `packaging/README.md`
   (documentation of CI wiring). Do **not** touch Rust crates, testdata, `.beans/**`,
   `scripts/check.sh`, `adapters/python/**` sources/tests, or the bundled wasm unless
   the check itself needs refresh (it should match current main hash).
2. **Acceptance.** Ensure the stale check runs automatically where the toolchain is
   available: e.g. in `.github/workflows/release.yml` add a `wasm32-wasip2` target setup
   and run `./scripts/check-python-component.sh` in the test/extras job on push/PR, and/or
   before release refresh; keep YAML valid and aligned with existing workflow style.
   Validate workflow syntax (parse with a YAML parser, e.g. Python yaml if installed or
   node/js-yaml if available; report what ran), shellcheck/bash -n
   `scripts/check-python-component.sh`, and run the script once (it should pass with
   current refreshed wasm; report hash/size/time). Document the CI wiring in the two
   docs. If CI invocation would require targeting options or skip when target missing,
   make that explicit and deterministic.
3. **Gate:** `./scripts/check.sh` must be green (build, tests, clippy `-D warnings`,
   goldens, no machine-local paths). Paste the step results and any workflow verification
   commands in your report.
4. **Existing goldens must stay byte-identical.** If a golden changes, stop and report.
5. **Commit** in English with conventional prefix (`ci:` / `docs:`) and mention
   `mitosis-rs-zbh1`. Do not push. Before reporting run `git merge main` inside your
   branch; if it conflicts, stop and report the conflicted files instead of dropping
   either side's work.

## Report

Call `horch done` with one short paragraph, no backticks or `$()` (the pane shell
evaluates them): exact workflow steps added, validation run, script result, docs updated,
and gate numbers.
