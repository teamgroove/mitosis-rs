# Lane doors-l1l8 — package-manager doors missing vs docs (l1l8)

## Why

Epic `mitosis-rs-jg4c` drift 3 (`mitosis-rs-l1l8`): npm/crates.io/PyPI publication
doors do not exist while docs advertise some of them. Audit docs against actual
packaging, add any in-repo publication/config wiring that needs no credentials, or
correct docs to stop advertising unavailable doors. Read the bean body with
`beans show mitosis-rs-l1l8`.

## Read with lean-ctx — mandatory

In opencode the ctx servers are reached through the `execute` tool, for example
`await tools["lean-ctx"].ctx_read({ path: "/abs/file" })`,
`await tools["lean-ctx"].ctx_search({ pattern: "crates.io", path: "/abs/repo" })`,
`await tools["lean-ctx"].ctx_shell({ command: "./scripts/check.sh", cwd: "/abs/repo" })`.
For structural questions use `await tools["codegraph"].codegraph_explore({ query: "...", projectPath: "/home/agents/workspace/projects/mitosis-rs-wt/doors-l1l8" })`
first, then `ctx_search`.

- Files: `ctx_read` / `ctx_multi_read`, never `cat` / `head` / `sed -n`.
- Searches: `ctx_search`, never `grep -rn` / `find` over the tree.
- Build and test output: `ctx_shell` (summary only), not raw shell.
- Large diffs: `ctx_delta`.
- Raw `grep` only when ctx cannot answer the question, and then with a bounded pattern.

If the spawned agent has no ctx tools at all, stop and report it instead of reading raw:
that is a misconfigured lane, not a licence to burn context.

## Where the code is

- Package recipes/status: `packaging/README.md`, `packaging/npm/mitosis-rs/package.json`,
  `scripts/npm-packages.mjs`, `packaging/homebrew/mitosis-rs.rb`.
- Crate metadata: `Cargo.toml`, `crates/core/Cargo.toml`, `crates/cli/Cargo.toml`,
  `crates/build/Cargo.toml`, `crates/component/Cargo.toml`.
- User-facing docs: `README.md`, `docs/content/ADAPTERS.md`, `docs/content/BUILD.md`
  and other `docs/content/*.md` that mention install/publish doors.
- Release workflow: `.github/workflows/release.yml`.

## Rules

1. **Allowed files.** Touch only: `packaging/**`, `README.md`, `docs/content/*.md`,
   `Cargo.toml`/`crates/*/Cargo.toml` only if needed for crates.io metadata/version
   dependency and `Cargo.lock` if unavoidable, `scripts/npm-packages.mjs` or new
   packaging checks under `scripts/`. Do **not** touch Rust source under
   `crates/*/src/**`, `testdata/golden/**`, `testdata/components/**`, `.beans/**`,
   `scripts/check.sh` (report proposed gate additions to coordinator).
2. **Acceptance.** Produce a short factual matrix of doors: Homebrew (repo formula
   template fixed in i52p; external tap push pending), npm (scaffold/prep vs
   unpublished), crates.io (metadata/dependency publishability state), PyPI (status),
   GitHub releases/installer. Then either (a) add safe in-repo preparation that does
   not require credentials (e.g. crate metadata/version dependency so `cargo publish
   --dry-run` can progress, npm package prep/docs, package scripts) with verification
   commands, or (b) correct docs that advertise doors as if available. Never claim a
   publication happened or needs credentials here; report external blockers clearly.
3. **Gate:** `./scripts/check.sh` must be green (build, tests, clippy `-D warnings`,
   goldens, no machine-local paths). Paste the step results in your report, plus any
   packaging verification commands (node --check, cargo metadata/publish dry-run if
   feasible).
4. **Existing goldens must stay byte-identical.** If a golden changes, stop and report.
5. **Commit** in English with conventional prefix (`docs:` / `chore(packaging):`) and
   mention `mitosis-rs-l1l8`. Do not push. Before reporting run `git merge main` inside
   your branch; if it conflicts, stop and report the conflicted files instead of dropping
   either side's work.

## Report

Call `horch done` with one short paragraph, no backticks or `$()` (the pane shell
evaluates them): the door matrix result, what in-repo wiring or doc corrections changed,
external blockers left, and gate numbers.
