//! IR → HTML. Reference: testdata/golden/<name>.html.txt
use serde_json::{Map, Value};
use std::collections::HashMap;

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
    bindings(node)?.get(key)?.get("code")?.as_str()
}

fn binding_value<'a>(node: &'a Value, key: &str) -> Option<&'a Value> {
    bindings(node)?.get(key)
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

fn dash_case(s: &str) -> String {
    let mut out = String::new();
    let mut prev_lower_or_digit = false;
    for c in s.chars() {
        if c.is_ascii_uppercase() {
            if prev_lower_or_digit {
                out.push('-');
            }
            out.push(c.to_ascii_lowercase());
            prev_lower_or_digit = false;
        } else if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
            prev_lower_or_digit = true;
        } else if c == '-' || c == '_' || c == ' ' {
            if !out.is_empty() && !out.ends_with('-') {
                out.push('-');
            }
            prev_lower_or_digit = false;
        }
    }
    out.trim_matches('-').to_string()
}

fn camel_case(s: &str) -> String {
    let mut out = String::new();
    let mut cap_next = false;
    for c in s.chars() {
        if c.is_ascii_alphanumeric() {
            if out.is_empty() {
                out.push(c.to_ascii_lowercase());
            } else if cap_next {
                out.push(c.to_ascii_uppercase());
                cap_next = false;
            } else {
                out.push(c);
            }
        } else {
            cap_next = true;
        }
    }
    out
}

fn normalize_name(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .collect();
    if cleaned.is_empty() || cleaned.chars().all(|c| c.is_ascii_digit() || c == '-') {
        let digits: String = cleaned.chars().filter(|c| c.is_ascii_digit()).collect();
        return if digits.is_empty() {
            String::new()
        } else {
            format!("css{digits}")
        };
    }
    let trimmed = cleaned.trim_start_matches(|c: char| c.is_ascii_digit() || c == '-');
    trimmed.to_string()
}

fn parse_css_object(code: &str) -> Vec<(String, String)> {
    let mut s = code.trim();
    if s.starts_with('{') && s.ends_with('}') {
        s = &s[1..s.len() - 1];
    }
    let mut parts = Vec::new();
    let mut depth = 0i32;
    let mut current = String::new();
    let mut quote: Option<char> = None;
    let mut escape = false;
    for c in s.chars() {
        if let Some(q) = quote {
            current.push(c);
            if escape {
                escape = false;
            } else if c == '\\' {
                escape = true;
            } else if c == q {
                quote = None;
            }
            continue;
        }
        match c {
            '\'' | '"' => {
                quote = Some(c);
                current.push(c);
            }
            '{' | '[' | '(' => {
                depth += 1;
                current.push(c);
            }
            '}' | ']' | ')' => {
                depth -= 1;
                current.push(c);
            }
            ',' if depth == 0 => {
                parts.push(current.trim().to_string());
                current.clear();
            }
            _ => current.push(c),
        }
    }
    if !current.trim().is_empty() {
        parts.push(current.trim().to_string());
    }
    let mut result = Vec::new();
    for part in parts {
        if let Some((k, v)) = part.split_once(':') {
            let key = k.trim().trim_matches(|c| c == '\'' || c == '"').to_string();
            let raw = v.trim();
            if raw.starts_with('{') || raw.starts_with('[') {
                continue;
            }
            let is_string = (raw.starts_with('\'') && raw.ends_with('\''))
                || (raw.starts_with('"') && raw.ends_with('"'));
            let value = if is_string && raw.len() >= 2 {
                raw[1..raw.len() - 1].to_string()
            } else {
                raw.to_string()
            };
            result.push((key, value));
        }
    }
    result
}

struct CssCollector {
    styles: Vec<(String, Vec<(String, String)>)>,
    counts: HashMap<String, usize>,
    hashes: HashMap<String, String>,
}

fn collect_css_node(node: &mut Value, ctx: &mut CssCollector) {
    let raw_name_owned = node_name(node).to_string();
    if let Some(obj) = node.as_object_mut() {
        let css_code = obj
            .get("bindings")
            .and_then(Value::as_object)
            .and_then(|b| b.get("css"))
            .and_then(|b| b.get("code"))
            .and_then(Value::as_str)
            .map(str::to_string);
        if let Some(code) = css_code {
            let parsed = parse_css_object(&code);
            let hash = format!("{parsed:?}");
            let raw_name = raw_name_owned.clone();
            let custom = obj
                .get("properties")
                .and_then(Value::as_object)
                .and_then(|p| p.get("$name"))
                .and_then(Value::as_str)
                .map(str::to_string);
            let base = if let Some(custom) = custom {
                dash_case(&normalize_name(&custom))
            } else if is_heading(&raw_name) {
                raw_name.clone()
            } else {
                let norm = normalize_name(&raw_name);
                let d = dash_case(if norm.is_empty() { "div" } else { &norm });
                if d.is_empty() { "div".to_string() } else { d }
            };
            let class_name = if ctx.hashes.get(&base) == Some(&hash) {
                base.clone()
            } else {
                if !ctx.hashes.contains_key(&base) {
                    ctx.hashes.insert(base.clone(), hash.clone());
                }
                let idx = *ctx.counts.get(&base).unwrap_or(&0) + 1;
                ctx.counts.insert(base.clone(), idx);
                if idx == 1 {
                    base.clone()
                } else {
                    format!("{base}-{idx}")
                }
            };
            let existing = obj
                .get("properties")
                .and_then(Value::as_object)
                .and_then(|p| p.get("class"))
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            let class_value = format!("{} {}", existing, class_name)
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ");
            if let Some(props) = obj.get_mut("properties").and_then(Value::as_object_mut) {
                props.insert("class".to_string(), Value::String(class_value));
            }
            if let Some(existing_style) = ctx.styles.iter_mut().find(|(c, _)| *c == class_name) {
                existing_style.1 = parsed;
            } else {
                ctx.styles.push((class_name, parsed));
            }
            if let Some(b) = obj.get_mut("bindings").and_then(Value::as_object_mut) {
                b.remove("css");
            }
        }
        if let Some(children) = obj.get_mut("children").and_then(Value::as_array_mut) {
            for child in children.iter_mut() {
                collect_css_node(child, ctx);
            }
        }
    }
}

