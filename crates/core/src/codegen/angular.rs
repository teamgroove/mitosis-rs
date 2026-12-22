//! IR → Angular.
//!
//! `options.modern == false` bildet die Original-CLI byte-genau nach; `modern`
//! ist die aufgeräumte Variante.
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

fn properties(node: &Value) -> Option<&Map<String, Value>> {
    node.get("properties").and_then(Value::as_object)
}

fn bindings(node: &Value) -> Option<&Map<String, Value>> {
    node.get("bindings").and_then(Value::as_object)
}

fn binding_code<'a>(node: &'a Value, key: &str) -> Option<&'a str> {
    bindings(node)?
        .get(key)?
        .get("code")?
        .as_str()
}

fn kebab_case(name: &str) -> String {
    let mut out = String::new();
    for (i, c) in name.chars().enumerate() {
        if c.is_ascii_uppercase() {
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

fn is_ident_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_' || c == '$'
}

fn is_ident_start(c: char) -> bool {
    c.is_ascii_alphabetic() || c == '_' || c == '$'
}

/// Ersetzt `state.x` / `props.x` durch `<prefix><x>`.
fn replace_namespace_refs(code: &str, namespace: &str, prefix: &str) -> String {
    let chars: Vec<char> = code.chars().collect();
    let ns: Vec<char> = namespace.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < chars.len() {
        if is_ident_start(chars[i])
            && (i == 0 || !is_ident_char(chars[i - 1]))
            && chars[i..].starts_with(&ns)
            && (i + ns.len() >= chars.len() || !is_ident_char(chars[i + ns.len()]))
        {
            let mut j = i + ns.len();
            while j < chars.len() && chars[j] == ' ' {
                j += 1;
            }
            if j < chars.len() && chars[j] == '.' {
                j += 1;
                while j < chars.len() && chars[j] == ' ' {
                    j += 1;
                }
                let start = j;
                while j < chars.len() && is_ident_char(chars[j]) {
                    j += 1;
                }
                if j > start {
                    let prop: String = chars[start..j].iter().collect();
                    out.push_str(prefix);
                    out.push_str(&prop);
                    i = j;
                    continue;
                }
            }
        }
        out.push(chars[i]);
        i += 1;
    }
    out
}

fn class_code(code: &str) -> String {
    let code = replace_namespace_refs(code, "state", "this.");
    let code = replace_namespace_refs(&code, "props", "this.");
    normalize_quotes(&code)
}

fn indent_block(code: &str, base: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut depth = 0usize;
    for raw in code.lines() {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            continue;
        }
        if trimmed.starts_with('}') && depth > 0 {
            depth -= 1;
        }
        lines.push(format!("{}{}", " ".repeat(base + depth * 2), trimmed));
        if trimmed.ends_with('{') {
            depth += 1;
        }
    }
    lines
}

fn state_lines(component: &Value) -> Vec<String> {
    let Some(state) = component.get("state").and_then(Value::as_object) else {
        return Vec::new();
    };
    let mut properties = Vec::new();
    let mut getters = Vec::new();
    let mut methods = Vec::new();
    for (key, val) in state {
        let kind = val.get("type").and_then(Value::as_str).unwrap_or("property");
        let code = val.get("code").and_then(Value::as_str).unwrap_or("0");
        match kind {
            "getter" => {
                let transformed = class_code(code);
                let mut lines = indent_block(&transformed, 2);
                if lines.is_empty() {
                    lines.push(format!("  get {key}() {{}}"));
                }
                getters.extend(lines);
            }
            "method" | "setter" => {
                let transformed = class_code(code);
                methods.extend(indent_block(&transformed, 2));
            }
            "function" => {
                methods.push(format!("  {key} = {};", class_code(code)));
            }
            _ => {
                properties.push(format!("  {key} = {};", class_code(code)));
            }
        }
    }
    properties.extend(getters);
    properties.extend(methods);
    properties
}

struct Ctx<'a> {
    #[allow(dead_code)]
    component: &'a Value,
    modern: bool,
}

fn render_text_node(node: &Value) -> Option<String> {
    if let Some(text) = properties(node)
        .and_then(|p| p.get("_text"))
        .and_then(Value::as_str)
    {
        let trimmed = text.trim();
        if !trimmed.is_empty() {
            return Some(trimmed.to_string());
        }
    }
    None
}

fn render_node(node: &Value, ctx: &Ctx, indent: usize) -> Vec<String> {
    let prec = " ".repeat(indent);
    if let Some(text) = render_text_node(node) {
        return vec![format!("{prec}{text}")];
    }
    let name = node_name(node);
    let mut attrs: Vec<String> = Vec::new();
    if let Some(props) = properties(node) {
        for (key, value) in props {
            if key == "_text" || key.starts_with('$') {
                continue;
            }
            if let Value::String(s) = value {
                attrs.push(format!("{key}=\"{s}\""));
            }
        }
    }
    let attr_join = if attrs.is_empty() {
        String::new()
    } else {
        format!(" {}", attrs.join(" "))
    };
    let children = node_children(node);
    if children.is_empty() {
        return vec![format!("{prec}<{name}{attr_join}></{name}>")];
    }
    let mut lines = vec![format!("{prec}<{name}{attr_join}>")];
    for child in children {
        lines.extend(render_node(child, ctx, indent + 2));
    }
    lines.push(format!("{prec}</{name}>"));
    lines
}

pub fn generate(
    component: &Value,
    _path: &str,
    options: super::Options,
) -> Result<String, String> {
    let ctx = Ctx {
        component,
        modern: options.modern,
    };
    let name = component.get("name").and_then(Value::as_str).unwrap_or("Component");
    let selector = kebab_case(name);
    let children: Vec<&Value> = component
        .get("children")
        .and_then(Value::as_array)
        .map(|v| v.iter().collect())
        .unwrap_or_default();
    let mut template_lines: Vec<String> = Vec::new();
    for child in &children {
        template_lines.extend(render_node(child, &ctx, 4));
    }
    let template_body = template_lines.join("\n");
    let template = if template_lines.len() <= 1 {
        format!(" ` {} `", template_body.trim())
    } else {
        format!(" `\n{template_body}\n  `")
    };

    let mut out = String::new();
    out.push_str("import { NgModule } from \"@angular/core\";\n");
    out.push_str("import { CommonModule } from \"@angular/common\";\n\n");
    out.push_str("import { Component } from \"@angular/core\";\n\n");
    out.push_str("@Component({\n");
    out.push_str(&format!("  selector: \"{selector}\",\n"));
    out.push_str(&format!("  template: {template},\n"));
    out.push_str("  styles: [\n");
    out.push_str("    `\n");
    out.push_str("      :host {\n");
    out.push_str("        display: contents;\n");
    out.push_str("      }\n");
    out.push_str("    `,\n");
    out.push_str("  ],\n");
    out.push_str("})\n");
    out.push_str(&format!("export default class {name} {{\n"));
    for line in state_lines(component) {
        out.push_str(&line);
        out.push('\n');
    }
    out.push_str("}\n\n");
    out.push_str("@NgModule({\n");
    out.push_str(&format!("  declarations: [{name}],\n"));
    out.push_str("  imports: [CommonModule],\n");
    out.push_str(&format!("  exports: [{name}],\n"));
    out.push_str("})\n");
    out.push_str(&format!("export class {name}Module {{}}\n"));
    Ok(out)
}
