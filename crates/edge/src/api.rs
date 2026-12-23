//! REST-, OpenAPI- und MCP-Logik des Edge-Dienstes.
//!
//! [`route`] ist bewusst frei von CGI/WASI: `(method, path, body)` hinein,
//! `(status, body)` heraus. Dadurch läuft dieselbe Logik nativ in `cargo test`
//! und im wasm-Binary hinter `cgi::handle`.

use std::collections::{HashMap, HashSet};
use std::time::Instant;

use mitosis_rs_core::codegen::{self, Options};
use serde_json::{Map, Value, json};

const VERSION: &str = env!("CARGO_PKG_VERSION");
const MAX_BODY: usize = 1024 * 1024;
const DEFAULT_PATH: &str = "component.lite.tsx";
const MCP_PROTOCOL_VERSION: &str = "2025-03-26";

type ApiResult<T> = Result<T, ApiError>;

#[derive(Debug, Clone)]
struct ApiError {
    status: u16,
    code: &'static str,
    message: String,
}

impl ApiError {
    fn new(status: u16, code: &'static str, message: impl Into<String>) -> Self {
        Self {
            status,
            code,
            message: message.into(),
        }
    }

    fn bad_request(message: impl Into<String>) -> Self {
        Self::new(400, "bad_request", message)
    }

    fn parse_error(message: impl Into<String>) -> Self {
        Self::new(400, "parse_error", message)
    }

    fn compile_error(message: impl Into<String>) -> Self {
        Self::new(400, "compile_error", message)
    }

    fn to_response(&self) -> (u16, String) {
        let body = json!({
            "error": {
                "code": self.code,
                "message": self.message,
            }
        });
        (self.status, body.to_string())
    }
}

/// Zentrale Route: alle Methoden und Pfade des Dienstes.
pub fn route(method: &str, path: &str, body: &str) -> (u16, String) {
    let path = path.split('?').next().unwrap_or(path);

    if body.len() > MAX_BODY {
        return ApiError::bad_request(format!(
            "Body zu groß: {} Bytes (max. {MAX_BODY})",
            body.len()
        ))
        .to_response();
    }

    match (method, path) {
        ("GET", "/") => overview(),
        ("GET", "/health") => health(),
        ("GET", "/v1/targets") => targets(),
        ("POST", "/v1/compile") => compile_endpoint(body),
        ("POST", "/v1/compile-project") => compile_project_endpoint(body),
        ("POST", "/v1/ir") => ir_endpoint(body),
        ("GET", "/openapi.json") => openapi(),
        ("POST", "/mcp") => mcp_endpoint(body),
        (_, "/") | (_, "/health") | (_, "/v1/targets") | (_, "/v1/compile")
        | (_, "/v1/compile-project") | (_, "/v1/ir") | (_, "/openapi.json")
        | (_, "/mcp") => ApiError::new(
            405,
            "method_not_allowed",
            format!("Methode {method} ist für {path} nicht erlaubt"),
        )
        .to_response(),
        _ => ApiError::new(404, "not_found", format!("Route nicht gefunden: {path}")).to_response(),
    }
}

fn overview() -> (u16, String) {
    let body = json!({
        "name": "mitosis-rs",
        "version": VERSION,
        "description": "Mitosis-Komponenten (TSX) in Zielsprachen übersetzen",
        "fork": "Inoffizieller Fork und Port von Mitosis (BuilderIO/mitosis) — https://github.com/BuilderIO/mitosis",
        "links": {
            "targets": "/v1/targets",
            "compile": "/v1/compile",
            "compile_project": "/v1/compile-project",
            "ir": "/v1/ir",
            "health": "/health",
            "openapi": "/openapi.json",
            "mcp": "/mcp",
        }
    });
    (200, body.to_string())
}

fn health() -> (u16, String) {
    let body = json!({
        "status": "ok",
        "targets": codegen::TARGETS.len(),
        "version": VERSION,
        "fork": "Inoffizieller Fork und Port von Mitosis (BuilderIO/mitosis) — https://github.com/BuilderIO/mitosis",
    });
    (200, body.to_string())
}

fn targets() -> (u16, String) {
    let body = json!({
        "targets": codegen::TARGETS,
        "count": codegen::TARGETS.len(),
    });
    (200, body.to_string())
}

