# Deploying the API app

`app.yaml` + `wasmer.toml` in this directory describe the Edge app **`wasmer-groove/mitosis-api`**
(`api.mitosis.apps.aicore.run`). The module is built from `crates/edge` for `wasm32-wasmer-wasi`
via `cargo wasix` — not from the CLI modules in the root `wasmer.toml`, which is the registry
package `teamgroove/mitosis-rs`.

## One command

```bash
scripts/deploy-edge.sh              # build, deploy, verify /health
scripts/deploy-edge.sh --dry-run    # build only, deploy nothing
VERSION=0.0.7 scripts/deploy-edge.sh
```

The script:

1. checks `wasmer` and `cargo-wasix`,
2. derives the app package version: it follows the release tag once the tag overtakes the manifest
   version, and bumps the patch otherwise — so the version only ever moves forward,
3. builds `target/wasm32-wasmer-wasi/release/mitosis-edge.wasm`,
4. sets that version in `wasmer.toml` (the working copy is restored on exit),
5. runs `wasmer deploy --dir deploy --non-interactive --publish-package --bump`,
6. polls `/health` and fails unless the reported version matches `crates/edge/Cargo.toml`.

`WASMER_TOKEN` must be set. `private = true` in the manifest is not negotiable: a published
package cannot be made private again.

## In CI

`.github/workflows/release.yml` has the job `deploy-edge`, which runs on a `v*` tag — but only when
the repository variable `WASMER_EDGE_DEPLOY=true` exists. Set it once under
*Settings → Variables → Actions* to switch the automation on.

## Known blocker (as of 2026-12-25)

The WASIX build does not run on the current toolchain:

```
oxc_ast@0.164.0 requires rustc 1.98.0
cargo-wasix 0.1.34 bundles rustc 1.97.1-dev   (latest release, crates.io 2026-09-03)
```

`cargo wasix build` therefore fails before a single line of our code is compiled, and
`scripts/deploy-edge.sh` exits with code 3 and that message instead of pretending to deploy.
Downgrading oxc is not a shortcut: 0.162 and 0.163 declare `rust-version = 1.98` as well.

Unblock options, in order of preference:

1. Wait for a `cargo-wasix` release whose bundled rustc is >= 1.98 — nothing else changes.
2. Drop to an oxc version that still accepts 1.97 (needs a search across several minor releases
   and a codegen re-verification against the 90 gate cases).
3. Replace the WASIX app with a `wasm32-wasip2` component using `wasi:http/incoming-handler`
   (no sockets needed, no cargo-wasix) — a rewrite of `crates/edge`, not a config change.

Until one of these lands, the app on Edge stays at the version that was deployed by hand
(`/health` reports `0.0.1` while the repository is at `0.0.2`).
