# Python · Gradio

Eine Gradio-Oberflaeche, die Mitosis-Komponenten kompiliert. Sie spricht die
WebAssembly-Komponente von `mitosis-rs` direkt an — ueber `wasmtime-py`, ohne Node.

```bash
uv venv .venv
uv pip install -r requirements.txt
. .venv/bin/activate
python app.py
```

Dann <http://127.0.0.1:7861> oeffnen.

## Was die Oberflaeche tut

- **source** — Textfeld fuer den Inhalt einer `.lite.tsx`-Komponente.
- **target** — Auswahl aus allen 21 Zielen (`mitosis_rs.targets()`).
- **Compile** — ruft `mitosis_rs.compile(source, target, path)` auf und zeigt den
  erzeugten Code im **output**-Block. Fehler der Komponente (`MitosisError`) erscheinen
  ebenfalls dort.
- **examples** — Radio mit zwei fertigen Komponenten (`Counter`, `TodoList`); ein Wechsel
  laedt den Quelltext in das Textfeld.

## Health-Check

```bash
curl -s -o /dev/null -w '%{http_code}\n' http://127.0.0.1:7861/
```

## Warum `wasmtime-py` und nicht die CLI

Das Beispiel zeigt den Weg ueber die **Komponente**: derselbe Kern, der als Binary und im
Browser laeuft, hier aus Python mit einer Weboberflaeche.
