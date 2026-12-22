//! IR → Angular.
//!
//! `options.modern == false` bildet die Original-CLI byte-genau nach; `modern`
//! ist die aufgeräumte Variante.
use serde_json::{Map, Value};
use std::cell::RefCell;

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

fn template_code(code: &str, outputs: &[String]) -> String {
    let mut code = replace_namespace_refs(code, "state", "");
    for out in outputs {
        let call = format!("props.{out}(");
        let emit = format!("this.{out}.emit(");
        code = code.replace(&call, &emit);
    }
    let code = replace_namespace_refs(&code, "props", "");
    simplify_arrows(&code)
}

fn simplify_arrows(code: &str) -> String {
    // `(item) =>` → `item =>` (Prettier-Standard für ein Argument).
    let chars: Vec<char> = code.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '(' {
            let mut j = i + 1;
            while j < chars.len() && (chars[j].is_ascii_alphanumeric() || chars[j] == '_') {
                j += 1;
            }
            if j > i + 1 && j < chars.len() && chars[j] == ')' {
                let mut k = j + 1;
                while k < chars.len() && chars[k] == ' ' {
                    k += 1;
                }
                if k + 1 < chars.len() && chars[k] == '=' && chars[k + 1] == '>' {
                    out.extend(chars[i + 1..j].iter());
                    out.push_str(" =>");
                    i = k + 2;
                    continue;
                }
            }
        }
        out.push(chars[i]);
        i += 1;
    }
    out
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

fn is_event_key(key: &str) -> bool {
    key.starts_with("on") && key.chars().nth(2).is_some_and(|c| c.is_ascii_uppercase())
}

fn is_output_name(name: &str) -> bool {
    name.starts_with("on") && name.chars().nth(2).is_some_and(|c| c.is_ascii_uppercase())
}

fn collect_props_from_code(
    code: &str,
    from_template: bool,
    inputs: &mut Vec<String>,
    outputs: &mut Vec<String>,
) {
    let chars: Vec<char> = code.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if is_ident_start(chars[i])
            && (i == 0 || !is_ident_char(chars[i - 1]))
            && chars[i..].starts_with(&['p', 'r', 'o', 'p', 's'])
            && (i + 5 >= chars.len() || !is_ident_char(chars[i + 5]))
        {
            let mut j = i + 5;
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
                    let name: String = chars[start..j].iter().collect();
                    if name != "children" {
                        let is_output = from_template && is_output_name(&name);
                        if is_output {
                            if !outputs.contains(&name) && !inputs.contains(&name) {
                                outputs.push(name);
                            }
                        } else if !inputs.contains(&name) && !outputs.contains(&name) {
                            inputs.push(name);
                        }
                    }
                    i = j;
                    continue;
                }
            }
        }
        i += 1;
    }
}

fn collect_props_from_node(
    node: &Value,
    depth: usize,
    inputs: &mut Vec<String>,
    outputs: &mut Vec<String>,
) {
    if depth > 100 {
        return;
    }
    if let Some(b) = bindings(node) {
        for (key, val) in b {
            if key == "css" {
                continue;
            }
            if let Some(code) = val.get("code").and_then(Value::as_str) {
                collect_props_from_code(code, true, inputs, outputs);
            }
        }
    }
    for child in node_children(node) {
        collect_props_from_node(child, depth + 1, inputs, outputs);
    }
    if let Some(alt) = node.get("meta").and_then(|m| m.get("else")) {
        collect_props_from_node(alt, depth + 1, inputs, outputs);
    }
}