fn css_namespace(component: &Value) -> Option<String> {
    let candidates = [
        component.get("cssNamespace"),
        component.get("meta").and_then(|m| m.get("cssNamespace")),
        component.get("meta").and_then(|m| m.get("css-namespace")),
    ];
    for value in candidates.into_iter().flatten() {
        if let Some(s) = value.as_str() {
            let trimmed = s.trim();
            if !trimmed.is_empty() {
                return Some(trimmed.to_string());
            }
        }
    }
    None
}

fn collect_css_node_modern(node: &mut Value, ctx: &mut CssCollector, namespace: Option<&str>) {
    let raw_name_owned = node_name(node).to_string();
    if let Some(obj) = node.as_object_mut() {
        let css_code = obj
            .get("bindings")
            .and_then(Value::as_object)
            .and_then(|b| b.get("css"))
            .and_then(|b| b.get("code"))
            .and_then(Value::as_str)
            .map(str::to_string);
        if let Some(code) = css_code {
            let parsed = parse_css_object(&code);
            let custom = obj
                .get("properties")
                .and_then(Value::as_object)
                .and_then(|p| p.get("$name"))
                .and_then(Value::as_str)
                .map(str::to_string);
            let base = if let Some(custom) = custom.as_deref() {
                dash_case(&normalize_name(custom))
            } else if is_heading(&raw_name_owned) {
                raw_name_owned.clone()
            } else {
                let norm = normalize_name(&raw_name_owned);
                let d = dash_case(if norm.is_empty() { "div" } else { &norm });
                if d.is_empty() { "div".to_string() } else { d }
            };
            let generated_class = if let Some(ns) = namespace {
                Some(format!("{base}-{ns}"))
            } else if custom.is_some() {
                Some(base.clone())
            } else {
                None
            };
            if let Some(generated_class) = generated_class {
                if !parsed.is_empty() {
                    let hash = format!("{parsed:?}");
                    let class_name = if ctx.hashes.get(&generated_class) == Some(&hash) {
                        generated_class.clone()
                    } else {
                        if !ctx.hashes.contains_key(&generated_class) {
                            ctx.hashes.insert(generated_class.clone(), hash.clone());
                        }
                        let idx = *ctx.counts.get(&generated_class).unwrap_or(&0) + 1;
                        ctx.counts.insert(generated_class.clone(), idx);
                        if idx == 1 {
                            generated_class.clone()
                        } else {
                            format!("{generated_class}-{idx}")
                        }
                    };
                    let existing = obj
                        .get("properties")
                        .and_then(Value::as_object)
                        .and_then(|p| p.get("class"))
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .to_string();
                    let class_value = format!("{} {}", existing, class_name)
                        .split_whitespace()
                        .collect::<Vec<_>>()
                        .join(" ");
                    if let Some(props) = obj.get_mut("properties").and_then(Value::as_object_mut) {
                        props.insert("class".to_string(), Value::String(class_value));
                    }
                    if let Some(existing_style) =
                        ctx.styles.iter_mut().find(|(c, _)| *c == class_name)
                    {
                        existing_style.1 = parsed;
                    } else {
                        ctx.styles.push((class_name, parsed));
                    }
                }
            } else if !parsed.is_empty() {
                let decls = parsed
                    .iter()
                    .map(|(k, v)| format!("{}: {};", style_key_to_css(k), v))
                    .collect::<Vec<_>>()
                    .join(" ");
                let existing = obj
                    .get("properties")
                    .and_then(Value::as_object)
                    .and_then(|p| p.get("style"))
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .trim()
                    .trim_end_matches(';')
                    .to_string();
                let combined = if existing.is_empty() {
                    decls
                } else {
                    format!("{existing}; {decls}")
                };
                if let Some(props) = obj.get_mut("properties").and_then(Value::as_object_mut) {
                    props.insert("style".to_string(), Value::String(combined));
                }
            }
            if let Some(b) = obj.get_mut("bindings").and_then(Value::as_object_mut) {
                b.remove("css");
            }
        }
        if let Some(children) = obj.get_mut("children").and_then(Value::as_array_mut) {
            for child in children.iter_mut() {
                collect_css_node_modern(child, ctx, namespace);
            }
        }
    }
}

fn is_heading(name: &str) -> bool {
    let bytes = name.as_bytes();
    bytes.len() == 2 && bytes[0] == b'h' && bytes[1].is_ascii_digit()
}

fn style_key_to_css(key: &str) -> String {
    if key.starts_with("--") {
        return key.to_string();
    }
    let d = dash_case(key);
    if key.chars().next().is_some_and(|c| c.is_ascii_uppercase()) {
        format!("-{d}")
    } else {
        d
    }
}

