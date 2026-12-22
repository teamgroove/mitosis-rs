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
    out.push_str(&format!("export default class {name} {{}}\n\n"));
    out.push_str("@NgModule({\n");
    out.push_str(&format!("  declarations: [{name}],\n"));
    out.push_str("  imports: [CommonModule],\n");
    out.push_str(&format!("  exports: [{name}],\n"));
    out.push_str("})\n");
    out.push_str(&format!("export class {name}Module {{}}\n"));
    Ok(out)
}