fn collect_props(component: &Value) -> (Vec<String>, Vec<String>) {
    let mut inputs = Vec::new();
    let mut outputs = Vec::new();
    if let Some(children) = component.get("children").and_then(Value::as_array) {
        for child in children {
            collect_props_from_node(child, 0, &mut inputs, &mut outputs);
        }
    }
    if let Some(hooks) = component.get("hooks").and_then(Value::as_object) {
        for key in ["onMount", "onUnMount", "onUpdate"] {
            if let Some(v) = hooks.get(key) {
                let entries: Vec<&Value> = match v {
                    Value::Array(a) => a.iter().collect(),
                    Value::Object(_) => vec![v],
                    _ => Vec::new(),
                };
                for entry in entries {
                    if let Some(code) = entry.get("code").and_then(Value::as_str) {
                        collect_props_from_code(code, false, &mut inputs, &mut outputs);
                    }
                }
            }
        }
    }
    if let Some(state) = component.get("state").and_then(Value::as_object) {
        for val in state.values() {
            if let Some(code) = val.get("code").and_then(Value::as_str) {
                collect_props_from_code(code, false, &mut inputs, &mut outputs);
            }
        }
    }
    (inputs, outputs)
}

struct Ctx<'a> {
    #[allow(dead_code)]
    inputs: &'a [String],
    outputs: &'a [String],
    trackby_idx: RefCell<usize>,
    trackby_methods: RefCell<Vec<String>>,
    css_blocks: RefCell<Vec<(String, String)>>,
    #[allow(dead_code)]
    modern: bool,
}

fn capitalize(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        Some(c) => c.to_uppercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    }
}

fn find_key_code(node: &Value, depth: usize) -> Option<String> {
    if depth > 100 {
        return None;
    }
    if let Some(code) = binding_code(node, "key") {
        if !code.trim().is_empty() {
            return Some(code.to_string());
        }
    }
    for child in node_children(node) {
        if let Some(found) = find_key_code(child, depth + 1) {
            return Some(found);
        }
    }
    None
}

