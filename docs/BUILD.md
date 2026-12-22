# Build & Paketierung

## Voraussetzungen

- Rust-Toolchain mit `cargo` und `rustup`
- Target `wasm32-wasip1` (wird von `scripts/build-wasm.sh` bei Bedarf ergänzt)
- [Wasmer](https://wasmer.io/) CLI, z. B. unter `~/.wasmer/bin/wasmer`

## wasm bauen

```bash
scripts/build-wasm.sh
```

Das Skript:

1. installiert `wasm32-wasip1` via `rustup target add`, falls es fehlt,
2. baut `cargo build --release --target wasm32-wasip1`,
3. gibt die Größe von `target/wasm32-wasip1/release/mitosis-rs.wasm` aus,
4. bricht mit Exit-Code != 0 ab, wenn das Artefakt größer als
   `SIZE_BUDGET_MB` (Default `3`) ist.

Budget überschreiben:

```bash
SIZE_BUDGET_MB=2.5 scripts/build-wasm.sh
```

Manuell bauen:

```bash
rustup target add wasm32-wasip1
cargo build --release --target wasm32-wasip1
ls -lh target/wasm32-wasip1/release/mitosis-rs.wasm
```

## Smoke-Test

```bash
scripts/smoke.sh
```

Baut das wasm, schreibt `testdata/smoke/button.lite.tsx` (Mitosis-Komponente
mit `<button>` und `onClick`), führt den Compiler unter Wasmer aus und prüft
Exit-Code 0 sowie nicht-leere Ausgabe. `wasmer` wird unter
`~/.wasmer/bin/wasmer` gesucht (bzw. über `WASMER`).

## Paket bauen

```bash
~/.wasmer/bin/wasmer package build
```

Das Manifest `wasmer.toml` definiert das private Paket `teamgroove/mitosis-rs`
(Version `0.1.0`, MIT) mit dem Modul `mitosis` (WASI, Quelle
`target/wasm32-wasip1/release/mitosis-rs.wasm`) und dem Command `mitosis`
über den WASI-Runner `https://webc.org/runner/wasi`. Vorher muss das wasm
gebaut sein.

## WASI-Ziel: Grenzen und Preopens

Das WASI-Sandbox-Modell hat standardmäßig keinen Zugriff auf das Host-Dateisystem.
Damit der Compiler eine Komponentendatei lesen oder Dateien schreiben kann,
muss das gewünschte Host-Verzeichnis als Preopen eingebunden werden.

Mit Wasmer (aktuelle Syntax mit `--volume`, `--dir` ist deprecated):

```bash
~/.wasmer/bin/wasmer run target/wasm32-wasip1/release/mitosis-rs.wasm \
  --volume .:/ -- testdata/smoke/button.lite.tsx
```

Ohne Preopen schlägt der Dateizugriff fehl (`No such file or directory`), und
der Prozess kann `argv`-Pfade nicht lesen. Weitere Grenzen:

- Keine Netzwerk-, Thread- oder Prozess-APIs ohne entsprechende WASI-Features.
- Der Zugriff beschränkt sich auf explizit gemappte Verzeichnisse; Pfade werden
  relativ zum Guest-Pfad (hier `/`) aufgelöst.
- `--cwd` wirkt bei WASI-preview-1-Modulen nicht; Pfade daher relativ zum
  Preopen-Mapping angeben.
- Das Binary liest alternativ von `stdin`, falls kein Dateipfad übergeben wird.