fn parse_object(body: &str) -> ApiResult<Map<String, Value>> {
    let value: Value = serde_json::from_str(body)
        .map_err(|error| ApiError::bad_request(format!("Body ist kein gültiges JSON: {error}")))?;
    match value {
        Value::Object(object) => Ok(object),
        _ => Err(ApiError::bad_request("Body muss ein JSON-Objekt sein")),
    }
}

fn required_str(object: &Map<String, Value>, field: &str) -> ApiResult<String> {
    match object.get(field) {
        Some(Value::String(value)) => Ok(value.clone()),
        Some(_) => Err(ApiError::bad_request(format!(
            "Feld '{field}' muss ein String sein"
        ))),
        None => Err(ApiError::bad_request(format!("Feld '{field}' fehlt"))),
    }
}

fn optional_str(object: &Map<String, Value>, field: &str) -> ApiResult<Option<String>> {
    match object.get(field) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(value)) => Ok(Some(value.clone())),
        Some(_) => Err(ApiError::bad_request(format!(
            "Feld '{field}' muss ein String sein"
        ))),
    }
}

fn check_target(target: &str) -> ApiResult<()> {
    if codegen::TARGETS.contains(&target) {
        Ok(())
    } else {
        Err(ApiError::new(
            400,
            "unknown_target",
            format!("unbekanntes Ziel: {target}"),
        ))
    }
}

fn parse_mode(object: &Map<String, Value>) -> ApiResult<(&'static str, Options)> {
    let mode = optional_str(object, "mode")?;
    match mode.as_deref() {
        None | Some("modern") => Ok(("modern", Options::MODERN)),
        Some("compat") => Ok(("compat", Options::COMPAT)),
        Some(other) => Err(ApiError::bad_request(format!(
            "unbekannter Modus: {other} (bekannt: modern, compat)"
        ))),
    }
}

fn build_component(source: &str, path: &str) -> ApiResult<Value> {
    mitosis_rs_core::build(source).map_err(|error| {
        let message = error.replacen("<eingabe>", path, 1);
        if message.contains(": parse:") {
            ApiError::parse_error(message)
        } else {
            ApiError::compile_error(message)
        }
    })
}

fn compile_component(
    source: &str,
    target: &str,
    path: &str,
    options: Options,
) -> ApiResult<String> {
    let component = build_component(source, path)?;
    codegen::generate(target, &component, path, options).map_err(|error| {
        let message = if error.starts_with(path) {
            error
        } else {
            format!("{path}: {error}")
        };
        ApiError::compile_error(message)
    })
}

fn parse_files(object: &Map<String, Value>) -> ApiResult<Vec<(String, String)>> {
    let value = object
        .get("files")
        .ok_or_else(|| ApiError::bad_request("Feld 'files' fehlt"))?;
    let files = value
        .as_object()
        .ok_or_else(|| ApiError::bad_request("Feld 'files' muss ein Objekt sein"))?;
    let mut out = Vec::with_capacity(files.len());
    for (path, source) in files {
        let source = source.as_str().ok_or_else(|| {
            ApiError::bad_request(format!("Datei '{path}' muss ein String sein"))
        })?;
        out.push((path.clone(), source.to_string()));
    }
    Ok(out)
}

fn compile_project_files(
    files: &[(String, String)],
    entry: &str,
    target: &str,
    options: Options,
) -> ApiResult<Vec<(String, String)>> {
    let all_files: HashSet<String> = files.iter().map(|(path, _)| path.clone()).collect();
    let mut components: Vec<String> = files
        .iter()
        .filter(|(path, _)| mitosis_rs_core::project::is_component_path(path))
        .map(|(path, _)| path.clone())
        .collect();
    components.sort();
    components.dedup();
    if components.is_empty() {
        return Err(ApiError::compile_error(
            "keine Komponenten gefunden: die Dateiliste enthält keine .lite.tsx-Datei",
        ));
    }
    if entry.is_empty() || !all_files.contains(entry) {
        return Err(ApiError::compile_error(format!(
            "Einstiegskomponente nicht gefunden: {entry}"
        )));
    }

    let order = mitosis_rs_core::project::dependency_order(files, &all_files, &components)
        .map_err(ApiError::compile_error)?;
    let source_map: HashMap<&str, &str> = files
        .iter()
        .map(|(path, source)| (path.as_str(), source.as_str()))
        .collect();
    let mut out = Vec::with_capacity(order.len());
    for rel in &order {
        let source = source_map
            .get(rel.as_str())
            .ok_or_else(|| ApiError::compile_error(format!("{rel}: Quelle fehlt")))?;
        let component = build_component(source, rel)?;
        let code = codegen::generate(target, &component, rel, options).map_err(|error| {
            let message = if error.starts_with(rel.as_str()) {
                error
            } else {
                format!("{rel} ({target}): {error}")
            };
            ApiError::compile_error(message)
        })?;
        let output_rel = mitosis_rs_core::project::replace_component_extension(rel, target, false);
        out.push((output_rel, code));
    }
    Ok(out)
}