fn render_ng_for(node: &Value, ctx: &Ctx, indent: usize) -> Vec<String> {
    let prec = " ".repeat(indent);
    let for_name = node
        .get("scope")
        .and_then(|s| s.get("forName"))
        .and_then(Value::as_str)
        .unwrap_or("item");
    let index_name = node
        .get("scope")
        .and_then(|s| s.get("indexName"))
        .and_then(Value::as_str);
    let each = template_code(binding_code(node, "each").unwrap_or(""), ctx.outputs);
    let mut spec = format!("let {for_name} of {each}");
    if let Some(index) = index_name {
        spec.push_str(&format!("; index as {index}"));
    }
    let children = node_children(node);
    let key = children.iter().find_map(|c| find_key_code(c, 0));
    let mut track_by = None;
    if let Some(key_code) = key {
        let idx = *ctx.trackby_idx.borrow();
        *ctx.trackby_idx.borrow_mut() = idx + 1;
        let method = format!("trackBy{}{}", capitalize(for_name), idx);
        let ret = template_code(&key_code, ctx.outputs);
        ctx.trackby_methods.borrow_mut().push(format!(
            "  {method}(index, {for_name}) {{\n    return {ret};\n  }}"
        ));
        spec.push_str(&format!("; trackBy: {method}"));
        track_by = Some(method);
    }
    let _ = track_by;
    if children.is_empty() {
        return vec![format!("{prec}<ng-container *ngFor=\"{spec}\"></ng-container>")];
    }
    let text_like = children.iter().all(|c| {
        render_text_node(c).is_some()
            || binding_code(c, "_text").is_some_and(|s| !s.trim().is_empty())
    });
    if text_like {
        let mut parts = Vec::new();
        for child in children {
            if let Some(text) = render_text_node(child) {
                parts.push(text);
            } else if let Some(code) = binding_code(child, "_text") {
                let trimmed = code.trim();
                if trimmed == "props.children" {
                    parts.push("<ng-content></ng-content>".to_string());
                } else {
                    parts.push(format!("{{{{{}}}}}", template_code(trimmed, ctx.outputs)));
                }
            }
        }
        return vec![format!(
            "{prec}<ng-container *ngFor=\"{spec}\">{}</ng-container>",
            parts.join(" ")
        )];
    }
    let mut inner = Vec::new();
    for child in children {
        inner.extend(render_node(child, ctx, indent + 2));
    }
    let mut lines = vec![format!("{prec}<ng-container *ngFor=\"{spec}\">")];
    lines.extend(inner);
    lines.push(format!("{prec}</ng-container>"));
    lines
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


fn css_class_name(node: &Value) -> String {
    properties(node)
        .and_then(|p| p.get("class"))
        .and_then(Value::as_str)
        .unwrap_or_else(|| node_name(node))
        .to_string()
}

fn css_declarations(code: &str) -> String {
    let start = code.find('{').map(|i| i + 1).unwrap_or(0);
    let end = code.rfind('}').unwrap_or(code.len());
    let body = if end > start { &code[start..end] } else { code };
    let mut lines = Vec::new();
    for raw in body.lines() {
        let line = raw.trim().trim_end_matches(',');
        if line.is_empty() {
            continue;
        }
        if let Some((key, value)) = line.split_once(':') {
            let key = key.trim();
            let key = key
                .chars()
                .enumerate()
                .fold(String::new(), |mut acc, (i, c)| {
                    if c.is_ascii_uppercase() {
                        if i > 0 {
                            acc.push('-');
                        }
                        acc.push(c.to_ascii_lowercase());
                    } else {
                        acc.push(c);
                    }
                    acc
                });
            let value = value.trim().trim_matches('\'').trim_matches('"');
            lines.push(format!("{key}: {value};"));
        }
    }
    lines.join("\n")
}

fn register_css(node: &Value, ctx: &Ctx) -> Option<String> {
    let code = binding_code(node, "css")?;
    let class = css_class_name(node);
    let decls = css_declarations(code);
    let block = format!(".{class} {{\n{}\n}}", decls
        .lines()
        .map(|l| format!("  {l}"))
        .collect::<Vec<_>>()
        .join("\n"));
    let mut blocks = ctx.css_blocks.borrow_mut();
    if !blocks.iter().any(|(name, _)| name == &class) {
        blocks.push((class.clone(), block));
    }
    Some(class)
}

fn render_attrs(node: &Value, ctx: &Ctx) -> Vec<String> {
    let mut attrs: Vec<String> = Vec::new();
    if let Some(class) = register_css(node, ctx) {
        let has_class = properties(node).is_some_and(|p| p.contains_key("class"));
        if !has_class {
            attrs.push(format!("class=\"{class}\""));
        }
    }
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
    if let Some(b) = bindings(node) {
        for (key, val) in b {
            if matches!(key.as_str(), "_text" | "css" | "when" | "each" | "key") {
                continue;
            }
            if val.get("type").and_then(Value::as_str) == Some("spread") {
                continue;
            }
            let code = val.get("code").and_then(Value::as_str).unwrap_or("");
            if code.is_empty() {
                continue;
            }
            if is_event_key(key) {
                let event_name = key[2..].to_lowercase();
                let mut transformed = template_code(code, ctx.outputs);
                transformed = replace_event_arg(&transformed);
                attrs.push(format!("({event_name})=\"{transformed}\""));
            } else {
                let transformed = template_code(code, ctx.outputs);
                attrs.push(format!("[attr.{key}]=\"{transformed}\""));
            }
        }
    }
    attrs
}

fn replace_event_arg(code: &str) -> String {
    let chars: Vec<char> = code.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < chars.len() {
        if is_ident_start(chars[i])
            && (i == 0 || !is_ident_char(chars[i - 1]))
            && chars[i..].starts_with(&['e', 'v', 'e', 'n', 't'])
            && (i + 5 >= chars.len() || !is_ident_char(chars[i + 5]))
        {
            out.push_str("$event");
            i += 5;
        } else {
            out.push(chars[i]);
            i += 1;
        }
    }
    out
}


fn render_ng_if(cond: &str, children: &[Value], ctx: &Ctx, indent: usize) -> Vec<String> {
    let prec = " ".repeat(indent);
    if children.is_empty() {
        return vec![format!("{prec}<ng-container *ngIf=\"{cond}\"></ng-container>")];
    }
    let text_like = children.iter().all(|c| {
        render_text_node(c).is_some()
            || binding_code(c, "_text").is_some_and(|s| !s.trim().is_empty())
    });
    if text_like {
        let mut parts = Vec::new();
        for child in children {
            if let Some(text) = render_text_node(child) {
                parts.push(text);
            } else if let Some(code) = binding_code(child, "_text") {
                let trimmed = code.trim();
                if trimmed == "props.children" {
                    parts.push("<ng-content></ng-content>".to_string());
                } else {
                    parts.push(format!("{{{{{}}}}}", template_code(trimmed, ctx.outputs)));
                }
            }
        }
        return vec![format!(
            "{prec}<ng-container *ngIf=\"{cond}\">{}</ng-container>",
            parts.join(" ")
        )];
    }
    let mut inner = Vec::new();
    for child in children {
        inner.extend(render_node(child, ctx, indent + 2));
    }
    let mut lines = vec![format!("{prec}<ng-container *ngIf=\"{cond}\">")];
    lines.extend(inner);
    lines.push(format!("{prec}</ng-container>"));
    lines
}

fn render_node(node: &Value, ctx: &Ctx, indent: usize) -> Vec<String> {
    let prec = " ".repeat(indent);
    if let Some(text) = render_text_node(node) {
        return vec![format!("{prec}{text}")];
    }
    if let Some(code) = binding_code(node, "_text") {
        let trimmed = code.trim();
        if trimmed == "props.children" {
            return vec![format!("{prec}<ng-content></ng-content>")];
        }
        if trimmed.is_empty() {
            return Vec::new();
        }
        return vec![format!("{prec}{{{{{}}}}}", template_code(trimmed, ctx.outputs))];
    }
    let name = node_name(node);
    if name == "Show" {
        let when = template_code(binding_code(node, "when").unwrap_or(""), ctx.outputs);
        let mut lines = render_ng_if(&when, node_children(node), ctx, indent);
        if let Some(alt) = node.get("meta").and_then(|m| m.get("else")) {
            let alt_children = if properties(alt).and_then(|p| p.get("_text")).is_some()
                || binding_code(alt, "_text").is_some()
            {
                std::slice::from_ref(alt)
            } else {
                node_children(alt)
            };
            let cond = format!("!({when})");
            lines.extend(render_ng_if(&cond, alt_children, ctx, indent));
        }
        return lines;
    }
    if name == "For" {
        return render_ng_for(node, ctx, indent);
    }
    if name == "Slot" {
        let slot_name = properties(node)
            .and_then(|p| p.get("name"))
            .and_then(Value::as_str);
        let select = slot_name.map(|n| format!(" select=\"[{n}]\"")).unwrap_or_default();
        let children = node_children(node);
        if children.is_empty() {
            return vec![format!("{prec}<ng-content{select}></ng-content>")];
        }
        let mut inner: Vec<String> = Vec::new();
        for child in children {
            inner.extend(render_node(child, ctx, 0));
        }
        let body = inner.iter().map(|l| l.trim()).collect::<Vec<_>>().join(" ");
        return vec![format!("{prec}<ng-content{select}>{body}</ng-content>")];
    }
    let attrs = render_attrs(node, ctx);
    let attr_join = if attrs.is_empty() {
        String::new()
    } else {
        format!(" {}", attrs.join(" "))
    };
    let children = node_children(node);
    if children.is_empty() {
        if matches!(name, "input" | "img" | "br" | "hr" | "meta" | "link") {
            return vec![format!("{prec}<{name}{attr_join} />")];
        }
        return vec![format!("{prec}<{name}{attr_join}></{name}>")];
    }
    let text_like = children.iter().all(|c| {
        render_text_node(c).is_some()
            || binding_code(c, "_text").is_some_and(|s| !s.trim().is_empty())
    });
    if text_like {
        let mut parts = Vec::new();
        for child in children {
            if let Some(text) = render_text_node(child) {
                parts.push(text);
            } else if let Some(code) = binding_code(child, "_text") {
                let trimmed = code.trim();
                if trimmed == "props.children" {
                    parts.push("<ng-content></ng-content>".to_string());
                } else {
                    parts.push(format!("{{{{{}}}}}", template_code(trimmed, ctx.outputs)));
                }
            }
        }
        return vec![format!("{prec}<{name}{attr_join}>{}</{name}>", parts.join(" "))];
    }
    let mut lines = vec![format!("{prec}<{name}{attr_join}>")];
    for child in children {
        lines.extend(render_node(child, ctx, indent + 2));
    }
    lines.push(format!("{prec}</{name}>"));
    lines
}

fn render_user_imports(component: &Value, modern: bool) -> Vec<String> {
    let mut lines = Vec::new();
    let Some(imports) = component.get("imports").and_then(Value::as_array) else {
        return lines;
    };
    for import in imports {
        if let Some(line) = super::render_extra_import(import, "angular", modern) {
            lines.push(line);
            continue;
        }
        let raw_path = import.get("path").and_then(Value::as_str).unwrap_or("");
        let path = super::rewrite_import_path(raw_path, "angular", modern);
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

fn default_props_lines(component: &Value) -> Vec<String> {
    let Some(defaults) = component.get("defaultProps").and_then(Value::as_object) else {
        return Vec::new();
    };
    if defaults.is_empty() {
        return Vec::new();
    }
    let mut entries = Vec::new();
    for (key, val) in defaults {
        let code = val.get("code").and_then(Value::as_str).unwrap_or("undefined");
        entries.push(format!("{key}: {}", normalize_quotes(code)));
    }
    let inline = format!("const defaultProps: any = {{ {} }};", entries.join(", "));
    if inline.len() <= 80 {
        vec![inline]
    } else {
        let mut lines = vec!["const defaultProps: any = {".to_string()];
        for entry in entries {
            lines.push(format!("  {entry},"));
        }
        lines.push("};".to_string());
        lines
    }
}


fn transform_hook_lines(code: &str) -> Vec<String> {
    let normalized = class_code(code);
    let lines: Vec<&str> = normalized.lines().collect();
    let mut out = Vec::new();
    for raw in lines {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            continue;
        }
        let mut transformed = trimmed.to_string();
        if !transformed.ends_with(';')
            && !transformed.ends_with('{')
            && !transformed.ends_with('}')
        {
            transformed.push(';');
        }
        out.push(transformed);
    }
    out
}

fn hook_entries<'a>(component: &'a Value, key: &str) -> Vec<&'a Value> {
    let Some(v) = component
        .get("hooks")
        .and_then(Value::as_object)
        .and_then(|h| h.get(key))
    else {
        return Vec::new();
    };
    match v {
        Value::Array(a) => a.iter().collect(),
        Value::Object(_) => vec![v],
        _ => Vec::new(),
    }
}

