# C-Adapter (`adapters/c`)

> mitosis-rs ist ein inoffizieller Fork und Port von Mitosis (BuilderIO/mitosis, https://github.com/BuilderIO/mitosis). Nicht offiziell, nicht von Builder.io unterstützt.

Dünne C-Bibliothek, die die WebAssembly-Component `mitosis-rs-component`
(`wasm32-wasip2`, WIT-Welt `compiler` in `wit/compiler.wit`) über die
**Wasmtime-C-API** ausführt. Sie ist der gemeinsame Unterbau für Sprachen ohne
eigenes Component-Model-Hosting (PHP, Ruby, Lua, C#, Java/JNI, Go/cgo, …).

## Schnellstart / Abnahme

```bash
cd adapters/c
./build.sh
./test
```

`build.sh` baut die Component (falls `target/wasm32-wasip2/release/mitosis_rs_component.wasm`
noch fehlt), holt bei Bedarf die Wasmtime-C-API-Tarball nach `vendor/wasmtime`
und ruft `make` auf. Ergebnis:

- `libmitosis.a` – `mitosis.o` + eingebettete Component (`component.o`)
- `test` – die Abnahme-Tests
- Header: `mitosis.h` (API), `vendor/wasmtime/include` (Wasmtime-C-API)

Voraussetzungen: C-Compiler (`cc`, `ld`, `objcopy`, `ar`), `curl`, `tar` mit
xz, sowie Rust/Cargo mit `wasm32-wasip2`-Target. Auf x86_64/aarch64-Linux wird
die passende Tarball automatisch geladen.

## Wasmtime-C-API beschaffen

Standard ist Version `52.0.1` (überschreibbar mit `WASMTIME_VERSION=…`):

```bash
curl -fL -o wasmtime.tar.xz \
  https://github.com/bytecodealliance/wasmtime/releases/download/v52.0.1/wasmtime-v52.0.1-x86_64-linux-c-api.tar.xz
tar -xJf wasmtime.tar.xz
mkdir -p vendor && cp -a wasmtime-v52.0.1-x86_64-linux-c-api/{include,lib} vendor/wasmtime/
make WASMTIME_DIR=vendor/wasmtime
```

Die Tarball enthält `include/` und `lib/libwasmtime.a` sowie `lib/libwasmtime.so`.
Der Link nutzt standardmäßig die Shared-Library mit
`-Wl,-rpath,'$ORIGIN/vendor/wasmtime/lib'`; für statisches Linken in eigenen
Programmen `vendor/wasmtime/lib/libwasmtime.a` statt `-lwasmtime` angeben (plus
`-lpthread -ldl -lm`). Ein vorhandenes System-/eigenes Verzeichnis kann über
`WASMTIME_DIR=/pfad/zu/wasmtime ./build.sh` genutzt werden. `vendor/` ist
gitignoriert und wird von `build.sh` bei Bedarf neu geladen.

Alternativ lässt sich die C-API aus dem Wasmtime-Quellbaum bauen:
`cargo build --release -p wasmtime-c-api` (siehe
<https://github.com/bytecodealliance/wasmtime/tree/main/crates/c-api>).

## Component: eingebettet

Die ca. 3 MB große Component wird **eingebettet**, nicht zur Laufzeit von der
Platte geladen: `build.sh` kopiert
`target/wasm32-wasip2/release/mitosis_rs_component.wasm` nach `component.wasm`,
`ld -r -b binary` macht daraus `component.o` (Symbole
`_binary_component_wasm_start/_end`), `objcopy` legt die Daten in `.rodata`.
Damit ist das Ergebnis ein single-file-fähiges `libmitosis.a` ohne Pfadabhängig-
keiten; neu gebaut wird die Component nur, wenn die WASM im Workspace-Target
fehlt. Wer dynamisch laden will, kann `component.wasm` auch zur Laufzeit lesen
und `wasmtime_component_new` damit füttern.

## API (`mitosis.h`)

```c
mitosis_ctx *mitosis_new(void);
void         mitosis_free_ctx(mitosis_ctx *);
int          mitosis_compile(mitosis_ctx *, const char *source,
                             const char *target, const char *path,
                             char *out, size_t out_len);
int          mitosis_targets(mitosis_ctx *, char *out, size_t out_len);
int          mitosis_emit_ir(mitosis_ctx *, const char *source,
                             char *out, size_t out_len);
const char  *mitosis_last_error(mitosis_ctx *);
```

- `mitosis_compile` übergibt intern in der WIT-Reihenfolge
  `compile(source, path, target)` an die Component; die C-Signatur ist wie oben
  vorgeschlagen `(source, target, path)`.
- Rückgabe `0` (`MITOSIS_OK`) oder Fehlercode (`1` Puffer zu klein, `2` Component
  lieferte `Err(string)`, `3` Wasmtime-Fehler/Trap, `4` ungültiges Argument).
  Der Fehlertext steht in `mitosis_last_error` (nicht `NULL`).
- `mitosis_targets` schreibt die 21 Ziele kommagetrennt, nul-terminiert.
- Der Kontext kapselt Engine, Store (mit WASI-p2-Konfiguration), Linker,
  Component-Instanz und die Export-Funktionen aus dem Interface-Export
  `mitosis:compiler/compile`. Er ist nicht threadsicher; pro Thread/Kontext
  instanziieren.
- Aufruf-Beispiel und Abnahmetests: `test.c`.

## Abnahme und bekannter Unterschied zur Aufgabenbeschreibung

`./test` prüft:

1. `targets()` → 21 Ziele, kommagetrennt.
2. `compile(counter.lite.tsx, "svelte")` → beginnt mit `<script>` (svelte-typisch).
3. `compile(..., "gibtsnicht")` → Fehlertext `unbekanntes Ziel: gibtsnicht …`,
   kein Absturz.
4. `compile(counter.lite.tsx, "react")` → enthält `export default` und
   `function Counter` sowie `useState`.

Hinweis: Der React-Generator in `crates/core/src/codegen/react.rs` gibt
`function Counter(props) { … }\n\nexport default Counter;` aus, **nicht** die
zusammengezogene Form `export default function`. Der Test prüft deshalb die
tatsächlich gelieferte Semantik (`export default` + `function`); an `crates/`
wurde nichts geändert.