struct CompileOutcome {
    target: String,
    path: String,
    mode: String,
    code: String,
    ms: u64,
}

struct ProjectOutcome {
    target: String,
    files: Vec<(String, String)>,
    ms: u64,
}

struct IrOutcome {
    ir: Value,
    ms: u64,
}

fn run_compile(object: &Map<String, Value>) -> ApiResult<CompileOutcome> {
    let target = required_str(object, "target")?;
    check_target(&target)?;
    let source = required_str(object, "source")?;
    let path = optional_str(object, "path")?.unwrap_or_else(|| DEFAULT_PATH.to_string());
    let (mode, options) = parse_mode(object)?;
    let start = Instant::now();
    let code = compile_component(&source, &target, &path, options)?;
    let ms = start.elapsed().as_millis() as u64;
    Ok(CompileOutcome {
        target,
        path,
        mode: mode.to_string(),
        code,
        ms,
    })
}

fn run_compile_project(object: &Map<String, Value>) -> ApiResult<ProjectOutcome> {
    let target = required_str(object, "target")?;
    check_target(&target)?;
    let files = parse_files(object)?;
    let entry = required_str(object, "entry")?;
    let (_mode, options) = parse_mode(object)?;
    let start = Instant::now();
    let compiled = compile_project_files(&files, &entry, &target, options)?;
    let ms = start.elapsed().as_millis() as u64;
    Ok(ProjectOutcome {
        target,
        files: compiled,
        ms,
    })
}

fn run_ir(object: &Map<String, Value>) -> ApiResult<IrOutcome> {
    let source = required_str(object, "source")?;
    let start = Instant::now();
    let ir = build_component(&source, DEFAULT_PATH)?;
    let ms = start.elapsed().as_millis() as u64;
    Ok(IrOutcome { ir, ms })
}

fn compile_endpoint(body: &str) -> (u16, String) {
    let result = parse_object(body).and_then(|object| run_compile(&object));
    match result {
        Ok(outcome) => {
            let body = json!({
                "target": outcome.target,
                "path": outcome.path,
                "mode": outcome.mode,
                "code": outcome.code,
                "ms": outcome.ms,
            });
            (200, body.to_string())
        }
        Err(error) => error.to_response(),
    }
}

fn compile_project_endpoint(body: &str) -> (u16, String) {
    let result = parse_object(body).and_then(|object| run_compile_project(&object));
    match result {
        Ok(outcome) => {
            let mut files = Map::new();
            for (path, code) in outcome.files {
                files.insert(path, Value::String(code));
            }
            let body = json!({
                "target": outcome.target,
                "files": Value::Object(files),
                "ms": outcome.ms,
            });
            (200, body.to_string())
        }
        Err(error) => error.to_response(),
    }
}

fn ir_endpoint(body: &str) -> (u16, String) {
    let result = parse_object(body).and_then(|object| run_ir(&object));
    match result {
        Ok(outcome) => {
            let body = json!({
                "ir": outcome.ir,
                "ms": outcome.ms,
            });
            (200, body.to_string())
        }
        Err(error) => error.to_response(),
    }
}

// ---------------------------------------------------------------------------
// MCP: JSON-RPC 2.0 über HTTP, ohne Session/SSE
// ---------------------------------------------------------------------------

