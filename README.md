# mitosis-rs

[![unofficial port of BuilderIO/mitosis](https://img.shields.io/badge/unofficial%20port%20of-BuilderIO%2Fmitosis-1f6feb?logo=github&logoColor=white)](https://github.com/BuilderIO/mitosis)

An unofficial port of [BuilderIO/mitosis](https://github.com/BuilderIO/mitosis) — the Mitosis
compiler rewritten in Rust, as a binary and as a WebAssembly component.

> **Not official.** This project is a fork and port and is not affiliated with Builder.io,
> nor endorsed by them. The original — documentation, issues, the original implementation —
> lives at <https://github.com/BuilderIO/mitosis>.

<p align="center">
  <a href="https://raw.githubusercontent.com/teamgroove/mitosis-rs/main/docs/content/diagrams/construction.png" target="_blank" rel="noopener"><img src="docs/content/diagrams/construction.png" width="49%" alt="One core, three artifacts: BuilderIO/mitosis in JavaScript, the Rust core, and from it the CLI binary, the wasm component and the Edge service"></a>
  <a href="https://raw.githubusercontent.com/teamgroove/mitosis-rs/main/docs/content/diagrams/targets.png" target="_blank" rel="noopener"><img src="docs/content/diagrams/targets.png" width="49%" alt="One *.lite.tsx component compiled by mitosis-rs into 21 targets"></a>
</p>

## What Mitosis was, and what it is here

Mitosis compiles a component (`*.lite.tsx`) into many targets: React, Svelte, Vue, Angular,
Solid, Lit and others.

The original is a JavaScript program. It runs wherever Node runs — and nowhere else. Even the
attempt to run it in the browser stayed in JavaScript: a Node bundle wrapped with Javy, 14 MB,
with the same limits (no filesystem, no `argv`, a fraction of a second per run).

`mitosis-rs` is the compiler as a Rust binary and as a WebAssembly component
(`wasm32-wasip2`). The binary needs no Node. The component runs wherever there is a wasm host:
in the browser, in Node, in Python, in C. The compiler no longer depends on a runtime.

For example: the [demo page](https://mitosis-wasm-demo.apps.aicore.run) compiles in the browser
while you type — the same wasm component that drives the command line.

## What it does

**21 targets:** `react`, `svelte`, `vue`, `html`, `solid`, `angular`, `qwik`, `stencil`, `lit`,
`alpine`, `customElement`, `liquid`, `marko`, `mitosis`, `preact`, `reactNative`, `rsc`, `swift`,
`taro`, `template`, `webcomponent`.

**Two modes.**

- *Standard* — the output we consider correct. Known bugs of the original are fixed; what was
  changed is listed in [`docs/content/COMPAT.md`](docs/content/COMPAT.md).
- *Compatibility* (`--compat`) — the output matches the original. That remains the yardstick:
  90 of 90 cases (`docs/content/GATE.md`).

Not supported: `mitosis.config.js` (no JavaScript is executed in Rust — the configuration is
JSON, see [`docs/content/BUILD.md`](docs/content/BUILD.md)) and `mitosis build` in wasm (esbuild is a native
binary; `mitosis-rs-build` exists for that).

## Usage

Two binaries: `mitosis-rs` (single file or stdin) and `mitosis-rs-build` (project build via
`mitosis.config.json`).

### Install

```sh
# GitHub release archive via the installer (Linux, macOS)
curl -fsSL https://raw.githubusercontent.com/teamgroove/mitosis-rs/main/scripts/install.sh | sh
```

`install.sh` accepts `--version vX.Y.Z` and `--dir <path>` (default `~/.local/bin`).

Other channels — the full status matrix is in [`packaging/README.md`](packaging/README.md):

- **Homebrew** — the binary-only formula template lives in `packaging/homebrew/mitosis-rs.rb`,
  but the external `teamgroove/homebrew-tap` update is still pending, so
  `brew install teamgroove/tap/mitosis-rs` is not yet guaranteed to serve the current release.
- **npm** — the main/platform package scaffold and `scripts/npm-packages.mjs` are in the repo,
  but the packages are not published on npm yet.
- **crates.io** — workspace crate metadata and versioned path dependencies are prepared, but no
  crate is published yet (`cargo install mitosis-rs-cli` is not available until publication).
- **PyPI** — the Python adapter can be installed from source
  (`pip install -e adapters/python`), but it is not published on PyPI yet.

### From source

```sh
cargo build --release
./target/release/mitosis-rs -t svelte testdata/components/counter.lite.tsx

# Or as a filter
cat MyComponent.lite.tsx | ./target/release/mitosis-rs -t react
```

As a WebAssembly component (`wasm32-wasip2`, about 3 MB) through the WIT world in
[`wit/compiler.wit`](wit/compiler.wit): `compile`, `compile-project`, `emit-ir`, `targets`.
Adapters that drive it:

| Language | Approach | Directory |
|---|---|---|
| JavaScript/TypeScript | jco transpilation (browser and Node) | [`adapters/js`](adapters/js) |
| Python | wasmtime-py | [`adapters/python`](adapters/python) |
| C | wasmtime C API, `libmitosis.a` + `mitosis.h` | [`adapters/c`](adapters/c) |
| PHP | C library via FFI (`libmitosis.so`) | [`adapters/php`](adapters/php) |
| Ruby | C library via Fiddle | [`adapters/ruby`](adapters/ruby) |
| Lua | C module over the C library | [`adapters/lua`](adapters/lua) |
| Go | cgo over the C library | [`adapters/go`](adapters/go) |
| C# | P/Invoke over the C library | [`adapters/csharp`](adapters/csharp) |
| Java | Foreign Function & Memory API (JDK 21, preview) over the C library | [`adapters/java`](adapters/java) |

Every adapter proves the same eight cases against the same fixture — see
[`docs/content/ADAPTER-TESTS.md`](docs/content/ADAPTER-TESTS.md); `scripts/adapters-test.sh` runs them all.

In Rust use the workspace crate `mitosis-rs-core` directly — no adapter needed (it is not yet
published on crates.io). For native linking without a wasm host, `crates/capi` builds the
`mitosis-rs-capi` shared and static library with a committed C header
(`crates/capi/include/mitosis_rs.h`); release archives ship both next to the binaries.

For languages without their own wasm host, the HTTP interface is intended (REST, OpenAPI,
MCP) — specified in [`docs/content/API.md`](docs/content/API.md).

## Documentation

| File | Content |
|---|---|
| [`docs/content/BUILD.md`](docs/content/BUILD.md) | Project build with `mitosis.config.json` |
| [`docs/content/COMPAT.md`](docs/content/COMPAT.md) | Standard vs. compatibility mode, the differences |
| [`docs/content/GATE.md`](docs/content/GATE.md) | The 90 comparison cases against the original |
| [`docs/content/ADAPTERS.md`](docs/content/ADAPTERS.md) | The component interface and the adapters |
| [`docs/content/API.md`](docs/content/API.md) | REST, OpenAPI and MCP |

## License

MIT, like the original. The original copyright remains in the license:
Copyright (c) 2020 Builder.io, Inc — plus Copyright (c) 2026 René Seimann.
See [`LICENSE`](LICENSE).