fn css_to_string(styles: &[(String, Vec<(String, String)>)]) -> String {
    let mut out = String::new();
    for (class, props) in styles {
        if !out.is_empty() {
            out.push('\n');
        }
        out.push_str(&format!(".{class} {{\n"));
        for (k, v) in props {
            out.push_str(&format!("  {}: {};\n", style_key_to_css(k), v));
        }
        out.push('}');
    }
    out
}

fn hook_array<'a>(component: &'a Value, key: &str) -> Vec<&'a Value> {
    component
        .get("hooks")
        .and_then(Value::as_object)
        .and_then(|h| h.get(key))
        .and_then(Value::as_array)
        .map(|a| a.iter().collect())
        .unwrap_or_default()
}

fn format_hook_code(code: &str, inject_updates: bool) -> String {
    let normalized = normalize_quotes(code);
    let mut out = Vec::new();
    for raw in normalized.lines() {
        let t = raw.trim();
        if t.is_empty() {
            continue;
        }
        let mut stmt = t.to_string();
        let ends_open_or_close = stmt.ends_with('{') || stmt.ends_with('}');
        if !stmt.ends_with(';') && !ends_open_or_close {
            stmt.push(';');
        }
        let inject = inject_updates && is_state_assignment(stmt.trim_end_matches(';'));
        out.push(stmt);
        if inject {
            out.push("update();".to_string());
        }
    }
    out.join("\n")
}

fn value_has_props(v: &Value) -> bool {
    match v {
        Value::String(s) => s.contains("props.") || s.contains("props ."),
        Value::Array(a) => a.iter().any(value_has_props),
        Value::Object(m) => m.values().any(value_has_props),
        _ => false,
    }
}

fn is_event_key(key: &str) -> bool {
    let b = key.as_bytes();
    b.len() > 2 && key.starts_with("on") && b[2].is_ascii_uppercase()
}

fn is_text_node(node: &Value) -> bool {
    properties(node)
        .and_then(|p| p.get("_text"))
        .is_some_and(Value::is_string)
        || bindings(node).and_then(|b| b.get("_text")).is_some()
}

fn is_children_node(node: &Value) -> bool {
    let code = binding_code(node, "_text")
        .or_else(|| {
            properties(node)
                .and_then(|p| p.get("__text"))
                .and_then(Value::as_str)
        })
        .unwrap_or("");
    let compact: String = code.chars().filter(|c| !c.is_whitespace()).collect();
    compact == "props.children" || compact == "children" || compact == "children()"
}

struct RenderOpts {
    modern: bool,
    names: HashMap<String, usize>,
    changes: Vec<(String, String)>,
    js: Vec<String>,
    has_show: bool,
    has_text: bool,
    has_loop: bool,
}

impl RenderOpts {
    fn new(modern: bool) -> Self {
        Self {
            modern,
            names: HashMap::new(),
            changes: Vec::new(),
            js: Vec::new(),
            has_show: false,
            has_text: false,
            has_loop: false,
        }
    }

    fn binding_attr(&self) -> &'static str {
        if self.modern { "data-bind" } else { "data-el" }
    }

    fn add_change(&mut self, id: &str, code: &str) {
        if let Some(entry) = self.changes.iter_mut().find(|(k, _)| k == id) {
            if !entry.1.is_empty() {
                entry.1.push('\n');
            }
            entry.1.push_str(code);
        } else {
            self.changes.push((id.to_string(), code.to_string()));
        }
    }

    fn get_id(&mut self, node: &Value) -> String {
        let raw = node_name(node);
        let custom = properties(node)
            .and_then(|p| p.get("$name"))
            .and_then(Value::as_str);
        let name = if let Some(custom) = custom {
            dash_case(custom)
        } else if is_heading(raw) {
            raw.to_string()
        } else {
            let d = dash_case(raw);
            if d.is_empty() { "div".to_string() } else { d }
        };
        let num = *self.names.get(&name).unwrap_or(&0) + 1;
        self.names.insert(name.clone(), num);
        let suffix = if name != raw && num == 1 {
            String::new()
        } else {
            format!("-{num}")
        };
        format!("{name}{suffix}")
    }

    fn create_global_id(&mut self, name: &str) -> String {
        let num = *self.names.get(name).unwrap_or(&0) + 1;
        self.names.insert(name.to_string(), num);
        format!("{name}-{num}")
    }
}

fn contains_scope_var(code: &str, var: &str) -> bool {
    if var.is_empty() {
        return false;
    }
    let bytes = code.as_bytes();
    let vbytes = var.as_bytes();
    let mut i = 0;
    while i + vbytes.len() <= bytes.len() {
        if &bytes[i..i + vbytes.len()] == vbytes {
            let before_ok = if i == 0 {
                true
            } else {
                let b = bytes[i - 1] as char;
                !b.is_ascii_alphanumeric() && b != '_' && b != '$' && b != '.'
            };
            let after_idx = i + vbytes.len();
            let after_ok = if after_idx >= bytes.len() {
                true
            } else {
                let a = bytes[after_idx] as char;
                !a.is_ascii_alphanumeric() && a != '_' && a != '$'
            };
            if before_ok && after_ok {
                return true;
            }
        }
        i += 1;
    }
    false
}

fn scope_lines(scope_vars: &[String], code: &str, target: &str) -> String {
    let mut lines = Vec::new();
    for var in scope_vars {
        if contains_scope_var(code, var) {
            lines.push(format!("const {var} = getScope({target}, \"{var}\");"));
        }
    }
    lines.join("\n")
}