fn mcp_endpoint(body: &str) -> (u16, String) {
    let request: Value = match serde_json::from_str(body) {
        Ok(value) => value,
        Err(error) => {
            let response = json!({
                "jsonrpc": "2.0",
                "id": null,
                "error": {
                    "code": -32700,
                    "message": format!("Parse error: {error}"),
                }
            });
            return (400, response.to_string());
        }
    };

    let Some(object) = request.as_object() else {
        return rpc_error(Value::Null, -32600, "Invalid Request: Body muss ein Objekt sein");
    };
    let id = object.get("id").cloned().unwrap_or(Value::Null);
    let Some(method) = object.get("method").and_then(Value::as_str) else {
        return rpc_error(id, -32600, "Invalid Request: Feld 'method' fehlt");
    };
    let params = object.get("params");

    match method {
        "notifications/initialized" => (202, String::new()),
        "initialize" => {
            let requested = params
                .and_then(Value::as_object)
                .and_then(|params| params.get("protocolVersion"))
                .and_then(Value::as_str)
                .filter(|version| !version.is_empty())
                .unwrap_or(MCP_PROTOCOL_VERSION);
            let result = json!({
                "protocolVersion": requested,
                "capabilities": {
                    "tools": {},
                },
                "serverInfo": {
                    "name": "mitosis-rs",
                    "version": VERSION,
                },
            });
            rpc_result(id, result)
        }
        "ping" => rpc_result(id, json!({})),
        "tools/list" => rpc_result(id, json!({ "tools": tool_definitions() })),
        "tools/call" => tools_call(id, params),
        other => rpc_error(id, -32601, &format!("Methode nicht gefunden: {other}")),
    }
}

fn rpc_result(id: Value, result: Value) -> (u16, String) {
    let response = json!({
        "jsonrpc": "2.0",
        "id": id,
        "result": result,
    });
    (200, response.to_string())
}

fn rpc_error(id: Value, code: i64, message: &str) -> (u16, String) {
    let response = json!({
        "jsonrpc": "2.0",
        "id": id,
        "error": {
            "code": code,
            "message": message,
        }
    });
    (200, response.to_string())
}

fn tool_text(id: Value, text: impl Into<String>) -> (u16, String) {
    rpc_result(
        id,
        json!({
            "content": [
                {
                    "type": "text",
                    "text": text.into(),
                }
            ]
        }),
    )
}

fn tool_error(id: Value, message: impl Into<String>) -> (u16, String) {
    rpc_result(
        id,
        json!({
            "content": [
                {
                    "type": "text",
                    "text": message.into(),
                }
            ],
            "isError": true,
        }),
    )
}

fn tool_definitions() -> Value {
    json!([
        {
            "name": "compile_component",
            "description": "Einen Mitosis-Baustein (TSX) in ein Ziel übersetzen. Antwort ist der erzeugte Code als Text.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "source": { "type": "string", "description": "TSX-Quelltext der .lite.tsx-Komponente" },
                    "target": { "type": "string", "description": "Ziel aus list_targets, z. B. react oder svelte" },
                    "path": { "type": "string", "description": "Dateiname für Fehlermeldungen (Default: component.lite.tsx)" },
                    "mode": { "type": "string", "enum": ["modern", "compat"], "description": "modern (Default) oder compat" },
                },
                "required": ["source", "target"],
            },
        },
        {
            "name": "compile_project",
            "description": "Mehrere Mitosis-Komponenten als Projekt in ein Ziel übersetzen. Antwort ist JSON {pfad: code}.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "files": {
                        "type": "object",
                        "additionalProperties": { "type": "string" },
                        "description": "Pfad zu TSX-Quelltext",
                    },
                    "entry": { "type": "string", "description": "Pfad der Einstiegskomponente" },
                    "target": { "type": "string", "description": "Ziel aus list_targets" },
                    "mode": { "type": "string", "enum": ["modern", "compat"], "description": "modern (Default) oder compat" },
                },
                "required": ["files", "entry", "target"],
            },
        },
        {
            "name": "list_targets",
            "description": "Alle verfügbaren Zielsprachen, eine Zeile, kommagetrennt.",
            "inputSchema": {
                "type": "object",
                "properties": {},
            },
        },
        {
            "name": "emit_ir",
            "description": "Die Mitosis-IR einer Komponente als JSON ausgeben.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "source": { "type": "string", "description": "TSX-Quelltext der .lite.tsx-Komponente" },
                },
                "required": ["source"],
            },
        },
    ])
}

