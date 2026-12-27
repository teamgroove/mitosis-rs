# Review i52p brew-formula-i52p

- lane: feat/brew-formula-i52p → not merged
- range: git diff main...feat/brew-formula-i52p      (files touched: 3)
- reviewer: fresh general subagent, read-only (only this file written)
- date: 2026-12-27T03:00Z

## Gate, run by the reviewer itself

| step | command | result |
|---|---|---|
| build | cargo build --workspace --locked --bins | ok |
| test | cargo test --workspace | 162 tests, 162 pass, 0 fail |
| clippy | ./scripts/clippy.sh | ok, 0 warnings with -D warnings |
| goldens | python3 scripts/compare.py | 36/36 identical (IR, react, svelte, vue, html, solid; 6 cases each) |

All four steps were run via `./scripts/check.sh` in `/home/agents/workspace/projects/mitosis-rs-wt/brew-formula-i52p` (exit 0, `GREEN — mergeable.`).

Additional local verification in the lane worktree:

- `ruby -c packaging/homebrew/mitosis-rs.rb` → `Syntax OK`.
- `node --check scripts/brew-formula.mjs` → ok.
- Manual temp `SHA256SUMS` with four v0.0.3 asset names (`aarch64/x86_64-apple-darwin`, `aarch64/x86_64-unknown-linux-gnu`) + `node scripts/brew-formula.mjs ... --version v0.0.3 --out <tmp>` → output has `version "0.0.3"`, zero `__SHA256` placeholders, and all four `sha256` values replaced; `ruby -c` on generated file passes.
- Added `./scripts/brew-formula-test.sh` → `brew-formula test ok` (covers syntax, template version/placeholder count, generation, version inference from SHA256SUMS filenames, `ruby -c` of generated file, failure on incomplete SHA256SUMS).
- `git diff --stat main...feat/brew-formula-i52p -- testdata/golden testdata/components` → empty; goldens/components byte-identical.
- `git status --porcelain` before and after all runs → clean in lane worktree, unchanged.
- Diff contains no machine-local paths; committed `scripts/check.sh` in this branch has the four steps above (the `check-no-local-paths.py` step exists only as uncommitted work in the main checkout, not on this branch).

## Acceptance (from the bean)

- [x] Formula template points at v0.0.3 and keeps placeholder hashes — `packaging/homebrew/mitosis-rs.rb` line 4 is `version "0.0.3"`; all four `__SHA256_*__` placeholders remain (one each); no real hashes committed.
- [x] Docs/template updated to v0.0.3 — `packaging/README.md` release/workflow, local generation, installer and npm examples now show `v0.0.3`/`0.0.3`; `README.md` install section has no stale `0.0.2` (only `brew install teamgroove/tap/mitosis-rs` and generic `--version vX.Y.Z`, so no edit needed).
- [x] `scripts/brew-formula.mjs` generates version 0.0.3 and replaces all four SHA256 placeholders from a sample SHA256SUMS — verified manually and by `scripts/brew-formula-test.sh`; no placeholders left, generated file passes `ruby -c`.
- [x] `ruby -c` and `node --check` pass — recorded above.
- [x] Scope clean — only `packaging/README.md`, `packaging/homebrew/mitosis-rs.rb`, and new `scripts/brew-formula-test.sh` touch the diff; no Rust crates, `.beans`, `testdata`, `scripts/check.sh`, other docs, artifacts or secrets (the only `TAP_TOKEN` mentions are documentation references in `packaging/README.md`).
- [x] External tap action reported — repo cannot update `teamgroove/homebrew-tap` without credentials. Remaining external action: update `teamgroove/homebrew-tap` `Formula/mitosis-rs.rb` to version `0.0.3` with the four real SHA256 values from the v0.0.3 release `SHA256SUMS` (download `gh release download v0.0.3 --pattern SHA256SUMS`, generate with `node scripts/brew-formula.mjs ... --version v0.0.3`, commit under `Formula/mitosis-rs.rb`), or rerun the release workflow's `homebrew-tap` job on tag `v0.0.3` with `TAP_TOKEN` configured.

## Findings

- None (no P1/P2/P3).

## VERDICT: pass

The template/docs now track v0.0.3 with placeholders retained, generator output and syntax checks are verified, scope and goldens are clean, and the full gate is green; only the external `teamgroove/homebrew-tap` formula update remains outside this repo.