fn remove_surrounding_block(code: &str) -> String {
    let trimmed = code.trim();
    if trimmed.starts_with('{') && trimmed.ends_with('}') {
        let inner = &trimmed[1..trimmed.len() - 1];
        let t = inner.trim();
        if t.is_empty() || t.contains(':') && !t.contains(';') {
            return trimmed.to_string();
        }
        return inner.trim().to_string();
    }
    trimmed.to_string()
}

fn is_state_assignment(stmt: &str) -> bool {
    let t = stmt.trim();
    if !t.starts_with("state.") {
        return false;
    }
    let b = t.as_bytes();
    for (i, c) in t.char_indices() {
        if c == '=' {
            let prev = if i > 0 { b[i - 1] as char } else { ' ' };
            let next = if i + 1 < b.len() {
                b[i + 1] as char
            } else {
                ' '
            };
            if prev != '='
                && prev != '!'
                && prev != '<'
                && prev != '>'
                && next != '='
                && next != '>'
            {
                return true;
            }
        }
    }
    false
}

fn format_event_code(code: &str) -> String {
    let inner = remove_surrounding_block(code);
    let mut statements = Vec::new();
    let mut cur = String::new();
    let mut quote: Option<char> = None;
    let mut depth = 0i32;
    for c in inner.chars() {
        if let Some(q) = quote {
            cur.push(c);
            if c == q {
                quote = None;
            }
            continue;
        }
        match c {
            '\'' | '"' => {
                quote = Some(c);
                cur.push(c);
            }
            '(' | '{' | '[' => {
                depth += 1;
                cur.push(c);
            }
            ')' | '}' | ']' => {
                depth -= 1;
                cur.push(c);
            }
            ';' if depth == 0 => {
                let t = cur.trim();
                if !t.is_empty() {
                    statements.push(t.to_string());
                }
                cur.clear();
            }
            _ => cur.push(c),
        }
    }
    let t = cur.trim();
    if !t.is_empty() {
        statements.push(t.to_string());
    }
    let mut lines = Vec::new();
    for stmt in statements {
        let s = stmt.trim().trim_end_matches(';').to_string();
        if is_state_assignment(&s) {
            lines.push(format!("{s};"));
            lines.push("update();".to_string());
        } else {
            lines.push(format!("{s};"));
        }
    }
    lines.join("\n")
}

fn format_prop_value(value: &str) -> String {
    value.replace('"', "&quot;").replace('\n', "\\n")
}

fn html_attr_string(node: &Value, extra: &[(String, String)]) -> String {
    let mut out = String::new();
    if let Some(props) = properties(node) {
        for (key, value) in props {
            if key == "innerHTML" || key.starts_with('$') || key == "_text" {
                continue;
            }
            let val = match value {
                Value::String(s) => s.clone(),
                other => other.to_string(),
            };
            out.push_str(&format!(" {}=\"{}\"", key, format_prop_value(&val)));
        }
    }
    for (key, val) in extra {
        out.push_str(&format!(" {}=\"{}\"", key, format_prop_value(val)));
    }
    out
}

fn is_self_closing(name: &str) -> bool {
    matches!(
        name,
        "area"
            | "base"
            | "br"
            | "col"
            | "embed"
            | "hr"
            | "img"
            | "input"
            | "link"
            | "meta"
            | "param"
            | "source"
            | "track"
            | "wbr"
    )
}

fn render_children(
    children: &[Value],
    opts: &mut RenderOpts,
    scope_vars: &[String],
    indent: usize,
) -> Vec<String> {
    let mut lines = Vec::new();
    for (idx, child) in children.iter().enumerate() {
        if idx > 0 && node_name(child) == "For" {
            lines.push(String::new());
        }
        lines.extend(render_node(child, opts, scope_vars, indent));
    }
    lines
}

