# mitosis-rs

Ein inoffizieller Port von [BuilderIO/mitosis](https://github.com/BuilderIO/mitosis) — der
Mitosis-Compiler, neu geschrieben in Rust, als Binary und als WebAssembly-Component.

> **Nicht offiziell.** Dieses Projekt ist ein Fork und Port und steht in keiner Verbindung zu
> Builder.io. Es wird nicht von ihnen unterstützt. Das Original — Dokumentation, Issues, die
> ursprüngliche Implementierung — liegt unter <https://github.com/BuilderIO/mitosis>.

## Was Mitosis war, und was es hier ist

Mitosis übersetzt eine Komponente (`*.lite.tsx`) in viele Ziele: React, Svelte, Vue, Angular,
Solid, Lit und andere.

Das Original ist ein JavaScript-Programm. Es läuft, wo Node läuft — und nirgends sonst. Auch der
Versuch, es im Browser laufen zu lassen, blieb in JavaScript: ein mit Javy verpackter
Node-Bundle, 14 MB, mit denselben Grenzen (kein Dateisystem, kein `argv`, ein Sekundenbruchteil
pro Lauf).

`mitosis-rs` ist der Compiler als Rust-Binary und als WebAssembly-Component (`wasm32-wasip2`).
Das Binary braucht kein Node. Die Component läuft überall, wo es einen wasm-Host gibt: im
Browser, in Node, in Python, in C. Der Compiler hängt damit nicht mehr an einer Laufzeit.

Ein Beispiel: die [Demo-Seite](https://mitosis-wasm-demo.apps.aicore.run) kompiliert im Browser,
während du tippst — dieselbe wasm-Component, die auch die Kommandozeile antreibt.

## Was er kann

**21 Ziele:** `react`, `svelte`, `vue`, `html`, `solid`, `angular`, `qwik`, `stencil`, `lit`,
`alpine`, `customElement`, `liquid`, `marko`, `mitosis`, `preact`, `reactNative`, `rsc`, `swift`,
`taro`, `template`, `webcomponent`.

**Zwei Modi.**

- *Standard* — die Ausgabe, die wir für richtig halten. Bekannte Fehler des Originals sind
  repariert; was geändert wurde, steht in [`docs/COMPAT.md`](docs/COMPAT.md).
- *Kompatibilität* (`--compat`) — die Ausgabe entspricht dem Original. Das ist die Messlatte
  geblieben: 75 von 75 Fällen (`docs/GATE.md`).

Nicht unterstützt: `mitosis.config.js` (in Rust wird kein JavaScript ausgeführt — die
Konfiguration ist JSON, siehe [`docs/BUILD.md`](docs/BUILD.md)) und `mitosis build` in wasm
(esbuild ist ein natives Binary; dafür gibt es `mitosis-rs-build`).

## Benutzen

Zwei Binaries: `mitosis-rs` (eine Datei oder stdin) und `mitosis-rs-build` (Projekt-Build über
`mitosis.config.json`).

### Fertig installieren

```sh
# Release-Tarball (Linux, macOS)
curl -fsSL https://raw.githubusercontent.com/teamgroove/mitosis-rs/main/scripts/install.sh | sh

# Homebrew
brew install teamgroove/tap/mitosis-rs
```

`install.sh` kennt `--version vX.Y.Z` und `--dir <pfad>` (Default `~/.local/bin`).

### Aus dem Quelltext

```sh
cargo build --release
./target/release/mitosis-rs -t svelte testdata/components/counter.lite.tsx

# Oder als Filter
cat MeineKomp.lite.tsx | ./target/release/mitosis-rs -t react
```

Als WebAssembly-Component (`wasm32-wasip2`, ca. 3 MB) über die WIT-Welt in
[`wit/compiler.wit`](wit/compiler.wit): `compile`, `compile-project`, `emit-ir`, `targets`.
Adapter, die sie ausführen:

| Sprache | Weg | Verzeichnis |
|---|---|---|
| JavaScript/TypeScript | jco-Transpilat (Browser und Node) | [`adapters/js`](adapters/js) |
| Python | wasmtime-py | [`adapters/python`](adapters/python) |
| C | wasmtime-C-API, `libmitosis.a` + `mitosis.h` | [`adapters/c`](adapters/c) |

In Rust nimmst du den Kern direkt (`mitosis-rs-core`) — dafür braucht es keinen Adapter.

Für Sprachen ohne eigenen wasm-Host ist die HTTP-Schnittstelle gedacht (REST, OpenAPI, MCP) —
festgelegt in [`docs/API.md`](docs/API.md).

## Dokumentation

| Datei | Inhalt |
|---|---|
| [`docs/BUILD.md`](docs/BUILD.md) | Projekt-Build mit `mitosis.config.json` |
| [`docs/COMPAT.md`](docs/COMPAT.md) | Standard- vs. Kompatibilitätsmodus, die Abweichungen |
| [`docs/GATE.md`](docs/GATE.md) | Die 75 Vergleichsfälle gegen das Original |
| [`docs/ADAPTERS.md`](docs/ADAPTERS.md) | Die Component-Schnittstelle und die Adapter |
| [`docs/API.md`](docs/API.md) | REST, OpenAPI und MCP |

## Lizenz

MIT, wie das Original. Die Original-Herkunft bleibt in der Lizenz stehen:
Copyright (c) 2020 Builder.io, Inc — dazu Copyright (c) 2026 René Seimann.
Siehe [`LICENSE`](LICENSE).
