# Build & Paketierung

## Crate-Struktur

Der Code liegt im Workspace mit drei Crates:

```text
crates/
  core/    lib  mitosis-rs-core   parse.rs, ir.rs, builder/, codegen/
  cli/     bin  mitosis-rs        Argumente, stdin/Datei, -t, --emit-ir
  build/   bin  mitosis-rs-build  Glob, Config, Projekt-Ausgabe; build.rs + transpile.rs
```

`crates/core` enthält die byte-genaue Compiler-Kette ohne Prozess- und
Datei-Logik; öffentliche API sind `build`, `codegen::generate`, die `ir`-Typen
und `parse::outline`. Beide Binaries sind dünn und rufen den Kern auf.

Der Projekt-Build liegt im eigenen Binary `mitosis-rs-build` (gleiche Optionen
wie unten mit `mitosis-rs build` beschrieben; `mitosis-rs-build [OPTIONS]`).
Die wasm-Schnittstelle hat entsprechend zwei Module/Commands: `mitosis` (cli,
`target/wasm32-wasip1/release/mitosis-rs.wasm`) und `mitosis-build` (build,
`target/wasm32-wasip1/release/mitosis-rs-build.wasm`).

## Projekt-Build

`mitosis-rs build` übersetzt ein ganzes Projekt mit mehreren Komponenten und
Zielen in einem Aufruf:

```bash
mitosis-rs build                              # Konfiguration aus dem Arbeitsverzeichnis
mitosis-rs build --config x.json              # explizite Konfigurationsdatei
mitosis-rs build --out-dir dist --targets react,svelte
mitosis-rs build --dry-run                    # nur ausgeben, was geschrieben würde
```

### Konfiguration: `mitosis.config.json`

Das Original liest `mitosis.config.js`. Ein Rust-Binary kann JavaScript nicht
ausführen; deshalb gibt es die JSON-Variante mit denselben Feldern:

```json
{
  "files": "src/**/*.lite.tsx",
  "targets": ["react", "svelte"],
  "dest": "dist",
  "exclude": ["**/*.test.lite.tsx"],
  "options": {
    "react": { "typescript": false },
    "svelte": { "typescript": false }
  }
}
```

| Feld | Bedeutung |
|---|---|
| `files` | Glob relativ zum Arbeitsverzeichnis (String oder Liste); Default `**/*.lite.tsx` |
| `targets` | Ziele, z. B. `["react", "svelte"]` (unterstützt: `react`, `svelte`, `vue`, `html`, `solid`) |
| `dest` | Ausgabeverzeichnis; Default `dist`, per `--out-dir` überschreibbar |
| `exclude` | optionale Ausschluss-Globs (String oder Liste) |
| `options` | optional; `options.<ziel>.typescript: true` erzeugt bei `react`/`solid` `.tsx` statt `.jsx` |

Gibt es nur eine `mitosis.config.js` (oder `.ts`/`.mjs`/`.cjs`) und keine
`.json`, bricht `build` mit einer Fehlermeldung ab und verweist auf
`mitosis.config.json` — es werden keine Defaults geraten.

### Ausgabelayout

Wie beim Original gemessen:

```text
<dest>/<ziel>/<relativer-quellpfad-mit-zielendung>
```

Beispiel für `src/nested/badge.lite.tsx` mit Zielen `react` und `svelte`:

```text
dist/react/src/nested/badge.jsx
dist/svelte/src/nested/badge.svelte
```

Unterordner bleiben erhalten. Endungen pro Ziel: `react`/`solid` → `.jsx`
(mit `typescript: true` `.tsx`), `svelte` → `.svelte`, `vue` → `.vue`,
`html` → `.html`.

`--targets` überschreibt die Ziele aus der Konfiguration,
`--exclude-targets` entfernt Ziele. `--dry-run` schreibt nichts und gibt nur
die geplanten Ausgabepfade aus. Exit-Code 0 nur, wenn alles übersetzt wurde;
sonst 1 mit einer Liste der fehlgeschlagenen Dateien.

### Bekannte Grenze

Das Original transpiliert zusätzlich Nicht-Mitosis-JS/TS-Dateien (`.js`, `.ts`
usw.) mit esbuild. Das kann `mitosis-rs` nicht (kein JS-Bundler in Rust). Solche
Dateien werden übersprungen und am Ende als Warnung aufgelistet.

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
(Version `0.0.1`, MIT) mit dem Modul `mitosis` (WASI, Quelle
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
