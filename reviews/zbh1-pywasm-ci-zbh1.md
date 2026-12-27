# Review zbh1 pywasm-ci-zbh1

- lane: feat/pywasm-ci-zbh1 → not merged
- range: git diff main...feat/pywasm-ci-zbh1      (files touched: 3)
- reviewer: fresh general subagent, read-only (except this artifact)
- date: 2026-12-27T03:50Z

## Gate, run by the reviewer itself

| step | command | result |
|---|---|---|
| build | cargo build --workspace --locked --bins | ok |
| test | cargo test --workspace | 175 tests, 175 pass, 0 fail |
| clippy | ./scripts/clippy.sh | ok (0 warnings with -D warnings) |
| goldens | python3 scripts/compare.py | 36/36 identical (6 adapters x 6 components) |

Gate command: `CARGO_TARGET_DIR=/tmp/opencode/cargo-target-review-zbh1 ./scripts/check.sh`
in `/home/agents/workspace/projects/mitosis-rs-wt/pywasm-ci-zbh1`; exit 0, both `GREEN` steps and
`GREEN — mergeable.` / `ok: no machine-local absolute paths in 60 published files`.
A fresh target dir was used as instructed. `git status --porcelain` was empty before and after.

## Acceptance (from the bean)

- [x] Wire `scripts/check-python-component.sh` stale check into CI/release so drift is caught automatically — commit `3854ec3` (plus `dd4db61` merge of main) adds a `Check bundled Python component is up to date` step running `./scripts/check-python-component.sh` in the `test` job after clippy (release.yml:53-55) and in the `extras` job before the component build/packaging (release.yml:304-306). Both jobs install `wasm32-wasip2` (test release.yml:35-38; extras release.yml:296-298).
- [x] `pull_request` trigger for `main` added — release.yml:4-6; existing `push` already covers `branches: [main]` and `tags: ["v*"]`. PR runs keep `permissions: contents: read`; release/publish/homebrew jobs stay gated on tag/main refs so they do not publish from PRs.
- [x] Workflow YAML valid and shell syntax valid — parsed successfully with PyYAML (`/usr/bin/python3 -c "import yaml; ..."`) and node `yaml`; `bash -n scripts/check-python-component.sh` exit 0; `shellcheck scripts/check-python-component.sh` exit 0. (`actionlint` reports only pre-existing SC2129/SC2016 style warnings at unchanged lines 99 and 194.)
- [x] Script unchanged — `scripts/check-python-component.sh` blob `d5713ada9bdd6ed4072318896ba66c9a5f969ca5` identical to main, executable mode 100755; `git diff --exit-code main -- scripts/check-python-component.sh` exit 0.
- [x] Check passes in lane with refreshed wasm and catches staleness — lane run exit 0: `OK: adapters/python/mitosis_rs/mitosis_rs_component.wasm matches current core (2816474 bytes, sha256 7515ef52940942af7bab6428d6e4a86add557f28fb6e312649bc439b18a7b7c8)`; same hash/size on disk. In an isolated `/tmp/opencode/zbh1-stale-check` archive copy with one byte altered in the bundled wasm, the script exited 1 with `STALE: bundled Python component does not match current core` and printed both hashes/sizes.
- [x] Docs updated accurately — `docs/content/ADAPTERS.md` and `packaging/README.md` describe the test/extras CI checks, `wasm32-wasip2` requirement, PR/main/tag triggers and hash/size failure message, matching the workflow.
- [x] Scope clean, goldens/testdata unchanged, no artifacts/secrets — diff touches exactly `.github/workflows/release.yml`, `docs/content/ADAPTERS.md`, `packaging/README.md`; `git diff --exit-code main -- testdata scripts/check-python-component.sh adapters/python/mitosis_rs/mitosis_rs_component.wasm` exit 0; no crates/tests/.beans/scripts/check.sh touched; no new secrets or artifacts (`git diff --check` clean).

## Findings

No findings. No P1/P2/P3 issues in the lane diff.

## VERDICT: pass

All acceptance criteria are met, scope and goldens are clean, the workflow/YAML/shell checks pass, and the reviewer-run full gate is green.