fn tools_call(id: Value, params: Option<&Value>) -> (u16, String) {
    let params = params.and_then(Value::as_object);
    let Some(name) = params
        .and_then(|params| params.get("name"))
        .and_then(Value::as_str)
    else {
        return rpc_error(id, -32602, "Invalid params: Feld 'name' fehlt");
    };

    let args = match params.and_then(|params| params.get("arguments")) {
        None | Some(Value::Null) => Map::new(),
        Some(Value::Object(args)) => args.clone(),
        Some(_) => return tool_error(id, "arguments muss ein JSON-Objekt sein"),
    };

    match name {
        "compile_component" => match run_compile(&args) {
            Ok(outcome) => tool_text(id, outcome.code),
            Err(error) => tool_error(id, format!("{}: {}", error.code, error.message)),
        },
        "compile_project" => match run_compile_project(&args) {
            Ok(outcome) => {
                let mut files = Map::new();
                for (path, code) in outcome.files {
                    files.insert(path, Value::String(code));
                }
                let text = Value::Object(files).to_string();
                tool_text(id, text)
            }
            Err(error) => tool_error(id, format!("{}: {}", error.code, error.message)),
        },
        "list_targets" => tool_text(id, codegen::TARGETS.join(", ")),
        "emit_ir" => match run_ir(&args) {
            Ok(outcome) => match serde_json::to_string_pretty(&outcome.ir) {
                Ok(text) => tool_text(id, text),
                Err(error) => tool_error(id, format!("IR nicht serialisierbar: {error}")),
            },
            Err(error) => tool_error(id, format!("{}: {}", error.code, error.message)),
        },
        other => tool_error(id, format!("unbekanntes Werkzeug: {other}")),
    }
}

// ---------------------------------------------------------------------------
// OpenAPI 3.1.0
// ---------------------------------------------------------------------------