fn hook_methods(component: &Value) -> Vec<Vec<String>> {
    let mut methods = Vec::new();
    let on_mount = hook_entries(component, "onMount");
    if !on_mount.is_empty() {
        let mut lines = vec!["  ngOnInit() {".to_string()];
        lines.push("    if (typeof window !== \"undefined\") {".to_string());
        for hook in on_mount {
            let code = hook.get("code").and_then(Value::as_str).unwrap_or("");
            for line in transform_hook_lines(code) {
                lines.push(format!("      {line}"));
            }
        }
        lines.push("    }".to_string());
        lines.push("  }".to_string());
        methods.push(lines);
    }
    let on_unmount = hook_entries(component, "onUnMount");
    if !on_unmount.is_empty() {
        let mut lines = vec!["  ngOnDestroy() {".to_string()];
        for hook in on_unmount {
            let code = hook.get("code").and_then(Value::as_str).unwrap_or("");
            for line in transform_hook_lines(code) {
                lines.push(format!("    {line}"));
            }
        }
        lines.push("  }".to_string());
        methods.push(lines);
    }
    let on_update = hook_entries(component, "onUpdate");
    if !on_update.is_empty() {
        let mut lines = vec!["  ngOnChanges(changes) {".to_string()];
        lines.push("    if (typeof window !== \"undefined\") {".to_string());
        for hook in on_update {
            let code = hook.get("code").and_then(Value::as_str).unwrap_or("");
            for line in transform_hook_lines(code) {
                lines.push(format!("      {line}"));
            }
        }
        lines.push("    }".to_string());
        lines.push("  }".to_string());
        methods.push(lines);
    }
    methods
}

