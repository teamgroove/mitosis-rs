# Review l1l8 doors-l1l8

- lane: feat/doors-l1l8 → not merged
- range: git diff main...feat/doors-l1l8      (files touched: 10)
- reviewer: fresh general subagent, read-only (wrote only this review file)
- date: 2026-12-27T03:20Z

## Gate, run by the reviewer itself

| step | command | result |
|---|---|---|
| build | cargo build --workspace --locked --bins | ok |
| test | cargo test --workspace | 166 tests, 166 pass, 0 fail |
| clippy | ./scripts/clippy.sh | ok (0 warnings with -D warnings) |
| goldens | python3 scripts/compare.py | 36/36 identical |

Full chain `./scripts/check.sh` finished `GREEN — mergeable.` in the lane worktree
`/home/agents/workspace/projects/mitosis-rs-wt/doors-l1l8` (commits `9296223` +
merge of `main` at `84abc73`).

## Acceptance (from the bean)

- [x] Docs audited against actual npm/crates.io/PyPI doors; unavailable doors no longer
  advertised as available. README now shows installer + explicitly says Homebrew tap update
  pending, npm not published, crates.io not published, PyPI not published and source-only
  install; `packaging/README.md` has a full Door matrix with external blockers;
  `docs/content/BUILD.md` wasmer version corrected `0.0.2` → `0.0.3`. Repo grep found no
  stale `0.0.1`/`0.0.2` under `README.md`, `packaging/`, or `docs/content/BUILD.md`, and no
  unqualified `brew install` / `cargo install` / `npm install` / `pip install` claim.
- [x] In-repo publication/config prep needs no credentials: all six workspace crates
  (`core`, `cli`, `build`, `component`, `edge`, `validate`) have `version = "0.0.3"`,
  `description`, `license = "MIT"`, `repository`, `authors`; all five dependent crates
  reference `mitosis-rs-core = { path = "../core", version = "0.0.3" }`.
  `packaging/npm/mitosis-rs/package.json` is `mitosis-rs@0.0.3` with six optional platform
  deps all at `0.0.3`, matching `scripts/npm-packages.mjs` platform list; bins/lib exist and
  generator copies root `LICENSE`.
- [x] Lane claim verified: `cargo publish --dry-run -p mitosis-rs-core --allow-dirty
  --registry crates-io` succeeded locally — packaged 34 files, 1.1MiB (205.2KiB compressed),
  compiled and aborted upload only because dry-run. Dependent probe
  `cargo publish --dry-run -p mitosis-rs-cli --allow-dirty --registry crates-io` failed with
  `no matching package named mitosis-rs-core found` (local cargo-wasix `.cargo/config.toml`
  replaces crates-io with the wasix index; worktree checked clean afterwards), consistent
  with dependents awaiting core publication.
- [x] External blockers reported honestly: `teamgroove/homebrew-tap` push needs `TAP_TOKEN`;
  npm account/scope/names and publish credentials; crates.io token and core-first publish
  order; PyPI account/Trusted Publisher; `WASMER_TOKEN` for the registry job.
- [x] Scope respected: `git diff --name-status main...feat/doors-l1l8` touched exactly 10
  allowed files — `README.md`, `docs/content/BUILD.md`, `packaging/README.md`,
  `packaging/npm/mitosis-rs/package.json`, and six `crates/*/Cargo.toml` (metadata/versioned
  path deps only). No Rust source, testdata, `.beans`, `scripts/check.sh`, or `Cargo.lock`
  changes; no binaries/artifacts/secrets. `git status --porcelain` clean before and after.
- [x] Packaging checks run by reviewer: `node --check scripts/npm-packages.mjs` ok,
  `node --check scripts/brew-formula.mjs` ok, `ruby -c packaging/homebrew/mitosis-rs.rb`
  Syntax OK, `bash -n scripts/install.sh` ok, npm package JSON parses with version 0.0.3 and
  six `0.0.3` optional deps.
- [x] Goldens/testdata byte-identical: `git diff main...feat/doors-l1l8 -- testdata` empty,
  and `python3 scripts/compare.py` matched 36/36 outputs.

## Findings

No P1/P2/P3 findings.

## VERDICT: pass

All acceptance criteria and the full gate pass in the lane worktree, with docs matching the
prepared-but-unpublished package-manager doors and scope kept to packaging/docs/manifests.
