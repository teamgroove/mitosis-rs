# mitosis-rs — Mitosis in Rust, danach als wasm

Stand: 22.12.2026, M0 abgeschlossen.

## 1. Ziel

Ein Compiler, der Mitosis-Komponenten (`*.lite.tsx`) in die Zielsprachen übersetzt —
in Rust, gebaut nach `wasm32-wasip1`.

Der Auslöser: der JS-Weg über Javy funktioniert, hat aber drei harte Grenzen, die
nicht wegzupatchen sind.

| | Javy/JS | Rust/WASI |
|---|---|---|
| wasm-Größe | 14 MB | 1,49 MB (M0, nur Parser) |
| Laufzeit | 390–900 ms | 49 ms (M0) |
| `argv` | nicht vorhanden | vorhanden |
| Dateisystem | nicht vorhanden | vorhanden (Preopens) |
| `build` (Glob, Config) | unmöglich (esbuild-ELF, `ENOEXEC`) | machbar |

Nicht-Ziel: Feature-Parität mit jeder Mitosis-Eigenheit am ersten Tag. Erste
Zielsprachen sind die, die der JS-Build schon konnte: `react`, `svelte`, `vue`,
`html`, `solid`.

## 2. Architektur

Ein Binary-Crate, Module entlang der drei Compiler-Stufen:

```
src/main.rs        Einstieg, delegiert an cli
src/cli.rs         argv, stdin, Dateien, --emit-ir, -t <target>
src/ir.rs          Mitosis-IR als serde-Structs        ← der Vertrag
src/parse.rs       oxc-Parser + AST-Helfer (M0 steht)
src/builder/*.rs   AST → IR  (props, state, control-flow, styles)
src/gen/react.rs   IR → Code
src/gen/svelte.rs
src/gen/vue.rs
src/gen/html.rs
src/gen/solid.rs
testdata/golden/   Testvektoren (JSON + erwarteter Zielcode)
scripts/goldens.mjs erzeugt die Testvektoren aus dem echten Mitosis
```

## 3. Der Vertrag: die IR

Der entscheidende Punkt des ganzen Projekts. Mitosis' eigener `parseJsx` liefert
eine JSON-Struktur (`MitosisComponent`). Diese Struktur ist **der Vertrag**, nicht
eine Neuerfindung:

- Die Generatoren werden 1:1 portierbar, weil ihre Eingabe dieselbe bleibt.
- Jeder Schritt wird **messbar**: wir erzeugen die IR aus dem echten Mitosis und
  diffen unsere dagegen. Kein „sieht ähnlich aus".

```ts
// so entstehen die Goldens
import { parseJsx } from '@builder.io/mitosis';
parseJsx(source, { typescript: false })   // -> MitosisComponent
```

Normalisierung beim Diff: `node_id`/`span`-artige Felder entfernen, Schlüssel
sortieren, Whitespace egal. Alles andere muss exakt stimmen.

## 4. Meilensteine mit Abnahmekriterium

| # | Inhalt | Abnahme (prüfbar) |
|---|---|---|
| **M0** ✅ | oxc-Parser, JSX-Baum-Walk | `mitosis-rs comp2.lite.tsx` gibt den JSX-Baum korrekt aus, auch `Show`/`For`-Kinder in Arrow-Funktionen |
| **M1** | `ir.rs` + Goldens | `--emit-ir` diff-frei gegen Golden-JSON über 5 Komponenten |
| **M2** | IR-Builder: props, state, `Show`, `For`, `css` | IR-Diff grün über dieselben 5, plus 2 neue |
| **M3** | React-Generator | `-t react` erzeugt Code, der nach Normalisierung identisch zum CLI-Output ist |
| **M4** | Svelte + HTML | dito für beide |
| **M5** | `build`: Glob, `mitosis.config.js`, mehrere Dateien | Projekt mit 3 Komponenten, 2 Targets, ein Aufruf |
| **M6** | Release: Größenbudget, `wasmer.toml`, Paket | `< 3 MB` wasm, `wasmer run` mit `-t`-Flag, Paket baut |

Reihenfolge ist bewusst vertrag-zuerst: ohne M1 ist jeder weitere Schritt Blindflug.

## 5. Parallelisierung (herdr + opencode)

**Grundregel: eine Lane = eine disjunkte Dateimenge.** Zwei Agenten in derselben
Datei erzeugen Merge-Konflikte, die mehr kosten als die Parallelität einbringt.
Der Vertrag (`src/ir.rs`) wird deshalb **serial** festgelegt, bevor fan-out startet.

