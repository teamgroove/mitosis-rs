# API — `mitosis-rs` als Service

Eine einzige App auf Wasmer Edge, zwei Hostnamen:

| Host | Rolle |
|---|---|
| `api.mitosis.apps.aicore.run` | REST + OpenAPI-Dokument |
| `mcp.mitosis.apps.aicore.run` | MCP (Streamable HTTP, JSON-RPC 2.0) |

Beide Hostnamen liefern **dieselben Routen** aus — der Host entscheidet nicht, was passiert.
So bleibt der MCP-Endpunkt unter `api/…/mcp` erreichbar und der REST-Endpunkt nicht
versehentlich auf dem MCP-Host tot.

Transport: WCGI (`wasm32-wasip1`, `cgi`-Crate, `https://webc.org/runner/wcgi`) — pro Request
eine frische Instance, kein Zustand. Genau das, was ein Compiler braucht.

---

## REST (`/v1`)

Alle Antworten `application/json; charset=utf-8`. Fehler:

```json
{ "error": { "code": "unknown_target", "message": "unbekanntes Ziel: xyz" } }
```

| Code | HTTP | wann |
|---|---|---|
| `unknown_target` | 400 | Ziel nicht in der Liste |
| `parse_error` | 400 | Quelltext nicht parsebar |
| `compile_error` | 400 | Generator bricht ab |
| `bad_request` | 400 | Body kein JSON / Feld fehlt / zu groß |
| `not_found` | 404 | Route unbekannt |
| `method_not_allowed` | 405 | Route bekannt, Methode nicht |

### `GET /v1/targets`

```json
{ "targets": ["react", "svelte", "vue", "html", "solid", "angular", "qwik",
              "stencil", "lit", "alpine", "customElement", "liquid", "marko",
              "mitosis", "preact", "reactNative", "rsc", "swift", "taro",
              "template", "webcomponent"], "count": 21 }
```

### `POST /v1/compile`

Ein Baustein, ein Ziel.

```json
{ "source": "…lite.tsx…", "target": "react", "path": "counter.lite.tsx", "mode": "modern" }
```

- `target` (Pflicht) — eines aus `/v1/targets`
- `source` (Pflicht) — der TSX-Quelltext
- `path` (optional) — erscheint in Fehlermeldungen, Default `component.lite.tsx`
- `mode` (optional) — `"modern"` (Default) oder `"compat"`

Antwort `200`:

```json
{ "target": "react", "path": "counter.lite.tsx", "mode": "modern", "code": "…", "ms": 3 }
```

### `POST /v1/compile-project`

Mehrere Dateien, ein Ziel — Kind-Komponenten werden aufgelöst.

```json
{ "files": { "src/App.lite.tsx": "…", "src/Header.lite.tsx": "…" },
  "entry": "src/App.lite.tsx", "target": "react", "mode": "modern" }
```

Antwort `200`:

```json
{ "target": "react", "files": { "…": "…" }, "ms": 7 }
```

### `POST /v1/ir`

Der Zwischenstand nach dem Parser — zum Debuggen von Eingaben.

```json
{ "source": "…lite.tsx…" }   →   { "ir": { … }, "ms": 2 }
```

### `GET /health`

```json
{ "status": "ok", "targets": 21, "version": "0.1.0" }
```

### `GET /openapi.json`

OpenAPI 3.1.0, genau die Routen oben.

---

## MCP (`POST /mcp`)

JSON-RPC 2.0 über HTTP (MCP Streamable HTTP, ohne SSE-Session):

| Methode | Antwort |
|---|---|
| `initialize` | `{ protocolVersion, capabilities: { tools: {} }, serverInfo: { name, version } }` |
| `notifications/initialized` | `202` ohne Body |
| `tools/list` | `{ tools: [ … ] }` |
| `tools/call` | `{ content: [ { type: "text", text } ], isError? }` |
| `ping` | `{}` |

Unbekannte Methode → JSON-RPC-Fehler `-32601`. Unbekanntes Werkzeug → `isError: true` mit
Text, kein HTTP-Fehler (der Client soll die Meldung sehen).

### Werkzeuge

| Werkzeug | Argumente | tut |
|---|---|---|
| `compile_component` | `source`, `target`, `path?`, `mode?` | wie `POST /v1/compile`, Text = der Code |
| `compile_project` | `files`, `entry`, `target`, `mode?` | wie `POST /v1/compile-project`, Text = JSON `{pfad: code}` |
| `list_targets` | — | Text = die 21 Ziele, eine Zeile, kommagetrennt |
| `emit_ir` | `source` | Text = IR als JSON |

`compile_component` ist das, was ein Modell im Chat braucht: einen TSX-Baustein in ein anderes
Ziel übersetzen. Die Antwort ist **der Code als Text**, kein JSON-Wrapping — sonst muss das
Modell es erst wieder auspacken.

---

## Grenzen

- Body max. **1 MB** (`bad_request`, HTTP 413 wäre auch vertretbar — wir nehmen 400 mit Code).
- Kein Zustand, keine Sessions, kein Rate-Limit im Dienst (macht das Edge-Gateway).
- `mode` ist der Schalter zwischen „wie das Original" (`compat`) und „mit den Reparaturen"
  (`modern`).
