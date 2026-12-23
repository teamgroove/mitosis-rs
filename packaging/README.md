# Release- und Paketierung

Dieses Verzeichnis sammelt die Paket-Manager-Rezepte rund um die
GitHub-Releases von `teamgroove/mitosis-rs`.

## Release-Workflow

`.github/workflows/release.yml` läuft bei Tag-Push (`v*`, z. B. `v0.0.1`) und
baut pro Ziel:

| Ziel | Triple | Artefakt |
|---|---|---|
| Linux x64 (glibc) | `x86_64-unknown-linux-gnu` | `mitosis-rs-vX.Y.Z-x86_64-unknown-linux-gnu.tar.gz` |
| Linux x64 (musl) | `x86_64-unknown-linux-musl` | `mitosis-rs-vX.Y.Z-x86_64-unknown-linux-musl.tar.gz` |
| Linux arm64 | `aarch64-unknown-linux-gnu` | `mitosis-rs-vX.Y.Z-aarch64-unknown-linux-gnu.tar.gz` |
| macOS arm64 | `aarch64-apple-darwin` | `mitosis-rs-vX.Y.Z-aarch64-apple-darwin.tar.gz` |
| macOS x64 | `x86_64-apple-darwin` | `mitosis-rs-vX.Y.Z-x86_64-apple-darwin.tar.gz` |
| Windows x64 | `x86_64-pc-windows-msvc` | `mitosis-rs-vX.Y.Z-x86_64-pc-windows-msvc.zip` |

Jedes Archiv enthält `mitosis-rs`, `mitosis-rs-build` (unter Windows `.exe`),
`LICENSE` und `README.md`. Zusätzlich veröffentlicht der Workflow je ein
`.sha256`, eine `SHA256SUMS`, `mitosis_rs_component.wasm` (`wasm32-wasip2`)
und – wenn jco verfügbar ist – `js-out.tar.gz` (jco-Transpilat von
`adapters/js/out`; Release-Asset-Name ohne Slash).

Gebaut werden nur die nötigen Crates: `-p mitosis-rs-cli -p mitosis-rs-build`.
`crates/build` hängt nicht an esbuild (die esbuild-Erwähnung in `docs/BUILD.md`
bezieht sich auf nicht transpilierte JS/TS-Dateien), sondern ist reines Rust
und wird deshalb auf allen Zielen mitgebaut. Die WASM-Component entsteht im
separaten `extras`-Job nur für `wasm32-wasip2` (`-p mitosis-rs-component`).

## Homebrew

`packaging/homebrew/mitosis-rs.rb` ist die binary-only Formula für den Tap
`teamgroove/homebrew-tap` (`Formula/mitosis-rs.rb`). Sie unterstützt macOS
arm64/x64 und Linux x64/arm64 (glibc) und installiert `mitosis-rs` sowie
`mitosis-rs-build`.

Die Hashes stehen vor dem ersten Release absichtlich als Platzhalter
`__SHA256_*__` in der Formula, weil sie erst nach dem Tag-Build existieren.
Nach dem Release:

```sh
gh release download v0.0.1 --pattern SHA256SUMS --dir /tmp/mitosis-release
node scripts/brew-formula.mjs /tmp/mitosis-release/SHA256SUMS --version v0.0.1
```

Das Skript ersetzt Version und alle vier `sha256`-Werte, prüft auf 64-stellige
Hex-Werte und bricht bei fehlenden Einträgen ab. Anschließend die erzeugte
Datei als `Formula/mitosis-rs.rb` in `teamgroove/homebrew-tap` committen.

## Installer

`scripts/install.sh` ist POSIX-`sh` für `curl -fsSL … | sh`:

```sh
curl -fsSL https://raw.githubusercontent.com/teamgroove/mitosis-rs/main/scripts/install.sh | sh
curl -fsSL https://raw.githubusercontent.com/teamgroove/mitosis-rs/main/scripts/install.sh | sh -s -- --version v0.0.1 --dir "$HOME/bin"
```

Der Installer erkennt Linux/macOS und x86_64/arm64 (Linux x64 zusätzlich
glibc/musl), lädt `SHA256SUMS` und den passenden Tarball, prüft den SHA256 und
installiert nach `~/.local/bin` (per `--dir` änderbar). `MITOSIS_RS_BASE_URL`
erlaubt Tests gegen einen lokalen Spiegel.

## Weitere Kanäle — Stand

### npm — vorbereitet, Veröffentlichung offen

`packaging/npm/mitosis-rs/` ist das schmale Hauptpaket (`mitosis-rs`,
`bin`-Einträge für `mitosis-rs` und `mitosis-rs-build`), das die passende
Plattform-Binary als optionale Dependency lädt (Muster wie esbuild).
`scripts/npm-packages.mjs` erzeugt aus den sechs Release-Archiven die
Plattform-Pakete `@teamgroove/mitosis-rs-<plattform>` (mit `os`/`cpu`/`libc`-
Filtern) und kann sie direkt packen:

```sh
node scripts/npm-packages.mjs --version v0.0.1 --releases <release-assets> --out dist/npm --pack
```

Nicht automatisch im Release-Workflow, weil die Veröffentlichung ein
npm-Konto und den Scope `@teamgroove` braucht und die Paketnamen vorher
reserviert/geprüft werden müssen. Danach: erst Plattform-Pakete, dann
`mitosis-rs` mit `npm publish --access public` veröffentlichen.

### crates.io — blockiert

Die Paket-Metadaten (`description`, `license`, `repository`, `authors`) in
`crates/cli/Cargo.toml` sind gesetzt. `cargo publish` scheitert aber derzeit
an der nicht veröffentlichten Pfad-Abhängigkeit `mitosis-rs-core` (und die
Kern-Crate hat in dieser Lane keine Metadaten erhalten). Für später nötig:
`mitosis-rs-core` mit Version/Metadaten versehen, in `mitosis-rs-cli` die
Abhängigkeit zusätzlich mit `version` angeben, `core` publizieren, danach
`mitosis-rs-cli` mit crates.io-Token. Der Aufruf wäre
`cargo install mitosis-rs-cli --bin mitosis-rs` (Paketname ist
`mitosis-rs-cli`; `cargo install mitosis-rs` würde einen anderen/nicht
publizierten Paketnamen treffen).

### PyPI — später (parallele Lane)

Ein Wrapper-Paket würde einen Python-Adapter und das Veröffentlichen unter
einem PyPI-Konto/Trusted-Publisher voraussetzen. `adapters/python/` läuft in
einer parallelen Lane und wurde hier bewusst nicht angefasst.

### apt/rpm/AUR — später

- **apt/rpm:** ohne externes Hosting wäre ein signiertes Repository über
  GitHub Pages (`gh-pages`) und CI-GPG-Schlüssel machbar; Schlüsselverwaltung,
  Signierung und die Entscheidung für eine eigene apt/rpm-Repo-Branch sind
  aber noch offen. Kein halb gebautes Repo.
- **AUR:** braucht ein AUR-Konto plus SSH-Key und wird deshalb später gemacht.

## Verifikation

Die CI selbst kann lokal nicht ausgeführt werden. Lokal geprüft werden:

```sh
cargo build --release
ruby -c packaging/homebrew/mitosis-rs.rb
bash -n scripts/install.sh
node --check scripts/brew-formula.mjs
node --check scripts/npm-packages.mjs
```

Der Workflow wird zusätzlich per YAML-Parse (und, falls verfügbar,
`actionlint`) geprüft.
