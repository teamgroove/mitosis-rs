# Python · FastAPI

Ein HTTP-Dienst, der Mitosis-Komponenten kompiliert. Er spricht die
WebAssembly-Komponente von `mitosis-rs` direkt an — über `wasmtime-py`, ohne Node und ohne
JavaScript.

```bash
python3 -m venv .venv && . .venv/bin/activate
pip install -r requirements.txt
uvicorn app:app --reload
```

Dann <http://127.0.0.1:8000> öffnen — die Seite hat ein Textfeld, eine Zielauswahl und gibt
den erzeugten Code aus.

## Endpunkte

| Methode | Pfad | Zweck |
|---|---|---|
| `GET` | `/health` | Status und Anzahl der Ziele |
| `GET` | `/targets` | alle 21 Ziele |
| `POST` | `/compile` | `{source, target, path}` → `{target, code}` |
| `POST` | `/ir` | `{source}` → die Mitosis-IR als JSON |

```bash
curl -s localhost:8000/compile \
  -H 'content-type: application/json' \
  -d '{"source":"export default function A(p){return <div>{p.x}</div>;}","target":"svelte"}' \
  | python3 -c 'import json,sys; print(json.load(sys.stdin)["code"])'
```

Unbekannte Ziele und Syntaxfehler kommen als `422` mit der Originalmeldung der Komponente
zurück — die Komponente prüft beides selbst, der Dienst reicht es nur durch.

## Warum `wasmtime-py` und nicht die CLI

Das Beispiel zeigt den Weg über die **Komponente**: derselbe Kern, der als Binary und im
Browser läuft, hier aus Python. Wer nur kompilieren will, nimmt das CLI (`mitosis-rs`).