fn render_node(
    node: &Value,
    opts: &mut RenderOpts,
    scope_vars: &[String],
    indent: usize,
) -> Vec<String> {
    let prec = " ".repeat(indent);
    let name = node_name(node).to_string();
    if name == "Fragment" {
        return render_children(node_children(node), opts, scope_vars, indent);
    }
    if name == "Slot" {
        let slot_name = properties(node)
            .and_then(|p| p.get("name"))
            .and_then(Value::as_str)
            .map(str::to_string)
            .or_else(|| binding_code(node, "name").map(str::to_string));
        let inner: String = node_children(node)
            .iter()
            .map(|child| render_node(child, opts, scope_vars, 0).join(""))
            .collect();
        return match slot_name {
            Some(name) => vec![format!("{prec}<slot name=\"{name}\">{inner}</slot>")],
            None => vec![format!("{prec}<slot>{inner}</slot>")],
        };
    }

    let has_data = bindings(node).is_some_and(|b| !b.is_empty());
    let mut extra_attrs: Vec<(String, String)> = Vec::new();
    let mut el_id = String::new();
    if has_data {
        el_id = opts.get_id(node);
        extra_attrs.push((opts.binding_attr().to_string(), el_id.clone()));
    }
    let has_dom_state =
        name.contains("input") || name.contains("textarea") || name.contains("select");
    if has_dom_state {
        let gid = opts.create_global_id(&name);
        extra_attrs.push(("data-dom-state".to_string(), gid));
    }

    if is_children_node(node) {
        return vec![format!("{prec}<slot></slot>")];
    }
    if let Some(text) = properties(node)
        .and_then(|p| p.get("_text"))
        .and_then(Value::as_str)
        && !text.is_empty()
    {
        return vec![format!("{prec}{text}")];
    }
    if let Some(code) = binding_code(node, "_text")
        && !code.is_empty()
    {
        opts.has_text = true;
        let js_code = normalize_quotes(code);
        let mut parts = Vec::new();
        let sc = scope_lines(scope_vars, &js_code, "el");
        if !sc.is_empty() {
            parts.push(sc);
        }
        parts.push(format!("renderTextNode(el, {js_code});"));
        opts.add_change(&el_id, &parts.join("\n"));
        let attr = opts.binding_attr();
        if opts.modern {
            return vec![format!("{prec}<template {attr}=\"{el_id}\"></template>")];
        }
        let one_line = format!("{prec}<template {attr}=\"{el_id}\"><!-- {code} --></template>");
        if one_line.chars().count() <= 80 {
            return vec![one_line];
        }
        return vec![
            format!("{prec}<template {attr}=\"{el_id}\">"),
            format!("{prec}  <!-- {code} -->"),
            format!("{prec}</template>"),
        ];
    }

    if name == "For" {
        opts.has_loop = true;
        let scope = node.get("scope");
        let mut args = Vec::new();
        if let Some(f) = scope.and_then(|s| s.get("forName")).and_then(Value::as_str) {
            args.push(f.to_string());
        } else {
            args.push("item".to_string());
        }
        if let Some(idx) = scope
            .and_then(|s| s.get("indexName"))
            .and_then(Value::as_str)
        {
            args.push(idx.to_string());
        }
        if let Some(col) = scope
            .and_then(|s| s.get("collectionName"))
            .and_then(Value::as_str)
        {
            args.push(col.to_string());
        }
        let each = binding_code(node, "each").unwrap_or("");
        let each_formatted =
            if 8 + "let array = ".len() + each.chars().count() + 1 > 80 && each.ends_with(')') {
                format!("{} )", &each[..each.len() - 1])
            } else {
                each.to_string()
            };
        let mut new_scope = scope_vars.to_vec();
        new_scope.extend(args.iter().cloned());
        let mut code_parts = Vec::new();
        code_parts.push(format!("let array = {each_formatted};"));
        let args_str = args
            .iter()
            .map(|a| format!("\"{a}\""))
            .collect::<Vec<_>>()
            .join(", ");
        code_parts.push(format!("renderLoop(el, array, {args_str});"));
        opts.add_change(&el_id, &code_parts.join("\n"));
        let attr = opts.binding_attr();
        let mut lines = vec![format!("{prec}<template {attr}=\"{el_id}\">")];
        lines.extend(render_children(
            node_children(node),
            opts,
            &new_scope,
            indent + 2,
        ));
        lines.push(format!("{prec}</template>"));
        return lines;
    }

    if name == "Show" {
        opts.has_show = true;
        let when = binding_code(node, "when")
            .unwrap_or("")
            .trim_end_matches(';');
        let mut code_parts = Vec::new();
        let sc = scope_lines(scope_vars, when, "el");
        if !sc.is_empty() {
            code_parts.push(sc);
        }
        code_parts.push(format!("const whenCondition = {when};"));
        code_parts.push("if (whenCondition) {".to_string());
        code_parts.push("showContent(el);".to_string());
        code_parts.push("}".to_string());
        opts.add_change(&el_id, &code_parts.join("\n"));
        let attr = opts.binding_attr();
        let show_children = node_children(node);
        if show_children.len() == 1
            && let Some(text) = properties(&show_children[0])
                .and_then(|p| p.get("_text"))
                .and_then(Value::as_str)
            && !text.trim().is_empty()
        {
            return vec![format!(
                "{prec}<template {attr}=\"{el_id}\">{}</template>",
                text.trim()
            )];
        }
        let mut lines = vec![format!("{prec}<template {attr}=\"{el_id}\">")];
        lines.extend(render_children(show_children, opts, scope_vars, indent + 2));
        lines.push(format!("{prec}</template>"));
        return lines;
    }

    // normal element
    let mut keys: Vec<String> = bindings(node)
        .map(|b| b.keys().cloned().collect())
        .unwrap_or_default();
    // Non-event bindings first (e.g. value before onChange), then events.
    keys.sort_by_key(|k| is_event_key(k) as u8);

    for key in keys {
        if key == "css" || key == "_text" {
            continue;
        }
        let binding = match binding_value(node, &key) {
            Some(b) => b,
            None => continue,
        };
        let btype = binding
            .get("type")
            .and_then(Value::as_str)
            .unwrap_or("single");
        if btype == "spread" {
            continue;
        }
        let use_value = binding.get("code").and_then(Value::as_str).unwrap_or("");
        if is_event_key(&key) {
            let event = key[2..].to_lowercase();
            let fn_name = camel_case(&format!("on-{el_id}-{event}"));
            let cus_args: Vec<String> = binding
                .get("arguments")
                .and_then(Value::as_array)
                .map(|a| {
                    a.iter()
                        .filter_map(Value::as_str)
                        .map(str::to_string)
                        .collect()
                })
                .filter(|a: &Vec<String>| !a.is_empty())
                .unwrap_or_else(|| vec!["event".to_string()]);
            let event_code = normalize_quotes(use_value);
            let code_content = format_event_code(&event_code);
            let mut handler_lines = Vec::new();
            handler_lines.push(format!(
                "// Event handler for '{}' event on {}",
                event, el_id
            ));
            handler_lines.push(format!("function {}({}) {{", fn_name, cus_args.join(", ")));
            let sc = scope_lines(scope_vars, &event_code, "event.currentTarget");
            if !sc.is_empty() {
                handler_lines.push(sc);
            }
            handler_lines.push(code_content);
            handler_lines.push("}".to_string());
            opts.js.push(handler_lines.join("\n"));
            opts.add_change(
                &el_id,
                &format!(
                    "el.removeEventListener(\"{}\", {});\nel.addEventListener(\"{}\", {});",
                    event, fn_name, event, fn_name
                ),
            );
        } else if key == "ref" {
            extra_attrs.push(("data-ref".to_string(), format!("undefined-{use_value}")));
        } else if key == "style" {
            let sc = scope_lines(scope_vars, use_value, "el");
            let code = if sc.is_empty() {
                format!("Object.assign(el.style, {use_value});")
            } else {
                format!("{sc}\nObject.assign(el.style, {use_value});")
            };
            opts.add_change(&el_id, &code);
        } else {
            let mut code_parts = Vec::new();
            let mut inject_scope = false;
            if scope_lines(scope_vars, use_value, "el").is_empty() {
                // no scope vars
            } else {
                inject_scope = true;
            }
            if inject_scope {
                code_parts.push(scope_lines(scope_vars, use_value, "el"));
            }
            if matches!(key.as_str(), "innerHTML" | "key" | "class" | "value") {
                code_parts.push(format!("el.{} = {};", camel_case(&key), use_value));
            } else {
                code_parts.push(format!("el.setAttribute(\"{}\", {});", key, use_value));
            }
            opts.add_change(&el_id, &code_parts.join("\n"));
        }
    }

    let attrs = html_attr_string(node, &extra_attrs);
    if is_self_closing(&name) {
        return vec![format!("{prec}<{}{} />", name, attrs)];
    }
    let children = node_children(node);
    if children.is_empty() {
        return vec![format!("{prec}<{}{}></{}>", name, attrs, name)];
    }
    // Render children and decide inline vs multiline.
    let mut child_blocks: Vec<Vec<String>> = Vec::new();
    for (idx, child) in children.iter().enumerate() {
        if idx > 0 && node_name(child) == "For" {
            child_blocks.push(vec![String::new()]);
        }
        child_blocks.push(render_node(child, opts, scope_vars, indent + 2));
    }
    let single_inline = children.len() == 1 && {
        let child = &children[0];
        let is_placeholder = binding_code(child, "_text").is_some() && !is_children_node(child);
        let is_text_static = properties(child)
            .and_then(|p| p.get("_text"))
            .and_then(Value::as_str)
            .is_some();
        let is_special = matches!(node_name(child), "For");
        let is_div_child = name == "div" && node_name(child) == "div" && !is_text_node(child);
        !is_placeholder
            && !is_special
            && !is_div_child
            && (is_text_static || child_blocks[0].len() == 1)
    };
    if single_inline {
        let child_line = child_blocks.into_iter().next().unwrap().join("");
        return vec![format!(
            "{prec}<{}{}>{}</{}>",
            name,
            attrs,
            child_line.trim(),
            name
        )];
    }
    let mut lines = vec![format!("{prec}<{}{}>", name, attrs)];
    for block in child_blocks {
        lines.extend(block);
    }
    lines.push(format!("{prec}</{}>", name));
    lines
}

