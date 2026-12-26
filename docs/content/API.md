---
title: "API — mitosis-rs as a Service"
description: "REST, OpenAPI and MCP on Wasmer Edge — for hosts that cannot load wasm."
group: Reference
order: 1
---
# API — `mitosis-rs` as a Service

A single app on Wasmer Edge, two hostnames:

| Host | Role |
|---|---|
| `api.mitosis.apps.aicore.run` | REST + OpenAPI document |
| `mcp.mitosis.apps.aicore.run` | MCP (Streamable HTTP, JSON-RPC 2.0) |

Both hostnames serve **the same routes** — the host does not decide what happens.
This keeps the MCP endpoint reachable at `api/…/mcp` and prevents the REST endpoint
from accidentally being dead on the MCP host.

Transport: WASIX HTTP server (Rust, axum; `wasm32-wasmer-wasi` via `cargo wasix`), deployed in
Wasmer Edge proxy mode — the instance listens on port 80 and the Edge gateway forwards to it.

The first design used WCGI (`cgi` crate, `wasm32-wasip1`). On Edge the WCGI runner does not
deliver any CGI environment variables (`REQUEST_METHOD`, `PATH_INFO`, …), only `HOME`,
`INSTANCE_ID` and `WASMER_*`, so the `cgi` crate panicked with `InvalidUri(Empty)`; the official
WCGI example was down with the same `workload_failure` at the same time. Hence WASIX + axum.

Still stateless: no sessions, no state, everything comes from the request.

---

## REST (`/v1`)

All responses are `application/json; charset=utf-8`. Errors:

```json
{ "error": { "code": "unknown_target", "message": "unknown target: xyz" } }
```

| Code | HTTP | when |
|---|---|---|
| `unknown_target` | 400 | target not in the list |
| `parse_error` | 400 | source cannot be parsed |
| `compile_error` | 400 | generator aborts |
| `bad_request` | 400 | body not JSON / field missing / too large |
| `not_found` | 404 | unknown route |
| `method_not_allowed` | 405 | route known, method not |

### `GET /v1/targets`

```json
{ "targets": ["react", "svelte", "vue", "html", "solid", "angular", "qwik",
              "stencil", "lit", "alpine", "customElement", "liquid", "marko",
              "mitosis", "preact", "reactNative", "rsc", "swift", "taro",
              "template", "webcomponent"], "count": 21 }
```

### `POST /v1/compile`

One component, one target.

```json
{ "source": "…lite.tsx…", "target": "react", "path": "counter.lite.tsx", "mode": "modern" }
```

- `target` (required) — one from `/v1/targets`
- `source` (required) — the TSX source
- `path` (optional) — appears in error messages, default `component.lite.tsx`
- `mode` (optional) — `"modern"` (default) or `"compat"`

Response `200`:

```json
{ "target": "react", "path": "counter.lite.tsx", "mode": "modern", "code": "…", "ms": 3 }
```

### `POST /v1/compile-project`

Multiple files, one target — child components are resolved.

```json
{ "files": { "src/App.lite.tsx": "…", "src/Header.lite.tsx": "…" },
  "entry": "src/App.lite.tsx", "target": "react", "mode": "modern" }
```

Response `200`:

```json
{ "target": "react", "files": { "…": "…" }, "ms": 7 }
```

### `POST /v1/ir`

The intermediate state after the parser — for debugging inputs.

```json
{ "source": "…lite.tsx…" }   →   { "ir": { … }, "ms": 2 }
```

### `GET /health`

```json
{ "status": "ok", "targets": 21, "version": "0.0.2" }
```

### `GET /openapi.json`

OpenAPI 3.1.0, exactly the routes above.

---

## MCP (`POST /mcp`)

JSON-RPC 2.0 over HTTP (MCP Streamable HTTP, without an SSE session):

| Method | Response |
|---|---|
| `initialize` | `{ protocolVersion, capabilities: { tools: {} }, serverInfo: { name, version } }` |
| `notifications/initialized` | `202` without body |
| `tools/list` | `{ tools: [ … ] }` |
| `tools/call` | `{ content: [ { type: "text", text } ], isError? }` |
| `ping` | `{}` |

Unknown method → JSON-RPC error `-32601`. Unknown tool → `isError: true` with
text, no HTTP error (the client should see the message).

### Tools

| Tool | Arguments | does |
|---|---|---|
| `compile_component` | `source`, `target`, `path?`, `mode?` | like `POST /v1/compile`, text = the code |
| `compile_project` | `files`, `entry`, `target`, `mode?` | like `POST /v1/compile-project`, text = JSON `{path: code}` |
| `list_targets` | — | text = the 21 targets, one line, comma-separated |
| `emit_ir` | `source` | text = IR as JSON |

`compile_component` is what a model needs in chat: translate a TSX component into
another target. The answer is **the code as text**, no JSON wrapping — otherwise
the model would have to unpack it first.

---

## Limits

- Body max. **1 MB** (`bad_request`, HTTP 413 would also be defensible — we use 400 with code).
- No state, no sessions, no rate limit in the service (the Edge gateway handles that).
- `mode` is the switch between "like the original" (`compat`) and "with the fixes"
  (`modern`).
