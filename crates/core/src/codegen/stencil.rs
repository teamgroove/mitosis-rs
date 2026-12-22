//! Generator für Stencil.
use serde_json::{Map, Value};

fn node_name(node: &Value) -> &str {
    node.get("name").and_then(Value::as_str).unwrap_or("div")
}

fn node_children(node: &Value) -> &[Value] {
    node.get("children")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or(&[])
}

fn bindings(node: &Value) -> Option<&Map<String, Value>> {
    node.get("bindings").and_then(Value::as_object)
}

fn properties(node: &Value) -> Option<&Map<String, Value>> {
    node.get("properties").and_then(Value::as_object)
}

fn binding_code<'a>(node: &'a Value, key: &str) -> Option<&'a str> {
    bindings(node)?
        .get(key)?
        .get("code")?
        .as_str()
}

fn normalize_quotes(code: &str) -> String {
    let mut out = String::new();
    let mut chars = code.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\'' {
            out.push('"');
            let mut buf = String::new();
            while let Some(n) = chars.next() {
                if n == '\\' {
                    if let Some(esc) = chars.next() {
                        match esc {
                            '\'' => buf.push('\''),
                            '"' => buf.push_str("\\\""),
                            other => {
                                buf.push('\\');
                                buf.push(other);
                            }
                        }
                    }
                } else if n == '\'' {
                    break;
                } else if n == '"' {
                    buf.push_str("\\\"");
                } else {
                    buf.push(n);
                }
            }
            out.push_str(&buf);
            out.push('"');
        } else {
            out.push(c);
        }
    }
    out
}

fn dash_case(name: &str) -> String {
    let mut out = String::new();
    for (i, c) in name.chars().enumerate() {
        if c.is_uppercase() {
            if i > 0 {
                out.push('-');
            }
            out.push(c.to_ascii_lowercase());
        } else {
            out.push(c);
        }
    }
    out
}

fn is_event_prop(name: &str) -> bool {
    name.starts_with("on")
        && name.chars().nth(2).is_some_and(|c| c.is_ascii_uppercase())
}

fn event_name(prop: &str) -> String {
    let mut chars = prop.strip_prefix("on").unwrap_or(prop).chars();
    match chars.next() {
        Some(c) => c.to_ascii_lowercase().to_string() + chars.as_str(),
        None => String::new(),
    }
}

fn scan_props(code: &str, out: &mut Vec<String>) {
    let bytes = code.as_bytes();
    let mut i = 0;
    while i + 6 <= bytes.len() {
        if &code[i..i + 6] == "props." {
            let start = i + 6;
            let mut end = start;
            while end < bytes.len() {
                let c = bytes[end] as char;
                if c.is_ascii_alphanumeric() || c == '_' || c == '$' {
                    end += 1;
                } else {
                    break;
                }
            }
            if end > start {
                let name = &code[start..end];
                if !out.iter().any(|p| p == name) {
                    out.push(name.to_string());
                }
                i = end;
                continue;
            }
        }
        i += 1;
    }
}

fn scan_node_props(node: &Value, out: &mut Vec<String>) {
    if let Some(b) = bindings(node) {
        for val in b.values() {
            if let Some(code) = val.get("code").and_then(Value::as_str) {
                scan_props(code, out);
            }
        }
    }
    for child in node_children(node) {
        scan_node_props(child, out);
    }
}

fn collect_props(component: &Value) -> Vec<String> {
    let mut out = Vec::new();
    if let Some(children) = component.get("children").and_then(Value::as_array) {
        for child in children {
            scan_node_props(child, &mut out);
        }
    }
    if let Some(state) = component.get("state").and_then(Value::as_object) {
        for val in state.values() {
            if let Some(code) = val.get("code").and_then(Value::as_str) {
                scan_props(code, &mut out);
            }
        }
    }
    if let Some(hooks) = component.get("hooks").and_then(Value::as_object) {
        for val in hooks.values() {
            if let Some(arr) = val.as_array() {
                for hook in arr {
                    if let Some(code) = hook.get("code").and_then(Value::as_str) {
                        scan_props(code, &mut out);
                    }
                }
            } else if let Some(code) = val.get("code").and_then(Value::as_str) {
                scan_props(code, &mut out);
            }
        }
    }
    out.retain(|p| p != "children");
    out
}

fn render_user_imports(component: &Value, target: &str, modern: bool) -> Vec<String> {
    let mut lines = Vec::new();
    let Some(imports) = component.get("imports").and_then(Value::as_array) else {
        return lines;
    };
    for import in imports {
        if let Some(line) = super::render_extra_import(import, target, modern) {
            lines.push(line);
            continue;
        }
        let raw_path = import.get("path").and_then(Value::as_str).unwrap_or("");
        let path = super::rewrite_import_path(raw_path, target, modern);
        let Some(map) = import.get("imports").and_then(Value::as_object) else {
            continue;
        };
        let mut defaults = Vec::new();
        let mut named = Vec::new();
        let mut namespace = None;
        for (local, imported) in map {
            match imported.as_str() {
                Some("default") => defaults.push(local.clone()),
                Some("*") => namespace = Some(local.clone()),
                Some(imported) => {
                    if local == imported {
                        named.push(local.clone());
                    } else {
                        named.push(format!("{imported} as {local}"));
                    }
                }
                None => {}
            }
        }
        if let Some(ns) = namespace {
            lines.push(format!("import * as {ns} from \"{path}\";"));
        } else if !defaults.is_empty() {
            let default = defaults[0].clone();
            if named.is_empty() {
                lines.push(format!("import {default} from \"{path}\";"));
            } else {
                lines.push(format!(
                    "import {default}, {{ {} }} from \"{path}\";",
                    named.join(", ")
                ));
            }
        } else if !named.is_empty() {
            lines.push(format!("import {{ {} }} from \"{path}\";", named.join(", ")));
        }
    }
    lines
}

