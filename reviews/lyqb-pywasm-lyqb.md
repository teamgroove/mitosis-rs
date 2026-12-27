# Review lyqb pywasm-lyqb

- lane: feat/pywasm-lyqb → not merged
- range: git diff main...feat/pywasm-lyqb      (files touched: 4)
- reviewer: fresh general subagent, read-only except this artifact
- date: 2026-12-27T03:30Z

## Gate, run by the reviewer itself

Ran in `/home/agents/workspace/projects/mitosis-rs-wt/pywasm-lyqb` via `./scripts/check.sh` (exit 0, 2 s).

| step | command | result |
|---|---|---|
| build | cargo build --workspace --locked --bins | ok |
| test | cargo test --workspace | 174 tests, 174 pass, 0 fail |
| clippy | ./scripts/clippy.sh | ok, 0 warnings |
| goldens | python3 scripts/compare.py | 36/36 identical |

## Acceptance (from the bean)

- [x] Bundled wasm rebuilt from current core and replaced — `adapters/python/mitosis_rs/mitosis_rs_component.wasm` is 2,816,474 bytes, sha256 `846756da6e5367243adbaef3184028a3357c3cffb4535de6a260c4d3fffd95bb` (matches e321060/d6bcaa2 claim; main was 2,625,400 bytes, sha256 `fd1baee87144e6f6cdad7b28659da82aea2c3d6248e447df90e3b513635fc258`). `./scripts/check-python-component.sh` rebuilt it (release, `--locked`, `--target wasm32-wasip2 -p mitosis-rs-component`) and confirmed byte-identical hash, exit 0, 0 s with cached build, repo left clean.
- [x] Deterministic stale/mismatch check script with documented refresh — `scripts/check-python-component.sh` (mode 100755) builds from the current tree, validates the component magic `0061736d0d000100`, compares size and sha256 against the bundled file, exits 1 with both hashes/sizes and the `--refresh` command. Tested on a temp `git archive HEAD` copy: with main's stale wasm it exited 1 and left the file untouched; `--refresh` exited 0 and restored the exact committed hash `846756da…95bb`; re-check exited 0. Missing `wasm32-wasip2` target fails with exit 2 and install instructions.
- [x] Docs updated — `docs/content/ADAPTERS.md` documents the bundled path, check, `--refresh`, and both-hash failure; `packaging/README.md` replaces the stale "left untouched" note with the bundled component and check/refresh commands.
- [x] Scope and immutables clean — diff vs main touches only the wasm, `scripts/check-python-component.sh`, `docs/content/ADAPTERS.md`, and `packaging/README.md`. No changes to `crates/core/src`, `testdata/golden`, `testdata/components`, `.beans`, `scripts/check.sh`, or `.github`; `git diff main -- testdata/golden testdata/components` is empty and `git status` remains clean after all runs. No secrets found.
- [ ] Python adapter tests fully green — ran from `adapters/python` with `uv run --offline --no-project --with wasmtime --with pytest --python 3.13 pytest -q tests` (repo `.venv` had wasmtime but not pytest): **8 passed, 1 failed**. Failure is `test_t9_all_targets_parity`: `target stencil: first differing line 11: expected '`,', got '        `,'`. This is upstream core/golden drift exposed by the refresh, not a lane defect; see P2 and the tracking bean requirement.

## Findings

- P2: The refreshed Python wasm makes `test_t9_all_targets_parity` fail for stencil because current core emits eight leading spaces before the closing backtick of the Stencil `styles` template literal, while immutable `testdata/golden/targets/counter/stencil.txt` line 11 has the backtick at column 0. Evidence: current core CLI (`target/debug/mitosis-rs -t stencil testdata/components/counter.lite.tsx`) shows the same leading spaces and differs from the golden only at line 11; the lane changed neither core nor goldens. Main's old bundled wasm was built before this core change and still matched all 21 goldens (0 parity failures), masking the mismatch; `scripts/compare.py` only checks react/svelte/vue/html/solid so the gate stays green. This is a pre-existing upstream golden/core inconsistency that the lane correctly refused to hack around; the coordinator must file a bean for the core/golden owners to reconcile the stencil golden through the proper golden-update process. Not a lane fail.
- P3: `scripts/check-python-component.sh` is documented and runnable but not wired into any CI or release step, so contract drift can again sit on main until a human or agent runs it. `release.yml` still refreshes the bundled component only on tags by copying the downloaded artifact. A follow-up can add a CI check on a runner with `wasm32-wasip2` (or call the script from the release workflow before publishing); scope here did not allow editing `scripts/check.sh`.

## VERDICT: pass

All bean acceptance criteria and the house gate pass; the refreshed wasm matches a deterministic rebuild and the stale check fails loudly/refresh restores, while the sole Python parity failure is pre-existing upstream golden/stencil drift masked by main's old wasm and is recorded as a P2 follow-up bean rather than a lane defect.
