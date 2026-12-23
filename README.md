# mitosis-rs

Mitosis-Komponenten (`*.lite.tsx`) in Zielsprachen übersetzen — als Rust-CLI,
als WASI-Binary und als WebAssembly-Component.

## Binaries

- `mitosis-rs` — Compiler-CLI für einzelne Dateien oder stdin (`-t react`,
  `--emit-ir`, `--out-dir`, …)
- `mitosis-rs-build` — Projekt-Build über `mitosis.config.json`

## Installation

### Release-Tarball (Linux/macOS)

```sh
curl -fsSL https://raw.githubusercontent.com/teamgroove/mitosis-rs/main/scripts/install.sh | sh
```

Optionen: `--version v0.1.0` für eine feste Version, `--dir <pfad>` für ein
anderes Zielverzeichnis (Default: `~/.local/bin`).

### Homebrew (Tap `teamgroove/homebrew-tap`)

```sh
brew install teamgroove/tap/mitosis-rs
```

## Aus dem Quelltext

```sh
cargo build --release
./target/release/mitosis-rs --help
./target/release/mitosis-rs -t react testdata/components/counter.lite.tsx
```

Die Projekt-Konfiguration und den Build beschreibt [`docs/BUILD.md`](docs/BUILD.md).
Die weiteren Ziele und Adapter stehen in [`docs/ADAPTERS.md`](docs/ADAPTERS.md),
die REST-/MCP-Schnittstelle in [`docs/API.md`](docs/API.md).

## WASI / Component

```sh
# WASI-CLI (wasm32-wasip1)
scripts/build-wasm.sh

# WebAssembly-Component (wasm32-wasip2) + jco-Transpilat
scripts/component.sh
```

Die Release-Assets enthalten zusätzlich `mitosis_rs_component.wasm`
(`wasm32-wasip2`) und, falls jco verfügbar ist, das Transpilat als
`js-out.tar.gz` (aus `adapters/js/out`).

## Lizenz

MIT — siehe [`LICENSE`](LICENSE).