fn state_map(component: &Value) -> Option<&Map<String, Value>> {
    component.get("state").and_then(Value::as_object)
}

fn transform_code(code: &str, event_props: &[String]) -> String {
    let mut out = normalize_quotes(code);
    for prop in event_props {
        let from = format!("props.{prop}");
        let to = format!("this.{}", event_name(prop));
        out = out.replace(&from, &to);
    }
    out = out.replace("state.", "this.");
    out = out.replace("props.", "this.");
    out
}

fn format_block(code: &str, base: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut depth: usize = 0;
    for (i, raw) in code.lines().enumerate() {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            continue;
        }
        if i == 0 {
            lines.push(format!("{}{}", " ".repeat(base), trimmed));
        } else {
            if trimmed.starts_with('}') {
                depth = depth.saturating_sub(1);
            }
            lines.push(format!("{}{}", " ".repeat(base + depth * 2), trimmed));
        }
        let opens = trimmed.chars().filter(|c| *c == '{').count();
        let closes = trimmed.chars().filter(|c| *c == '}').count();
        if i == 0 {
            depth = depth.saturating_add(opens).saturating_sub(closes);
        } else {
            let net_closes = closes.min(if trimmed.starts_with('}') { 1 } else { 0 });
            let extra_closes = closes.saturating_sub(net_closes);
            depth = depth.saturating_add(opens).saturating_sub(extra_closes);
        }
    }
    lines
}

fn render_placeholder_node(node: &Value, indent: usize) -> String {
    let prec = " ".repeat(indent);
    let name = node_name(node);
    let mut attrs = String::new();
    if let Some(props) = properties(node) {
        for (key, value) in props {
            if key == "_text" || key == "css" {
                continue;
            }
            let key = if key == "className" { "class" } else { key };
            let s = match value {
                Value::String(s) => s.clone(),
                other => other.to_string(),
            };
            attrs.push_str(&format!(" {key}=\"{s}\""));
        }
    }
    format!("{prec}<{name}{attrs}></{name}>")
}

pub fn generate(component: &Value, _path: &str, options: super::Options) -> Result<String, String> {
    let name = component
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or("Component");
    let props = collect_props(component);
    let event_props: Vec<String> = props.iter().filter(|p| is_event_prop(p)).cloned().collect();
    let default_props = component.get("defaultProps").and_then(Value::as_object);
    let mut prop_lines = Vec::new();
    for prop in &props {
        if is_event_prop(prop) {
            prop_lines.push(format!("  @Event() {}: any;", event_name(prop)));
        } else if let Some(code) = default_props
            .and_then(|m| m.get(prop))
            .and_then(|v| v.get("code"))
            .and_then(Value::as_str)
        {
            prop_lines.push(format!(
                "  @Prop() {prop}: any = {};",
                transform_code(code, &event_props)
            ));
        } else {
            prop_lines.push(format!("  @Prop() {prop}: any;"));
        }
    }
    let mut state_lines: Vec<String> = Vec::new();
    let mut member_lines: Vec<String> = Vec::new();
    if let Some(state) = state_map(component) {
        for (key, val) in state {
            let kind = val.get("type").and_then(Value::as_str).unwrap_or("property");
            let code = val.get("code").and_then(Value::as_str).unwrap_or("");
            if kind == "getter" || kind == "method" {
                let transformed = transform_code(code, &event_props);
                member_lines.extend(format_block(&transformed, 2));
            } else {
                state_lines.push(format!(
                    "  @State() {key} = {};",
                    transform_code(code, &event_props)
                ));
            }
        }
    }
    let has_events = props.iter().any(|p| is_event_prop(p));
    let has_props = props.iter().any(|p| !is_event_prop(p));
    let has_state = !state_lines.is_empty();
    let mut imports = vec!["Component", "h", "Fragment"];
    if has_events {
        imports.push("Event");
        imports.push("EventEmitter");
    }
    if has_props {
        imports.push("Prop");
    }
    if has_state {
        imports.push("State");
    }
    let mut out = String::new();
    let user_imports = render_user_imports(component, "stencil", options.modern);
    if !user_imports.is_empty() {
        for line in &user_imports {
            out.push_str(line);
            out.push('\n');
        }
        out.push('\n');
    }
    let import_line = format!("import {{ {} }} from \"@stencil/core\";", imports.join(", "));
    if import_line.len() <= 80 {
        out.push_str(&import_line);
        out.push('\n');
    } else {
        out.push_str("import {\n");
        for item in &imports {
            out.push_str(&format!("  {item},\n"));
        }
        out.push_str("} from \"@stencil/core\";\n");
    }
    out.push_str("\n@Component({\n");
    out.push_str(&format!("  tag: \"{}\",\n", dash_case(name)));
    out.push_str("})\n");
    out.push_str(&format!("export class {name} {{\n"));
    for line in prop_lines.iter().chain(state_lines.iter()) {
        out.push_str(line);
        out.push('\n');
    }
    if !prop_lines.is_empty() || !state_lines.is_empty() {
        out.push('\n');
    }
    if !member_lines.is_empty() {
        for line in &member_lines {
            out.push_str(line);
            out.push('\n');
        }
        out.push('\n');
    }
    out.push_str("  componentDidLoad() {}\n\n");
    out.push_str("  render() {\n");
    let children = component
        .get("children")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or(&[]);
    if let Some(child) = children.first() {
        out.push_str("    return (\n");
        out.push_str(&render_placeholder_node(child, 6));
        out.push_str("\n    );\n");
    } else {
        out.push_str("    return null;\n");
    }
    out.push_str("  }\n}\n");
    Ok(out)
}