fn emit_code_block(lines: &mut Vec<String>, code: &str, base: usize) {
    let mut depth: i32 = 0;
    let mut had_prev = false;
    for raw in code.lines() {
        let t = raw.trim();
        if t.is_empty() {
            continue;
        }
        if t.starts_with("el.removeEventListener") && had_prev {
            lines.push(String::new());
        }
        if t.starts_with('}') {
            depth -= 1;
        }
        let ind = (base as i32 + depth * 2).max(0) as usize;
        lines.push(format!("{}{}", " ".repeat(ind), t));
        if t.ends_with('{') {
            depth += 1;
        }
        had_prev = true;
    }
}

fn emit_handler(lines: &mut Vec<String>, block: &str) {
    let ls: Vec<&str> = block.lines().collect();
    if ls.len() < 2 {
        return;
    }
    lines.push(format!("    {}", ls[0].trim()));
    lines.push(format!("    {}", ls[1].trim()));
    if ls.len() > 3 {
        let body = ls[2..ls.len() - 1].join("\n");
        emit_code_block(lines, &body, 6);
    }
    lines.push(format!("    {}", ls[ls.len() - 1].trim()));
}

fn push_raw(lines: &mut Vec<String>, raw: &str) {
    for l in raw.lines() {
        lines.push(l.to_string());
    }
}

