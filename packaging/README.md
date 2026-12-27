# Releases and packaging

This directory collects the package-manager recipes around the
GitHub releases of `teamgroove/mitosis-rs`.

## Release workflow

`.github/workflows/release.yml` runs on tag push (`v*`, e.g. `v0.0.5`) and
builds per target:

| Target | Triple | Artifact |
|---|---|---|
| Linux x64 (glibc) | `x86_64-unknown-linux-gnu` | `mitosis-rs-vX.Y.Z-x86_64-unknown-linux-gnu.tar.gz` |
| Linux x64 (musl) | `x86_64-unknown-linux-musl` | `mitosis-rs-vX.Y.Z-x86_64-unknown-linux-musl.tar.gz` |
| Linux arm64 | `aarch64-unknown-linux-gnu` | `mitosis-rs-vX.Y.Z-aarch64-unknown-linux-gnu.tar.gz` |
| macOS arm64 | `aarch64-apple-darwin` | `mitosis-rs-vX.Y.Z-aarch64-apple-darwin.tar.gz` |
| macOS x64 | `x86_64-apple-darwin` | `mitosis-rs-vX.Y.Z-x86_64-apple-darwin.tar.gz` |
| Windows x64 | `x86_64-pc-windows-msvc` | `mitosis-rs-vX.Y.Z-x86_64-pc-windows-msvc.zip` |

Each archive contains `mitosis-rs`, `mitosis-rs-build` (`.exe` on Windows),
`LICENSE` and `README.md`. The workflow additionally publishes a `.sha256` per
artifact, a `SHA256SUMS`, `mitosis_rs_component.wasm` (`wasm32-wasip2`) and —
when jco is available — `js-out.tar.gz` (jco transpilation of `adapters/js/out`;
release asset name without slash).

Only the needed crates are built: `-p mitosis-rs-cli -p mitosis-rs-build`.
`crates/build` does not depend on esbuild (the esbuild mention in `docs/BUILD.md`
refers to non-transpiled JS/TS files); it is pure Rust and is therefore built on
all targets. The wasm component is produced in the separate `extras` job for
`wasm32-wasip2` only (`-p mitosis-rs-component`). On pull requests, pushes
to `main` and tag pushes, both the `test` job (which installs the
`wasm32-wasip2` target) and the `extras` job run
`scripts/check-python-component.sh` before packaging; a bundled Python
component that differs from a fresh build of the current core fails the
workflow with both hashes and sizes, so drift cannot reach a release.

## Homebrew

`packaging/homebrew/mitosis-rs.rb` is the binary-only formula for the tap
`teamgroove/homebrew-tap` (`Formula/mitosis-rs.rb`). It supports macOS
arm64/x64 and Linux x64/arm64 (glibc) and installs `mitosis-rs` as well as
`mitosis-rs-build`.

The repo template tracks the current release (`0.0.5`) and keeps placeholder
hashes `__SHA256_*__` because they only exist after the tag build. The
`homebrew-tap` job in the release workflow regenerates the formula on tag push
and pushes it to `teamgroove/homebrew-tap` (`TAP_TOKEN` secret required).

To generate it locally after a release:

```sh
gh release download v0.0.5 --pattern SHA256SUMS --dir /tmp/mitosis-release
node scripts/brew-formula.mjs /tmp/mitosis-release/SHA256SUMS --version v0.0.5
```

The script replaces version and all four `sha256` values, checks for 64-character
hex values and aborts on missing entries. Then commit the generated file as
`Formula/mitosis-rs.rb` in `teamgroove/homebrew-tap` (or let the release workflow
do it with `TAP_TOKEN`).

## Installer

`scripts/install.sh` is POSIX `sh` for `curl -fsSL … | sh`:

```sh
curl -fsSL https://raw.githubusercontent.com/teamgroove/mitosis-rs/main/scripts/install.sh | sh
curl -fsSL https://raw.githubusercontent.com/teamgroove/mitosis-rs/main/scripts/install.sh | sh -s -- --version v0.0.5 --dir "$HOME/bin"
```

The installer detects Linux/macOS and x86_64/arm64 (Linux x64 additionally
glibc/musl), downloads `SHA256SUMS` and the matching tarball, verifies the SHA256 and
installs to `~/.local/bin` (changeable via `--dir`). `MITOSIS_RS_BASE_URL`
allows tests against a local mirror.

## Door matrix

