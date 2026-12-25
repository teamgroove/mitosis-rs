# Deploying the API app

`app.yaml` + `wasmer.toml` in this directory describe the Edge app **`wasmer-groove/mitosis-api`**
(`api.mitosis.apps.aicore.run`). The module is built from `crates/edge` for `wasm32-wasmer-wasi`
via `cargo wasix` — not from the CLI modules in the root `wasmer.toml`, which is the registry
package `wasmer-groove/mitosis-rs`.

## One command

```bash
scripts/deploy-edge.sh              # build, deploy, verify /health
scripts/deploy-edge.sh --dry-run    # build only, deploy nothing
VERSION=0.0.7 scripts/deploy-edge.sh
```

The script:

1. checks `wasmer` and `cargo-wasix`,
2. builds `target/wasm32-wasmer-wasi/release/mitosis-edge.wasm`,
3. runs `wasmer deploy --dir deploy --non-interactive --publish-package --bump` — the registry
   assigns the next free package version; a version derived from the manifest breaks as soon as
   one was published by a hand deploy,
4. polls `/health` and fails unless the reported version matches `crates/edge/Cargo.toml`.

`WASMER_TOKEN` must be set in CI; locally the CLI's stored login (`wasmer login`) is enough — the
script probes `wasmer whoami` before touching anything. `private = true` in the manifest is not
negotiable: a published package cannot be made private again.

## In CI

`.github/workflows/release.yml` has the job `deploy-edge`. It runs on a `v*` tag (switched on with
the repository variable `WASMER_EDGE_DEPLOY=true`) and also on `workflow_dispatch` with the input
`deploy_edge: true` — that is the way to roll out without cutting a release.

Verified end to end on 2026-12-25 (run 51795161642): tag pipeline green, app version `v8`,
`/health` reporting `0.0.3`.

One environment quirk is baked into the job: the runner's gcc refuses to link the host build
scripts (`collect2: fatal error: cannot find 'ld'`) although `binutils` is installed and the
identical rustc call succeeds on a normal machine. The job therefore sets
`CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_LINKER=clang` plus `-C link-arg=-fuse-ld=lld`, which keeps
gcc out of the host link path. Remove it only with a run that proves the plain path works.

## Why oxc is pinned at 0.158 (2026-12-25)

The WASIX build needs a toolchain that bundles rustc 1.97:

```
cargo-wasix 0.1.34 (latest, crates.io 2026-09-03)  → rustc 1.97.1-dev
oxc 0.159+                                        → rust-version 1.98.0
oxc 0.158                                         → rust-version 1.97.0   ← used
```

`crates/core` and `crates/build` therefore depend on `0.158.0` (caret range `<0.159`, so
`cargo update` cannot leave the line on its own), and `vendor/oxc_sourcemap` is the 9.0.0 source
with `crate-type = ["rlib"]` — the upstream cdylib target cannot link for `wasm32-wasmer-wasi`
(`scrt1.o: undefined symbol: __wasi_init_tp`).

Bumping oxc past 0.158 breaks `crates/edge` and nothing else, so `cargo test` and the gate stay
green while the deploy silently stops working. `scripts/deploy-edge.sh` fails with exit 3 and the
toolchain message in exactly that case. Unblock by upgrading `cargo-wasix` to a release whose rustc
is >= 1.98, then raising the oxc pins.

The app on Edge runs the build from 2026-12-25 (`/health` reports `0.0.2`), the first one deployed
by this script rather than by hand.