fn build_script(
    component: &Value,
    opts: &RenderOpts,
    props_used: bool,
    has_loop: bool,
    has_show: bool,
    has_text: bool,
) -> String {
    let on_mount = hook_array(component, "onMount");
    let on_update = hook_array(component, "onUpdate");
    let mut lines: Vec<String> = Vec::new();
    let state = component.get("state").and_then(Value::as_object);
    let mut state_parts = Vec::new();
    let mut special_state: Vec<(u8, String, String)> = Vec::new();
    let mut has_special_state = false;
    if let Some(state) = state {
        for (key, val) in state {
            let kind = val
                .get("type")
                .and_then(Value::as_str)
                .unwrap_or("property");
            let code = val.get("code").and_then(Value::as_str).unwrap_or("0");
            if matches!(kind, "getter" | "method" | "setter" | "function") {
                has_special_state = true;
                let rank = match kind {
                    "getter" => 1,
                    "method" | "setter" => 2,
                    _ => 3,
                };
                let formatted = if kind == "function" {
                    format!("const {key} = {};", normalize_quotes(code))
                } else {
                    format_hook_code(code, matches!(kind, "method" | "setter"))
                };
                special_state.push((rank, key.clone(), formatted));
            } else {
                state_parts.push(format!("{key}: {}", normalize_quotes(code)));
            }
        }
    }
    special_state.sort_by_key(|(rank, _, _)| *rank);
    let state_str = if state_parts.is_empty() && special_state.is_empty() {
        "{}".to_string()
    } else if !has_special_state {
        format!("{{ {} }}", state_parts.join(", "))
    } else {
        let mut body = String::from("{\n");
        for p in &state_parts {
            body.push_str(&format!("      {p},\n"));
        }
        for (_, _key, code) in &special_state {
            let mut depth = 0i32;
            for raw in code.lines() {
                let line = raw.trim();
                if line.is_empty() {
                    continue;
                }
                if line.starts_with('}') {
                    depth = (depth - 1).max(0);
                }
                let indent = " ".repeat(6 + depth as usize * 2);
                body.push_str(&format!("{indent}{line}\n"));
                if line.ends_with('{') {
                    depth += 1;
                }
            }
            let trimmed = body.trim_end_matches('\n').to_string();
            body = format!("{trimmed},\n");
        }
        body.push_str("    }");
        body
    };
    lines.push("<script>".to_string());
    lines.push("  (() => {".to_string());
    lines.push(format!("    const state = {state_str};"));
    if props_used {
        lines.push("    let props = {};".to_string());
    } else {
        lines.push(String::new());
    }
    lines.push("    let context = null;".to_string());
    lines.push("    let nodesToDestroy = [];".to_string());
    lines.push("    let pendingUpdate = false;".to_string());
    lines.push(String::new());
    lines.push("    function destroyAnyNodes() {".to_string());
    lines.push("      // destroy current view template refs before rendering again".to_string());
    lines.push("      nodesToDestroy.forEach((el) => el.remove());".to_string());
    lines.push("      nodesToDestroy = [];".to_string());
    lines.push("    }".to_string());

    if !opts.changes.is_empty() {
        lines.push(String::new());
        lines.push("    // Function to update data bindings and loops".to_string());
        lines.push(
            "    // call update() when you mutate state and need the updates to reflect"
                .to_string(),
        );
        lines.push("    // in the dom".to_string());
        lines.push("    function update() {".to_string());
        lines.push("      if (pendingUpdate === true) {".to_string());
        lines.push("        return;".to_string());
        lines.push("      }".to_string());
        lines.push("      pendingUpdate = true;".to_string());
        if opts.modern {
            lines.push(String::new());
            lines.push("      destroyAnyNodes();".to_string());
        }
        for (id, code) in &opts.changes {
            lines.push(String::new());
            let attr = opts.binding_attr();
            lines.push(format!(
                "      document.querySelectorAll(\"[{attr}='{}']\").forEach((el) => {{",
                id
            ));
            emit_code_block(&mut lines, code, 8);
            lines.push("      });".to_string());
        }
        if !opts.modern {
            lines.push(String::new());
            lines.push("      destroyAnyNodes();".to_string());
        }
        for hook in &on_update {
            let code = hook.get("code").and_then(Value::as_str).unwrap_or("");
            let formatted = format_hook_code(code, true);
            if !formatted.is_empty() {
                lines.push(String::new());
                emit_code_block(&mut lines, &formatted, 6);
            }
        }
        lines.push(String::new());
        lines.push("      pendingUpdate = false;".to_string());
        lines.push("    }".to_string());
        for block in &opts.js {
            lines.push(String::new());
            emit_handler(&mut lines, block);
        }
        lines.push(String::new());
        lines.push("    // Update with initial state on first load".to_string());
        lines.push("    update();".to_string());
    } else if !opts.js.is_empty() {
        for block in &opts.js {
            lines.push(String::new());
            emit_handler(&mut lines, block);
        }
    }

    for hook in &on_mount {
        let code = hook.get("code").and_then(Value::as_str).unwrap_or("");
        let formatted = format_hook_code(code, false);
        if !formatted.is_empty() {
            lines.push(String::new());
            lines.push("    // onMount".to_string());
            emit_code_block(&mut lines, &formatted, 4);
        }
    }

    if has_show {
        lines.push(String::new());
        push_raw(
            &mut lines,
            r#"    function showContent(el) {
      // https://developer.mozilla.org/en-US/docs/Web/API/HTMLTemplateElement/content
      // grabs the content of a node that is between <template> tags
      // iterates through child nodes to register all content including text elements
      // attaches the content after the template

      const elementFragment = el.content.cloneNode(true);
      const children = Array.from(elementFragment.childNodes);
      children.forEach((child) => {
        if (el?.scope) {
          child.scope = el.scope;
        }
        if (el?.context) {
          child.context = el.context;
        }
        nodesToDestroy.push(child);
      });
      el.after(elementFragment);
    }"#,
        );
    }
    if has_text {
        lines.push(String::new());
        let mut helper = r#"    // Helper text DOM nodes
    function renderTextNode(el, text) {
      const textNode = document.createTextNode(text);
      if (el?.scope) {
        textNode.scope = el.scope;
      }
      if (el?.context) {
        child.context = el.context;
      }
      el.after(textNode);
      nodesToDestroy.push(el.nextSibling);
    }"#
        .to_string();
        if opts.modern {
            helper = helper.replace(
                "child.context = el.context;",
                "textNode.context = el.context;",
            );
        }
        push_raw(&mut lines, &helper);
    }
    if has_loop {
        lines.push(String::new());
        let mut helper = r#"    // Helper to render loops
    function renderLoop(template, array, itemName, itemIndex, collectionName) {
      const collection = [];
      for (let [index, value] of array.entries()) {
        const elementFragment = template.content.cloneNode(true);
        const children = Array.from(elementFragment.childNodes);
        const localScope = {};
        let scope = localScope;
        if (template?.scope) {
          const getParent = {
            get(target, prop, receiver) {
              if (prop in target) {
                return target[prop];
              }
              if (prop in template.scope) {
                return template.scope[prop];
              }
              return target[prop];
            },
          };
          scope = new Proxy(localScope, getParent);
        }
        children.forEach((child) => {
          if (itemName !== undefined) {
            scope[itemName] = value;
          }
          if (itemIndex !== undefined) {
            scope[itemIndex] = index;
          }
          if (collectionName !== undefined) {
            scope[collectionName] = array;
          }
          child.scope = scope;
          if (template.context) {
            child.context = template.context;
          }
          this.nodesToDestroy.push(child);
          collection.unshift(child);
        });
        collection.forEach((child) => template.after(child));
      }
    }

    function getScope(el, name) {
      do {
        let value = el?.scope?.[name];
        if (value !== undefined) {
          return value;
        }
      } while ((el = el.parentNode));
    }"#
        .to_string();
        if opts.modern {
            helper = helper.replace(
                "this.nodesToDestroy.push(child)",
                "nodesToDestroy.push(child)",
            );
            helper = helper.replace(
                "        collection.forEach((child) => template.after(child));\n      }\n    }",
                "      }\n      collection.forEach((child) => template.after(child));\n    }",
            );
        }
        push_raw(&mut lines, &helper);
    }
    lines.push("  })();".to_string());
    lines.push("</script>".to_string());
    lines.join("\n")
}