| Door | In-repo state | Availability / blocker |
|---|---|---|
| GitHub Releases + `install.sh` | Release workflow builds the six archives, wasm extras and `SHA256SUMS`; installer verifies and installs | Available for published `v*` tags; no package-manager account needed in this repo |
| Homebrew | Formula template `packaging/homebrew/mitosis-rs.rb` (v0.0.5, placeholder hashes) and `scripts/brew-formula.mjs`; release workflow regenerates the formula | External blocker: the separate `teamgroove/homebrew-tap` repo must be updated (push needs `TAP_TOKEN`); the repo template alone does not update the tap |
| npm | Main template `packaging/npm/mitosis-rs/` (v0.0.5) plus `scripts/npm-packages.mjs` for the six platform packages and `--pack` | Unpublished; no `mitosis-rs`/`@teamgroove/mitosis-rs-*` package is on npm. Blocker: npm account, scope/names and publish credentials |
| crates.io | All six workspace crates have `description`, `license`, `repository`, `authors`; path dependencies carry `version = "0.0.5"` | Unpublished. `cargo publish --dry-run` for `mitosis-rs-core` packages locally; dependent crates wait for core on the registry. Blocker: crates.io token and publish order (core first, then cli/build) |
| PyPI | Python adapter in `adapters/python/` with `pyproject.toml` (v0.0.5) and bundled component; source install via `pip install -e adapters/python` | Unpublished; no PyPI release or release job. Blocker: PyPI account/Trusted Publisher |
| Wasmer registry | `wasmer.toml` (v0.0.5) and release workflow `publish-registry` job | Gated on the `WASMER_TOKEN` repository secret |

### npm — scaffold prepared, not published

`packaging/npm/mitosis-rs/` is the thin main package (`mitosis-rs`,
`bin` entries for `mitosis-rs` and `mitosis-rs-build`) that loads the matching
platform binary as an optional dependency (pattern like esbuild). Its template
version tracks the workspace release (currently `0.0.5`); the generator rewrites
the main package version and all optional dependency versions from `--version`.
`scripts/npm-packages.mjs` generates the six platform packages
`@teamgroove/mitosis-rs-<platform>` (with `os`/`cpu`/`libc` filters) from the
release archives and can pack them directly:

```sh
node scripts/npm-packages.mjs --version v0.0.5 --releases <release-assets> --out dist/npm --pack
```

Not automatic in the release workflow because publication needs an npm account
and the `@teamgroove` scope, and the package names must be reserved/checked
first. After that: publish the platform packages first, then `mitosis-rs` with
`npm publish --access public`. Until then `npm install mitosis-rs` is not a
supported door.

### crates.io — metadata prepared, publication pending

Every workspace crate now carries `description`, `license`, `repository` and
`authors`, `mitosis-rs-core` is versioned `0.0.5`, and all path dependencies on
it include `version = "0.0.5"`. Locally,
`cargo publish --dry-run -p mitosis-rs-core --allow-dirty --registry crates-io`
packages successfully. Dependent packages (`mitosis-rs-cli`, `mitosis-rs-build`,
`mitosis-rs-component`, `mitosis-rs-validate`, `mitosis-rs-edge`) cannot be
packaged against the registry until `mitosis-rs-core` is published. Needed
later: publish `core`, then `mitosis-rs-cli` (and `mitosis-rs-build`) with a
crates.io token. The command will be
`cargo install mitosis-rs-cli --bin mitosis-rs` (package name is
`mitosis-rs-cli`; `cargo install mitosis-rs` would hit a different/unpublished
package name). Nothing is published yet.

### PyPI — adapter exists, publication pending

`adapters/python/` contains the Python adapter package (`mitosis-rs` v0.0.5 in
`pyproject.toml`) and can be installed from a checkout with
`pip install -e adapters/python` (or the `uv pip` equivalent in
`adapters/python/README.md`). The adapter bundles
`adapters/python/mitosis_rs/mitosis_rs_component.wasm`;
`scripts/check-python-component.sh` verifies it against a fresh build of the
current core, and `--refresh` rebuilds and replaces it; the check is
wired into the release workflow so drift fails CI before a release. There is no
`mitosis-rs` release on PyPI and no release-workflow publication step;
publishing needs a PyPI account/Trusted Publisher (external blocker).

### apt/rpm/AUR — later

- **apt/rpm:** without external hosting a signed repository via GitHub Pages
  (`gh-pages`) and CI GPG keys would be feasible; key management, signing and
  the decision for a dedicated apt/rpm repo branch are still open. No half-built
  repo.
- **AUR:** needs an AUR account plus SSH key and is therefore done later.

## Verification

CI itself cannot be run locally. Locally verified:

```sh
cargo build --release
cargo publish --dry-run -p mitosis-rs-core --allow-dirty --registry crates-io
node -e "JSON.parse(require('node:fs').readFileSync('packaging/npm/mitosis-rs/package.json', 'utf8'))"
ruby -c packaging/homebrew/mitosis-rs.rb
bash -n scripts/install.sh
node --check scripts/brew-formula.mjs
node --check scripts/npm-packages.mjs
```

The workflow is additionally checked via YAML parse (and `actionlint` if
available).
