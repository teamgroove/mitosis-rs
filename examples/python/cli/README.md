# Python · CLI

Ein Kommandozeilen-Werkzeug, das alle `*.lite.tsx` unterhalb eines Verzeichnisses
rekursiv in ein Ziel-Verzeichnis kompiliert. Es spricht die WebAssembly-Komponente von
`mitosis-rs` direkt über den Python-Adapter an — ohne Node und ohne JavaScript.

```bash
uv venv .venv
uv pip install -r requirements.txt
. .venv/bin/activate
python compile_dir.py ../../../testdata/components -t svelte -o out
```

Aufruf-Konvention: `compile_dir.py <input> -t <target> [-o <outdir>]`.
`-t/--target` (oder `--to`) ist Pflicht. Mit `-o/--out-dir` werden die Dateien
in das Ausgabeverzeichnis geschrieben; ohne `-o` wird der erzeugte Code auf
`stdout` ausgegeben. `-h/--help` zeigt die Usage-Zeile.

Die Dateiendungen im Ausgabeverzeichnis folgen dem Ziel: `.jsx` für `react` und
`solid`, `.svelte` für `svelte`, `.vue` für `vue`, `.html` für `html`, sonst `.js`.

## Ausgabe

Echte Ausgabe für `../../../testdata/components` (auf diesem Stand des Repos):

```text
button        svelte       148 bytes  -> out/button.svelte
counter       svelte       339 bytes  -> out/counter.svelte
form          svelte        80 bytes  -> out/form.svelte
list          svelte       157 bytes  -> out/list.svelte
slots         svelte        35 bytes  -> out/slots.svelte
5 compiled, 0 failed, 5 total, 759 bytes
```

Jede Zeile nennt Komponentennamen, Ziel, Größe in Bytes und den geschriebenen Pfad.
Die letzte Zeile fasst Anzahl erfolgreicher, fehlgeschlagener und aller gefundenen
Komponenten sowie die Gesamtgröße zusammen.

## Fehler

Schlägt eine Komponente fehl (Syntaxfehler oder unbekanntes Ziel), wird die Ursache mit
dem Dateinamen auf `stderr` gemeldet; die übrigen Komponenten laufen weiter, und der
Prozess endet mit Exit-Code `1`.

```text
error: broken.lite.tsx: <eingabe>: parse: parse error: Expected `:` but found `<`
0 compiled, 1 failed, 1 total, 0 bytes
```