pub fn generate(
    component: &Value,
    _path: &str,
    options: super::Options,
) -> Result<String, String> {
    let (inputs, outputs) = collect_props(component);
    let ctx = Ctx {
        inputs: &inputs,
        outputs: &outputs,
        trackby_idx: RefCell::new(0),
        trackby_methods: RefCell::new(Vec::new()),
        css_blocks: RefCell::new(Vec::new()),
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

    let defaults = default_props_lines(component);
    let default_map = component
        .get("defaultProps")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();

    let mut angular_imports: Vec<&str> = Vec::new();
    if !outputs.is_empty() {
        angular_imports.push("Output");
        angular_imports.push("EventEmitter");
    }
    angular_imports.push("Component");
    if !inputs.is_empty() {
        angular_imports.push("Input");
    }

    let mut out = String::new();
    out.push_str("import { NgModule } from \"@angular/core\";\n");
    out.push_str("import { CommonModule } from \"@angular/common\";\n\n");
    out.push_str(&format!(
        "import {{ {} }} from \"@angular/core\";\n",
        angular_imports.join(", ")
    ));
    let user_imports = render_user_imports(component, options.modern);
    if !user_imports.is_empty() {
        out.push('\n');
        for line in user_imports {
            out.push_str(&line);
            out.push('\n');
        }
    }
    if !defaults.is_empty() {
        out.push('\n');
        for line in defaults {
            out.push_str(&line);
            out.push('\n');
        }
    }
    out.push('\n');
    out.push_str("@Component({\n");
    out.push_str(&format!("  selector: \"{selector}\",\n"));
    out.push_str(&format!("  template: {template},\n"));
    out.push_str("  styles: [\n");
    out.push_str("    `\n");
    out.push_str("      :host {\n");
    out.push_str("        display: contents;\n");
    out.push_str("      }\n");
    for (_, block) in ctx.css_blocks.borrow().iter() {
        for line in block.lines() {
            out.push_str("      ");
            out.push_str(line);
            out.push('\n');
        }
    }
    out.push_str("    `,\n");
    out.push_str("  ],\n");
    out.push_str("})\n");
    out.push_str(&format!("export default class {name} {{\n"));
    if let Some(get) = component
        .get("context")
        .and_then(|c| c.get("get"))
        .and_then(Value::as_object)
    {
        if !get.is_empty() {
            let params = get
                .iter()
                .map(|(var, info)| {
                    let ty = info
                        .get("name")
                        .and_then(Value::as_str)
                        .unwrap_or("any");
                    format!("public {var}: {}", normalize_quotes(ty))
                })
                .collect::<Vec<_>>()
                .join(", ");
            out.push_str(&format!("  constructor({params}) {{}}\n"));
        }
    }
    for input in &inputs {
        if default_map.contains_key(input) {
            out.push_str(&format!(
                "  @Input() {input} = defaultProps[\"{input}\"];\n"
            ));
        } else {
            out.push_str(&format!("  @Input() {input};\n"));
        }
    }
    for output in &outputs {
        out.push_str(&format!(
            "  @Output() {output} = new EventEmitter<any>();\n"
        ));
    }
    for line in state_lines(component) {
        out.push_str(&line);
        out.push('\n');
    }
    for method in ctx.trackby_methods.borrow().iter() {
        out.push_str(method);
        out.push('\n');
    }
    for method in hook_methods(component) {
        for line in method {
            out.push_str(&line);
            out.push('\n');
        }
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