fn openapi() -> (u16, String) {
    let document = json!({
        "openapi": "3.1.0",
        "info": {
            "title": "mitosis-rs API",
            "description": "Inoffizieller Fork und Port von Mitosis (BuilderIO/mitosis) — https://github.com/BuilderIO/mitosis",
            "version": VERSION,
            "description": "Mitosis-Komponenten (TSX) per REST, OpenAPI und MCP übersetzen.",
        },
        "servers": [
            { "url": "https://api.mitosis.apps.aicore.run" }
        ],
        "paths": {
            "/": {
                "get": {
                    "summary": "Übersicht und Links",
                    "responses": {
                        "200": {
                            "description": "Dienstübersicht",
                            "content": {
                                "application/json": {
                                    "schema": { "type": "object" }
                                }
                            }
                        }
                    }
                }
            },
            "/health": {
                "get": {
                    "summary": "Gesundheitsstatus",
                    "responses": {
                        "200": {
                            "description": "Status",
                            "content": {
                                "application/json": {
                                    "schema": { "$ref": "#/components/schemas/HealthResponse" }
                                }
                            }
                        }
                    }
                }
            },
            "/v1/targets": {
                "get": {
                    "summary": "Verfügbare Ziele",
                    "responses": {
                        "200": {
                            "description": "Zielliste",
                            "content": {
                                "application/json": {
                                    "schema": { "$ref": "#/components/schemas/TargetsResponse" }
                                }
                            }
                        }
                    }
                }
            },
            "/v1/compile": {
                "post": {
                    "summary": "Eine Komponente in ein Ziel übersetzen",
                    "requestBody": {
                        "required": true,
                        "content": {
                            "application/json": {
                                "schema": { "$ref": "#/components/schemas/CompileRequest" }
                            }
                        }
                    },
                    "responses": {
                        "200": {
                            "description": "Erzeugter Code",
                            "content": {
                                "application/json": {
                                    "schema": { "$ref": "#/components/schemas/CompileResponse" }
                                }
                            }
                        },
                        "400": { "$ref": "#/components/responses/Error" }
                    }
                }
            },
            "/v1/compile-project": {
                "post": {
                    "summary": "Mehrere Komponenten als Projekt übersetzen",
                    "requestBody": {
                        "required": true,
                        "content": {
                            "application/json": {
                                "schema": { "$ref": "#/components/schemas/CompileProjectRequest" }
                            }
                        }
                    },
                    "responses": {
                        "200": {
                            "description": "Erzeugte Dateien",
                            "content": {
                                "application/json": {
                                    "schema": { "$ref": "#/components/schemas/CompileProjectResponse" }
                                }
                            }
                        },
                        "400": { "$ref": "#/components/responses/Error" }
                    }
                }
            },
            "/v1/ir": {
                "post": {
                    "summary": "IR einer Komponente ausgeben",
                    "requestBody": {
                        "required": true,
                        "content": {
                            "application/json": {
                                "schema": { "$ref": "#/components/schemas/IrRequest" }
                            }
                        }
                    },
                    "responses": {
                        "200": {
                            "description": "IR",
                            "content": {
                                "application/json": {
                                    "schema": { "$ref": "#/components/schemas/IrResponse" }
                                }
                            }
                        },
                        "400": { "$ref": "#/components/responses/Error" }
                    }
                }
            },
            "/openapi.json": {
                "get": {
                    "summary": "Dieses OpenAPI-Dokument",
                    "responses": {
                        "200": {
                            "description": "OpenAPI 3.1.0",
                            "content": {
                                "application/json": {
                                    "schema": { "type": "object" }
                                }
                            }
                        }
                    }
                }
            },
            "/mcp": {
                "post": {
                    "summary": "MCP JSON-RPC 2.0 (Streamable HTTP)",
                    "requestBody": {
                        "required": true,
                        "content": {
                            "application/json": {
                                "schema": { "$ref": "#/components/schemas/JsonRpcRequest" }
                            }
                        }
                    },
                    "responses": {
                        "200": {
                            "description": "JSON-RPC-Antwort",
                            "content": {
                                "application/json": {
                                    "schema": { "type": "object" }
                                }
                            }
                        },
                        "202": {
                            "description": "Notification angenommen (ohne Body)"
                        },
                        "400": { "$ref": "#/components/responses/Error" }
                    }
                }
            }
        },
        "components": {
            "schemas": {
                "Error": {
                    "type": "object",
                    "required": ["error"],
                    "properties": {
                        "error": {
                            "type": "object",
                            "required": ["code", "message"],
                            "properties": {
                                "code": {
                                    "type": "string",
                                    "enum": [
                                        "unknown_target",
                                        "parse_error",
                                        "compile_error",
                                        "bad_request",
                                        "not_found",
                                        "method_not_allowed"
                                    ]
                                },
                                "message": { "type": "string" }
                            }
                        }
                    }
                },
                "HealthResponse": {
                    "type": "object",
                    "required": ["status", "targets", "version"],
                    "properties": {
                        "status": { "type": "string", "const": "ok" },
                        "targets": { "type": "integer" },
                        "version": { "type": "string" }
                    }
                },
                "TargetsResponse": {
                    "type": "object",
                    "required": ["targets", "count"],
                    "properties": {
                        "targets": {
                            "type": "array",
                            "items": { "type": "string" }
                        },
                        "count": { "type": "integer" }
                    }
                },
                "CompileRequest": {
                    "type": "object",
                    "required": ["source", "target"],
                    "properties": {
                        "source": { "type": "string", "description": "TSX-Quelltext" },
                        "target": { "type": "string" },
                        "path": { "type": "string", "default": "component.lite.tsx" },
                        "mode": { "type": "string", "enum": ["modern", "compat"], "default": "modern" }
                    }
                },
                "CompileResponse": {
                    "type": "object",
                    "required": ["target", "path", "mode", "code", "ms"],
                    "properties": {
                        "target": { "type": "string" },
                        "path": { "type": "string" },
                        "mode": { "type": "string", "enum": ["modern", "compat"] },
                        "code": { "type": "string" },
                        "ms": { "type": "integer" }
                    }
                },
                "CompileProjectRequest": {
                    "type": "object",
                    "required": ["files", "entry", "target"],
                    "properties": {
                        "files": {
                            "type": "object",
                            "additionalProperties": { "type": "string" }
                        },
                        "entry": { "type": "string" },
                        "target": { "type": "string" },
                        "mode": { "type": "string", "enum": ["modern", "compat"], "default": "modern" }
                    }
                },
                "CompileProjectResponse": {
                    "type": "object",
                    "required": ["target", "files", "ms"],
                    "properties": {
                        "target": { "type": "string" },
                        "files": {
                            "type": "object",
                            "additionalProperties": { "type": "string" }
                        },
                        "ms": { "type": "integer" }
                    }
                },
                "IrRequest": {
                    "type": "object",
                    "required": ["source"],
                    "properties": {
                        "source": { "type": "string" }
                    }
                },
                "IrResponse": {
                    "type": "object",
                    "required": ["ir", "ms"],
                    "properties": {
                        "ir": { "type": "object" },
                        "ms": { "type": "integer" }
                    }
                },
                "JsonRpcRequest": {
                    "type": "object",
                    "required": ["jsonrpc", "method"],
                    "properties": {
                        "jsonrpc": { "type": "string", "const": "2.0" },
                        "id": {},
                        "method": { "type": "string" },
                        "params": {}
                    }
                }
            },
            "responses": {
                "Error": {
                    "description": "Fehler",
                    "content": {
                        "application/json": {
                            "schema": { "$ref": "#/components/schemas/Error" }
                        }
                    }
                }
            }
        }
    });
    (200, document.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    const SOURCE: &str = r#"export default function Counter(props) {
  return <button onClick={() => props.onClick()}>{props.label}</button>;
}"#;

    fn json_body(response: &(u16, String)) -> Value {
        serde_json::from_str(&response.1).expect("Antwort ist JSON")
    }

    fn rpc(method: &str, id: u64, params: Value) -> Value {
        let body = json!({
            "jsonrpc": "2.0",
            "id": id,
            "method": method,
            "params": params,
        });
        let response = route("POST", "/mcp", &body.to_string());
        assert_eq!(response.0, 200);
        json_body(&response)
    }

    #[test]
    fn health_und_uebersicht() {
        let health = route("GET", "/health", "");
        assert_eq!(health.0, 200);
        let value = json_body(&health);
        assert_eq!(value["status"], "ok");
        assert_eq!(value["targets"], 21);
        assert_eq!(value["version"], VERSION);

        let overview = route("GET", "/", "");
        assert_eq!(overview.0, 200);
        let value = json_body(&overview);
        assert_eq!(value["links"]["targets"], "/v1/targets");
        assert_eq!(value["links"]["openapi"], "/openapi.json");
        assert_eq!(value["links"]["mcp"], "/mcp");
    }

    #[test]
    fn targets_kommen_aus_dem_kern() {
        let response = route("GET", "/v1/targets", "");
        assert_eq!(response.0, 200);
        let value = json_body(&response);
        assert_eq!(value["count"], codegen::TARGETS.len());
        let listed: Vec<&str> = value["targets"]
            .as_array()
            .unwrap()
            .iter()
            .map(|target| target.as_str().unwrap())
            .collect();
        assert_eq!(listed, codegen::TARGETS);
        assert_eq!(listed.len(), 21);
    }

    #[test]
    fn compile_react_und_svelte() {
        for target in ["react", "svelte"] {
            let body = json!({
                "source": SOURCE,
                "target": target,
                "path": "counter.lite.tsx",
            });
            let response = route("POST", "/v1/compile", &body.to_string());
            assert_eq!(response.0, 200, "{target}: {}", response.1);
            let value = json_body(&response);
            assert_eq!(value["target"], target);
            assert_eq!(value["path"], "counter.lite.tsx");
            assert_eq!(value["mode"], "modern");
            let code = value["code"].as_str().unwrap();
            assert!(!code.is_empty());
            assert!(code.contains("button"), "{target}: {code}");
            assert!(value["ms"].is_u64());
        }
    }

    #[test]
    fn compile_compat_modus() {
        let body = json!({ "source": SOURCE, "target": "react", "mode": "compat" });
        let response = route("POST", "/v1/compile", &body.to_string());
        assert_eq!(response.0, 200, "{}", response.1);
        assert_eq!(json_body(&response)["mode"], "compat");
    }

    #[test]
    fn unbekanntes_ziel_und_fehlerfaelle() {
        let body = json!({ "source": SOURCE, "target": "xyz" });
        let response = route("POST", "/v1/compile", &body.to_string());
        assert_eq!(response.0, 400);
        assert_eq!(json_body(&response)["error"]["code"], "unknown_target");

        let body = json!({ "source": "export default function X( {", "target": "react" });
        let response = route("POST", "/v1/compile", &body.to_string());
        assert_eq!(response.0, 400);
        assert_eq!(json_body(&response)["error"]["code"], "parse_error");

        let response = route("POST", "/v1/compile", "{kaputt");
        assert_eq!(response.0, 400);
        assert_eq!(json_body(&response)["error"]["code"], "bad_request");

        let body = json!({ "target": "react" });
        let response = route("POST", "/v1/compile", &body.to_string());
        assert_eq!(response.0, 400);
        assert_eq!(json_body(&response)["error"]["code"], "bad_request");

        let big = "x".repeat(MAX_BODY + 1);
        let response = route("POST", "/v1/ir", &big);
        assert_eq!(response.0, 400);
        assert_eq!(json_body(&response)["error"]["code"], "bad_request");

        let response = route("GET", "/gibt-es-nicht", "");
        assert_eq!(response.0, 404);
        assert_eq!(json_body(&response)["error"]["code"], "not_found");

        let response = route("GET", "/v1/compile", "");
        assert_eq!(response.0, 405);
        assert_eq!(json_body(&response)["error"]["code"], "method_not_allowed");
    }

    #[test]
    fn compile_project_loest_kind_auf() {
        let body = json!({
            "files": {
                "src/App.lite.tsx": "import Header from './Header.lite.tsx';\nexport default function App() { return <div><Header /></div>; }",
                "src/Header.lite.tsx": "export default function Header() { return <header>hi</header>; }",
            },
            "entry": "src/App.lite.tsx",
            "target": "react",
        });
        let response = route("POST", "/v1/compile-project", &body.to_string());
        assert_eq!(response.0, 200, "{}", response.1);
        let value = json_body(&response);
        assert_eq!(value["target"], "react");
        let files = value["files"].as_object().unwrap();
        assert!(files.contains_key("src/App.jsx"));
        assert!(files.contains_key("src/Header.jsx"));
    }

    #[test]
    fn ir_und_openapi() {
        let body = json!({ "source": SOURCE });
        let response = route("POST", "/v1/ir", &body.to_string());
        assert_eq!(response.0, 200, "{}", response.1);
        let value = json_body(&response);
        assert_eq!(value["ir"]["@type"], "@builder.io/mitosis/component");

        let response = route("GET", "/openapi.json", "");
        assert_eq!(response.0, 200);
        let value = json_body(&response);
        assert_eq!(value["openapi"], "3.1.0");
        let paths = value["paths"].as_object().unwrap();
        for path in [
            "/",
            "/health",
            "/v1/targets",
            "/v1/compile",
            "/v1/compile-project",
            "/v1/ir",
            "/openapi.json",
            "/mcp",
        ] {
            assert!(paths.contains_key(path), "Pfad fehlt: {path}");
        }
        assert_eq!(paths.len(), 8);
    }

    #[test]
    fn mcp_initialize_list_call_und_fehler() {
        let init = rpc(
            "initialize",
            1,
            json!({ "protocolVersion": "2025-03-26", "capabilities": {}, "clientInfo": { "name": "test" } }),
        );
        assert_eq!(init["result"]["protocolVersion"], "2025-03-26");
        assert!(init["result"]["capabilities"]["tools"].is_object());
        assert_eq!(init["result"]["serverInfo"]["version"], VERSION);

        let notification = route(
            "POST",
            "/mcp",
            r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#,
        );
        assert_eq!(notification.0, 202);
        assert!(notification.1.is_empty());

        let list = rpc("tools/list", 2, json!({}));
        let tools = list["result"]["tools"].as_array().unwrap();
        assert_eq!(tools.len(), 4);
        let names: Vec<&str> = tools.iter().map(|tool| tool["name"].as_str().unwrap()).collect();
        assert_eq!(
            names,
            vec!["compile_component", "compile_project", "list_targets", "emit_ir"]
        );

        let call = rpc(
            "tools/call",
            3,
            json!({
                "name": "compile_component",
                "arguments": { "source": SOURCE, "target": "react" }
            }),
        );
        assert!(call["result"]["isError"].is_null());
        let text = call["result"]["content"][0]["text"].as_str().unwrap();
        assert!(text.contains("button"));

        let unknown_tool = rpc(
            "tools/call",
            4,
            json!({ "name": "gibt_es_nicht", "arguments": {} }),
        );
        assert_eq!(unknown_tool["result"]["isError"], true);
        assert!(
            unknown_tool["result"]["content"][0]["text"]
                .as_str()
                .unwrap()
                .contains("gibt_es_nicht")
        );

        let unknown_method = rpc("gibt/es/nicht", 5, json!({}));
        assert_eq!(unknown_method["error"]["code"], -32601);

        let ping = rpc("ping", 6, json!({}));
        assert_eq!(ping["result"], json!({}));

        let list_targets = rpc(
            "tools/call",
            7,
            json!({ "name": "list_targets", "arguments": {} }),
        );
        let text = list_targets["result"]["content"][0]["text"].as_str().unwrap();
        assert_eq!(text.lines().count(), 1);
        assert_eq!(text.split(", ").count(), 21);
    }
}