pub fn generate(component: &Value, _path: &str, options: super::Options) -> String {
    let props_used = value_has_props(component);
    let mut comp = component.clone();
    let mut css_ctx = CssCollector {
        styles: Vec::new(),
        counts: HashMap::new(),
        hashes: HashMap::new(),
    };
    if options.modern {
        let namespace = css_namespace(component);
        if let Some(children) = comp.get_mut("children").and_then(Value::as_array_mut) {
            for child in children.iter_mut() {
                collect_css_node_modern(child, &mut css_ctx, namespace.as_deref());
            }
        }
    } else if let Some(children) = comp.get_mut("children").and_then(Value::as_array_mut) {
        for child in children.iter_mut() {
            collect_css_node(child, &mut css_ctx);
        }
    }
    let css = css_to_string(&css_ctx.styles);

    let mut opts = RenderOpts::new(options.modern);
    let mut lines = Vec::new();
    if let Some(children) = comp.get("children").and_then(Value::as_array) {
        lines.extend(render_children(children, &mut opts, &[], 0));
    }
    let mut out = lines.join("\n");
    if !css.trim().is_empty() {
        let indented: String = css
            .lines()
            .map(|l| {
                if l.is_empty() {
                    String::new()
                } else {
                    format!("  {l}")
                }
            })
            .collect::<Vec<_>>()
            .join("\n");
        out.push_str(&format!("\n<style>\n{indented}\n</style>"));
    }

    let has_show = opts.has_show;
    let has_text = opts.has_text;
    let has_loop = opts.has_loop;
    let changes_exist = !opts.changes.is_empty();
    let js_exist = !opts.js.is_empty();
    let hooks_mount = component
        .get("hooks")
        .and_then(|h| h.get("onMount"))
        .and_then(Value::as_array)
        .is_some_and(|a| !a.is_empty());
    let hooks_update = component
        .get("hooks")
        .and_then(|h| h.get("onUpdate"))
        .and_then(Value::as_array)
        .is_some_and(|a| !a.is_empty());
    if changes_exist || js_exist || hooks_mount || hooks_update || has_loop {
        let script = build_script(&comp, &opts, props_used, has_loop, has_show, has_text);
        out.push('\n');
        out.push_str(&script);
    }
    out.push('\n');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn normalize(s: &str) -> String {
        s.lines()
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .map(|l| l.split_whitespace().collect::<Vec<_>>().join(" "))
            .collect::<Vec<_>>()
            .join("\n")
    }

    #[test]
    fn goldens() {
        for name in ["button", "counter", "form", "list", "repro", "slots"] {
            let ir_path = format!(
                "{}/../../testdata/golden/{}.ir.json",
                env!("CARGO_MANIFEST_DIR"),
                name
            );
            let golden_path = format!(
                "{}/../../testdata/golden/{}.html.txt",
                env!("CARGO_MANIFEST_DIR"),
                name
            );
            let ir: Value =
                serde_json::from_str(&std::fs::read_to_string(&ir_path).unwrap()).unwrap();
            let golden = std::fs::read_to_string(&golden_path).unwrap();
            let path = format!("testdata/components/{}.lite.tsx", name);
            let got = generate(&ir, &path, crate::codegen::Options::COMPAT);
            assert_eq!(
                normalize(&got),
                normalize(&golden),
                "html golden mismatch: {name}\n--- got ---\n{got}\n--- want ---\n{golden}"
            );
        }
    }
}