| Lane | Dateien | hängt ab von | startbar |
|---|---|---|---|
| **A — Goldens** | `scripts/goldens.mjs`, `testdata/golden/**` | nichts (nutzt das echte Mitosis) | **sofort** |
| **B — Packaging** | `wasmer.toml`, `scripts/build-wasm.sh`, `.gitignore`-Ergänzungen | nichts | **sofort** |
| **C — IR-Builder** | `src/builder/**` | M1 (Vertrag) | nach M1 |
| **D — React-Gen** | `src/gen/react.rs` | M1 + Fixtures | nach M1 |
| **E — Svelte/Vue/HTML** | `src/gen/{svelte,vue,html}.rs` | M1 + Fixtures | nach M1 |
| **F — CLI/build** | `src/cli.rs`, `src/build.rs` | M0 (steht) | nach Struktur-Split |

Ablauf pro Lane:

```bash
herdr worktree create --cwd ~/workspace/projects/mitosis-rs \
  --branch feature/<lane> --base master --path ~/workspace/projects/mitosis-rs-<lane> \
  --label <lane> --no-focus
herdr pane run <pane_id> 'cd <worktree> && ~/.opencode/bin/opencode run --auto "$(cat <prompt>)" > agent.log 2>&1'
herdr agent list
```

**Merge-Gate (jedes Mal, nicht optional):**

```bash
git diff --stat master..feature/<lane>     # nur Scratch-Dateien => Lane hat nichts geliefert
cargo test                                  # muss grün sein
diff <(target/debug/mitosis-rs --emit-ir x.lite.tsx) testdata/golden/x.json
```

## 6. Risiken, ehrlich benannt

1. **Der IR-Builder ist der Brocken**, nicht der Parser. Mitosis' Heuristiken
   (`useState`, `useStore`, `onMount`/`onUpdate`, `bind:`, `refs`, `context`,
   `subComponents`, Props-Defaults, Getter/Setter, Spread) sind über Jahre
   gewachsen. Deshalb Goldens zuerst: sie zeigen sofort, welches Feld fehlt.
2. **Prettier-Parität** ist ohne Prettier nicht byte-gleich. Erste Stufe: Diff
   normalisiert (Whitespace egal). Später `dprint-plugin-typescript` als Crate,
   wenn sich der Aufwand lohnt.
3. **oxc-API-Churn**: Version ist auf `0.164` gepinnt. Updates nur bewusst, mit
   grünem Testlauf davor und danach.
4. **Größenbudget**: in JS zog jeder Generator seinen Compiler mit (Svelte 12 MB,
   Angular 22 MB). In Rust erzeugen wir Strings — das Budget von 3 MB ist
   realistisch, aber zu messen, nicht zu glauben.

## 7. Offene Entscheidungen (René)

- **Repo**: ✅ entschieden — `git@gitlab.com:rsx-gitlab/mitosis-rs.git`, privat.
  Alle Lanes pushen dorthin (`git remote: gitlab`).
- **Lizenz**: MIT wie Mitosis, oder eigene?
- **Umfang**: die 5 Zielsprachen, die der JS-Build konnte, oder alle ~20 Targets
  von Mitosis (`angular`, `lit`, `qwik`, `stencil`, `marko`, `taro`, `swift` …)?

## 8. Was M0 heute belegt hat

```
$ mitosis-rs comp2.lite.tsx
// comp2.lite.tsx — 6 JSX-Knoten
<div [css]>
  <Show [when]>
    <span>
  <button [onClick]>
  <For [each]>
    <p [key]>
```

Parsen, Baum-Walk und das WASI-Ziel stehen. Alles Weitere ist Übersetzungsarbeit.

## 9. Crate-Struktur (Split)

Der Compiler ist in drei Workspace-Crates getrennt:

```text
crates/
  core/    lib   parse.rs, ir.rs, builder/, codegen/   (byte-genaue Kette)
  cli/     bin   mitosis-rs: -t, --emit-ir, stdin/Datei
  build/   bin   mitosis-rs-build: Glob, Config, Projekt-Ausgabe; build.rs + transpile.rs
```

`crates/core` (`mitosis-rs-core`) enthält keine Prozess-/Datei-Logik; die
öffentliche API ist klein (`build`, `codegen::generate`, `ir`-Typen,
`parse::outline`). Die Binaries bleiben dünn: Argumente, Datei-Ein-/Ausgabe,
Aufruf von `core`. Keine Feature-Flags — die Trennung ist der Crate-Schnitt.
Das verteilbare cli-Artefakt bleibt `target/wasm32-wasip1/release/mitosis-rs.wasm`;
der Projekt-Build liegt in `mitosis-rs-build` (`mitosis-rs-build.wasm`) und
damit außerhalb des kleinen Compiler-Binaries.
