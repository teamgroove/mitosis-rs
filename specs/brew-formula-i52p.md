# Lane brew-formula-i52p — Homebrew formula version drift (i52p)

## Why

Epic `mitosis-rs-jg4c` drift 1: the Homebrew formula in
`packaging/homebrew/mitosis-rs.rb` still says `version "0.0.2"` while v0.0.3 is the
released version and docs advertise `brew install teamgroove/tap/mitosis-rs`. Read bean
`mitosis-rs-i52p` with `beans show mitosis-rs-i52p`.

## Read with lean-ctx — mandatory

In opencode the ctx servers are reached through the `execute` tool, for example
`await tools["lean-ctx"].ctx_read({ path: "/abs/file.rs" })`,
`await tools["lean-ctx"].ctx_search({ pattern: "brew-formula", path: "/abs/repo" })`,
`await tools["lean-ctx"].ctx_shell({ command: "./scripts/check.sh", cwd: "/abs/repo" })`.
For structural questions use `await tools["codegraph"].codegraph_explore({ query: "...", projectPath: "/home/agents/workspace/projects/mitosis-rs-wt/brew-formula-i52p" })`
first, then `ctx_search`. After edits run `codegraph sync` in the worktree.

- Files: `ctx_read` / `ctx_multi_read`, never `cat` / `head` / `sed -n`.
- Searches: `ctx_search`, never `grep -rn` / `find` over the tree.
- Build and test output: `ctx_shell` (summary only), not raw shell.
- Large diffs: `ctx_delta`.
- Raw `grep` only when ctx cannot answer the question, and then with a bounded pattern.

If the spawned agent has no ctx tools at all, stop and report it instead of reading raw:
that is a misconfigured lane, not a licence to burn context.

## Where the code is

- `packaging/homebrew/mitosis-rs.rb` — formula template (version currently 0.0.2,
  placeholders `__SHA256_*__`).
- `scripts/brew-formula.mjs` — fills SHA256 values and version from SHA256SUMS/tag.
- `packaging/README.md` — Homebrew generation docs and examples (`v0.0.2`).
- `README.md` — install section mentions `brew install teamgroove/tap/mitosis-rs`.
- `.github/workflows/release.yml` — `homebrew-tap` job regenerates and pushes the tap
  formula on tag push; inspect only (do not edit unless a concrete bug requires it and
  you report it).
- Version source: `Cargo.toml` / crate versions (currently 0.0.3); check actual value.

## Rules

1. **Allowed files.** Only touch:
   - `packaging/homebrew/mitosis-rs.rb`
   - `scripts/brew-formula.mjs`
   - `packaging/README.md`
   - `README.md` (only install/version wording if stale)
   - a new focused test script under `scripts/` only if you need it to verify the
     generator locally (do not edit `scripts/check.sh`).
   Do **not** touch Rust crates, other docs/content files unless a stale version there
   is directly part of this drift (report it to the coordinator instead of widening),
   `.beans/**`, `scripts/check.sh`, `testdata/**`.
2. **Acceptance.** The repo Homebrew formula template and the documented generation flow
   point at the current release v0.0.3, and `node scripts/brew-formula.mjs` generates a
   formula with version `0.0.3` and all four SHA256 placeholders replaced from a sample
   SHA256SUMS (verify with a temp file; keep placeholder hashes in the committed
   template until real assets exist). `ruby -c packaging/homebrew/mitosis-rs.rb` and
   `node --check scripts/brew-formula.mjs` pass. If the release workflow already
   regenerates the formula on tags, state clearly that the external tap repo
   `teamgroove/homebrew-tap` still needs its formula updated externally (no credentials
   here) and what exact change is needed.
3. **Gate:** `./scripts/check.sh` must be green (unchanged Rust code still passes).
   Paste the step results in your report.
4. **Existing goldens must stay byte-identical.** If a golden changes, stop and report.
5. **Commit** in English with conventional prefix (`fix(packaging):` / `docs:`) and
   mention `mitosis-rs-i52p`. Do not push. Before reporting run `git merge main` inside
   your branch; if it conflicts, stop and report the conflicted files instead of dropping
   either side's work.

## Report

Call `horch done` with one short paragraph, no backticks or `$()` (the pane shell
evaluates them): what changed, local verification of brew-formula output, exact external
tap action still needed, and gate numbers.
