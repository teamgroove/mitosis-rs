//! IR → Web Component (Custom Element).
//!
//! Compatibility mode reproduces the original generator (`customElement`/Web
//! Component). `custom_element` delegates to this file.
use serde_json::{Map, Value};
use std::collections::{HashMap, HashSet};

pub fn generate(component: &Value, _path: &str, options: super::Options) -> Result<String, String> {
    Ok(generate_impl(component, options.modern))
}

// ---------------------------------------------------------------------------
// IR-Helfer
// ---------------------------------------------------------------------------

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

// ---------------------------------------------------------------------------
// Text-/JS-Helfer
// ---------------------------------------------------------------------------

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

fn is_ident_start(c: char) -> bool {
    c.is_ascii_alphabetic() || c == '_' || c == '$'
}

fn is_ident_char(c: char) -> bool {
    is_ident_start(c) || c.is_ascii_digit()
}

fn rewrite_refs(code: &str, prefix: &str, context_vars: &[String]) -> String {
    let chars: Vec<char> = code.chars().collect();
    let mut out = String::new();
    let mut i = 0usize;
    let mut prev_sig: Option<char> = None;
    while i < chars.len() {
        let c = chars[i];
        if c == '\'' || c == '"' || c == '`' {
            let q = c;
            out.push(c);
            i += 1;
            while i < chars.len() {
                let d = chars[i];
                out.push(d);
                if d == '\\' && i + 1 < chars.len() {
                    i += 1;
                    out.push(chars[i]);
                } else if d == q {
                    i += 1;
                    break;
                }
                i += 1;
            }
            prev_sig = Some(q);
            continue;
        }
        if c == '/' && i + 1 < chars.len() && chars[i + 1] == '/' {
            while i < chars.len() {
                let d = chars[i];
                out.push(d);
                i += 1;
                if d == '\n' {
                    break;
                }
            }
            continue;
        }
        if c == '/' && i + 1 < chars.len() && chars[i + 1] == '*' {
            out.push(c);
            out.push(chars[i + 1]);
            i += 2;
            while i < chars.len() {
                let d = chars[i];
                out.push(d);
                i += 1;
                if d == '*' && i < chars.len() && chars[i] == '/' {
                    out.push('/');
                    i += 1;
                    break;
                }
            }
            continue;
        }
        if is_ident_start(c) {
            let start = i;
            while i < chars.len() && is_ident_char(chars[i]) {
                i += 1;
            }
            let ident: String = chars[start..i].iter().collect();
            let preceded_by_dot = prev_sig == Some('.');
            let should_rewrite = !preceded_by_dot
                && (ident == "props"
                    || ident == "state"
                    || context_vars.iter().any(|v| v == &ident));
            if should_rewrite {
                out.push_str(prefix);
                out.push('.');
                out.push_str(&ident);
            } else {
                out.push_str(&ident);
            }
            prev_sig = Some('a');
            continue;
        }
        if !c.is_whitespace() {
            prev_sig = Some(c);
        }
        out.push(c);
        i += 1;
    }
    out
}

fn split_line_statements(line: &str) -> Vec<String> {
    let mut res = Vec::new();
    let mut cur = String::new();
    let mut quote: Option<char> = None;
    let mut escape = false;
    let mut depth = 0i32;
    for c in line.chars() {
        if let Some(q) = quote {
            cur.push(c);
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
            '\'' | '"' | '`' => {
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
                    res.push(t.to_string());
                }
                cur.clear();
            }
            _ => cur.push(c),
        }
    }
    let t = cur.trim();
    if !t.is_empty() {
        res.push(t.to_string());
    }
    res
}

fn is_state_assignment(stmt: &str) -> bool {
    let t = stmt.trim();
    if !(t.starts_with("state.") || t.starts_with("this.state.") || t.starts_with("self.state.")) {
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

fn format_js_code(code: &str, base: usize, inject_update: bool, update_call: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut depth = 0i32;
    for raw in code.lines() {
        let line = raw.trim();
        if line.is_empty() {
            continue;
        }
        for stmt in split_line_statements(line) {
            let mut s = stmt.trim().to_string();
            if s.starts_with('}') {
                depth = (depth - 1).max(0);
            }
            let ends_open = s.ends_with('{');
            let ends_close = s.ends_with('}');
            let bare = s.trim_end_matches(';').trim().to_string();
            if !s.ends_with(';') && !ends_open && !ends_close {
                s.push(';');
            }
            let ind = (base as i32 + depth * 2).max(0) as usize;
            let prefix = " ".repeat(ind);
            out.push(format!("{prefix}{s}"));
            if inject_update && is_state_assignment(&bare) {
                out.push(format!("{prefix}{update_call}"));
            }
            if ends_open {
                depth += 1;
            }
        }
    }
    out
}

// ---------------------------------------------------------------------------
// CSS
// ---------------------------------------------------------------------------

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

// ---------------------------------------------------------------------------
// Props-Erkennung
// ---------------------------------------------------------------------------

fn scan_props_in_code(code: &str, out: &mut Vec<String>, seen: &mut HashSet<String>) {
    let bytes = code.as_bytes();
    let needle = b"props.";
    let mut i = 0usize;
    while i + needle.len() <= bytes.len() {
        if &bytes[i..i + needle.len()] == needle {
            let before_ok = if i == 0 {
                true
            } else {
                let b = bytes[i - 1] as char;
                !is_ident_char(b) && b != '.'
            };
            if before_ok {
                let start = i + needle.len();
                let mut end = start;
                while end < bytes.len() && is_ident_char(bytes[end] as char) {
                    end += 1;
                }
                if end > start {
                    let ident = &code[start..end];
                    if seen.insert(ident.to_string()) {
                        out.push(ident.to_string());
                    }
                    i = end;
                    continue;
                }
            }
        }
        i += 1;
    }
}

fn scan_props_in_value(v: &Value, out: &mut Vec<String>, seen: &mut HashSet<String>) {
    match v {
        Value::String(s) => scan_props_in_code(s, out, seen),
        Value::Array(a) => {
            for item in a {
                scan_props_in_value(item, out, seen);
            }
        }
        Value::Object(m) => {
            for (_k, val) in m {
                scan_props_in_value(val, out, seen);
            }
        }
        _ => {}
    }
}

fn scan_node_props(node: &Value, out: &mut Vec<String>, seen: &mut HashSet<String>) {
    if let Some(b) = bindings(node) {
        for val in b.values() {
            if let Some(code) = val.get("code").and_then(Value::as_str) {
                scan_props_in_code(code, out, seen);
            }
        }
    }
    for child in node_children(node) {
        scan_node_props(child, out, seen);
    }
}

fn collect_component_props(component: &Value) -> Vec<String> {
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    if let Some(children) = component.get("children").and_then(Value::as_array) {
        for child in children {
            scan_node_props(child, &mut out, &mut seen);
        }
    }
    if let Some(hooks) = component.get("hooks") {
        scan_props_in_value(hooks, &mut out, &mut seen);
    }
    if let Some(state) = component.get("state").and_then(Value::as_object) {
        for val in state.values() {
            if let Some(code) = val.get("code").and_then(Value::as_str) {
                scan_props_in_code(code, &mut out, &mut seen);
            }
        }
    }
    out
}

// ---------------------------------------------------------------------------
// State / Hooks
// ---------------------------------------------------------------------------

fn hook_array<'a>(component: &'a Value, key: &str) -> Vec<&'a Value> {
    component
        .get("hooks")
        .and_then(Value::as_object)
        .and_then(|h| h.get(key))
        .and_then(Value::as_array)
        .map(|a| a.iter().collect())
        .unwrap_or_default()
}

fn render_state(component: &Value, context_vars: &[String]) -> Vec<String> {
    let Some(state) = component.get("state").and_then(Value::as_object) else {
        return vec!["    this.state = {};".to_string()];
    };
    if state.is_empty() {
        return vec!["    this.state = {};".to_string()];
    }
    let mut normal: Vec<String> = Vec::new();
    let mut special: Vec<(u8, String)> = Vec::new();
    for (key, val) in state {
        let kind = val
            .get("type")
            .and_then(Value::as_str)
            .unwrap_or("property");
        let code = val.get("code").and_then(Value::as_str).unwrap_or("0");
        if matches!(kind, "getter" | "method" | "setter" | "function") {
            let rank = match kind {
                "getter" => 1,
                "method" | "setter" => 2,
                _ => 3,
            };
            let normalized = normalize_quotes(code);
            let rewritten = rewrite_refs(&normalized, "self", context_vars);
            let mut lines = format_js_code(&rewritten, 6, true, "self.update();");
            if let Some(last) = lines.last_mut() {
                last.push(',');
            }
            special.push((rank, lines.join("\n")));
        } else {
            normal.push(format!("{key}: {}", normalize_quotes(code)));
        }
    }
    if special.is_empty() {
        let body = normal.join(", ");
        return vec![format!("    this.state = {{ {body} }};")];
    }
    special.sort_by_key(|(rank, _)| *rank);
    let mut lines = vec!["    this.state = {".to_string()];
    for n in &normal {
        lines.push(format!("      {n},"));
    }
    for (_, block) in &special {
        for line in block.lines() {
            lines.push(line.to_string());
        }
    }
    lines.push("    };".to_string());
    lines
}

fn update_deps_array(component: &Value, prefix: &str, context_vars: &[String]) -> Vec<String> {
    let mut result = Vec::new();
    for hook in hook_array(component, "onUpdate") {
        let mut deps: Vec<String> = Vec::new();
        if let Some(arr) = hook.get("depsArray").and_then(Value::as_array) {
            for d in arr {
                if let Some(s) = d.as_str() {
                    let normalized = normalize_quotes(s);
                    deps.push(rewrite_refs(&normalized, prefix, context_vars));
                }
            }
        } else if let Some(s) = hook.get("deps").and_then(Value::as_str) {
            let normalized = normalize_quotes(s);
            let rewritten = rewrite_refs(&normalized, prefix, context_vars);
            deps.push(rewritten);
        }
        if deps.is_empty() {
            result.push("[]".to_string());
        } else {
            result.push(format!("[{}]", deps.join(", ")));
        }
    }
    result
}

fn format_hook_code(code: &str, prefix: &str, context_vars: &[String], base: usize) -> Vec<String> {
    let normalized = normalize_quotes(code);
    let rewritten = rewrite_refs(&normalized, prefix, context_vars);
    format_js_code(&rewritten, base, false, "")
}

// ---------------------------------------------------------------------------
// Template renderer (same rules as the HTML generator in compat mode)
// ---------------------------------------------------------------------------

struct Handler {
    comment: String,
    fn_name: String,
    args: Vec<String>,
    body: Vec<String>,
}

struct RenderOpts {
    /// In standard mode, child components are emitted as custom elements
    /// (`<Header>` would be a <header> element in HTML and never our component).
    modern: bool,
    names: HashMap<String, usize>,
    dom_names: HashMap<String, usize>,
    class_name: String,
    context_vars: Vec<String>,
    changes: Vec<(String, String)>,
    handlers: Vec<Handler>,
    has_show: bool,
    has_text: bool,
    has_loop: bool,
    has_input: bool,
}

impl RenderOpts {
    fn new(class_name: &str, context_vars: Vec<String>, modern: bool) -> Self {
        Self {
            modern,
            names: HashMap::new(),
            dom_names: HashMap::new(),
            class_name: class_name.to_string(),
            context_vars,
            changes: Vec::new(),
            handlers: Vec::new(),
            has_show: false,
            has_text: false,
            has_loop: false,
            has_input: false,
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

    fn create_dom_id(&mut self, name: &str) -> String {
        let num = *self.dom_names.get(name).unwrap_or(&0) + 1;
        self.dom_names.insert(name.to_string(), num);
        format!("{}-{}-{}", self.class_name, name, num)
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

fn scope_lines_web(scope_vars: &[String], code: &str, target: &str, prefix: &str) -> Vec<String> {
    let mut lines = Vec::new();
    for var in scope_vars {
        if contains_scope_var(code, var) {
            lines.push(format!(
                "const {var} = {prefix}.getScope({target}, \"{var}\");"
            ));
        }
    }
    lines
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
    let mut name = node_name(node).to_string();
    // Child components (capitalized first letter) become custom elements in standard mode.
    // A <Header> tag is a <header> element in HTML — never our component.
    if opts.modern && name.chars().next().is_some_and(|c| c.is_uppercase()) {
        let mut kebab = String::new();
        for (i, ch) in name.char_indices() {
            if ch.is_uppercase() && i > 0 {
                kebab.push('-');
            }
            kebab.extend(ch.to_lowercase());
        }
        name = format!("my-{kebab}");
    }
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
        opts.has_input = true;
        let gid = opts.create_dom_id(&name);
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
        let normalized = normalize_quotes(code);
        let js_code = rewrite_refs(&normalized, "this", &opts.context_vars);
        let mut parts = scope_lines_web(scope_vars, &js_code, "el", "this");
        parts.push(format!("this.renderTextNode(el, {js_code});"));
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
        let each_raw = binding_code(node, "each").unwrap_or("");
        let each_norm = normalize_quotes(each_raw);
        let each = rewrite_refs(&each_norm, "this", &opts.context_vars);
        let each_formatted =
            if 6 + "let array = ".len() + each.chars().count() + 1 > 80 && each.ends_with(')') {
                format!("{} )", &each[..each.len() - 1])
            } else {
                each.clone()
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
        code_parts.push(format!("this.renderLoop(el, array, {args_str});"));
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
        let when_raw = binding_code(node, "when").unwrap_or("");
        let when_norm = normalize_quotes(when_raw);
        let when = rewrite_refs(&when_norm, "this", &opts.context_vars)
            .trim_end_matches(';')
            .to_string();
        let mut code_parts = scope_lines_web(scope_vars, &when, "el", "this");
        code_parts.push(format!("const whenCondition = {when};"));
        code_parts.push("if (whenCondition) {".to_string());
        code_parts.push("this.showContent(el);".to_string());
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

    // Normales Element
    let mut keys: Vec<String> = bindings(node)
        .map(|b| b.keys().cloned().collect())
        .unwrap_or_default();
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
        let raw_code = binding.get("code").and_then(Value::as_str).unwrap_or("");
        if is_event_key(&key) {
            let event = key[2..].to_lowercase();
            let fn_name = camel_case(&format!("on-{el_id}-{event}"));
            let args: Vec<String> = binding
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
            let normalized = normalize_quotes(raw_code);
            let rewritten = rewrite_refs(&normalized, "this", &opts.context_vars);
            let body_code = remove_surrounding_block(&rewritten);
            let mut body: Vec<String> = Vec::new();
            for sc in scope_lines_web(scope_vars, &rewritten, "event.currentTarget", "this") {
                body.push(format!("      {sc}"));
            }
            body.extend(format_js_code(&body_code, 6, true, "this.update();"));
            let comment = format!("// Event handler for '{}' event on {}", event, el_id);
            opts.handlers.push(Handler {
                comment,
                fn_name: fn_name.clone(),
                args,
                body,
            });
            opts.add_change(
                &el_id,
                &format!(
                    "el.removeEventListener(\"{}\", this.{});\nel.addEventListener(\"{}\", this.{});",
                    event, fn_name, event, fn_name
                ),
            );
        } else if key == "ref" {
            extra_attrs.push(("data-ref".to_string(), format!("undefined-{raw_code}")));
        } else if key == "style" {
            let normalized = normalize_quotes(raw_code);
            let use_value = rewrite_refs(&normalized, "this", &opts.context_vars);
            let mut code_parts = scope_lines_web(scope_vars, &use_value, "el", "this");
            code_parts.push(format!("Object.assign(el.style, {use_value});"));
            opts.add_change(&el_id, &code_parts.join("\n"));
        } else {
            let normalized = normalize_quotes(raw_code);
            let use_value = rewrite_refs(&normalized, "this", &opts.context_vars);
            let mut code_parts = scope_lines_web(scope_vars, &use_value, "el", "this");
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
    let mut child_blocks: Vec<Vec<String>> = Vec::new();
    for (idx, child) in children.iter().enumerate() {
        if idx > 0 && node_name(child) == "For" {
            child_blocks.push(vec![" ".repeat(indent)]);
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
    for raw in code.lines() {
        let t = raw.trim();
        if t.is_empty() {
            continue;
        }
        if t.starts_with('}') {
            depth -= 1;
        }
        let ind = (base as i32 + depth * 2).max(0) as usize;
        lines.push(format!("{}{}", " ".repeat(ind), t));
        if t.ends_with('{') {
            depth += 1;
        }
    }
}

// ---------------------------------------------------------------------------
// Importe
// ---------------------------------------------------------------------------

fn render_imports(component: &Value) -> Vec<String> {
    let mut lines = Vec::new();
    let Some(imports) = component.get("imports").and_then(Value::as_array) else {
        return lines;
    };
    for import in imports {
        if import.get("kind").is_some() {
            continue;
        }
        let raw_path = import.get("path").and_then(Value::as_str).unwrap_or("");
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
            lines.push(format!("import * as {ns} from \"{raw_path}\";"));
        } else if !defaults.is_empty() {
            let default = defaults[0].clone();
            if named.is_empty() {
                lines.push(format!("import {default} from \"{raw_path}\";"));
            } else {
                lines.push(format!(
                    "import {default}, {{ {} }} from \"{raw_path}\";",
                    named.join(", ")
                ));
            }
        } else if !named.is_empty() {
            lines.push(format!(
                "import {{ {} }} from \"{raw_path}\";",
                named.join(", ")
            ));
        }
    }
    lines
}

// ---------------------------------------------------------------------------
// Hauptgenerator
// ---------------------------------------------------------------------------

const SHOW_CONTENT: &str = r#"  showContent(el) {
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
      this.nodesToDestroy.push(child);
    });
    el.after(elementFragment);
  }"#;

const GET_SCOPE: &str = r#"  // scope helper
  getScope(el, name) {
    do {
      let value = el?.scope?.[name];
      if (value !== undefined) {
        return value;
      }
    } while ((el = el.parentNode));
  }"#;

const RENDER_LOOP: &str = r#"  // Helper to render loops
  renderLoop(template, array, itemName, itemIndex, collectionName) {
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
          child.context = context;
        }
        this.nodesToDestroy.push(child);
        collection.unshift(child);
      });
    }
    collection.forEach((child) => template.after(child));
  }"#;

const RENDER_TEXT_NODE: &str = r#"  // Helper to render content
  renderTextNode(el, text) {
    const textNode = document.createTextNode(text);
    if (el?.scope) {
      textNode.scope = el.scope;
    }
    if (el?.context) {
      textNode.context = el.context;
    }
    el.after(textNode);
    this.nodesToDestroy.push(el.nextSibling);
  }"#;

const GET_CONTEXT: &str = r#"  // get Context Helper
  getContext(el, token) {
    do {
      let value;
      if (el?.context?.get) {
        value = el.context.get(token);
      } else if (el?.context?.[token]) {
        value = el.context[token];
      }
      if (value !== undefined) {
        return value;
      }
    } while ((el = el.parentNode));
  }"#;

const HYDRATE_HELPERS: &[&str] = &[
    r#"  getStateful(el) {
    const stateful = el.querySelectorAll("[data-dom-state]");
    return stateful ? Array.from(stateful) : [];
  }"#,
    r#"  prepareHydrate(stateful) {
    return stateful.map((el) => {
      return {
        id: el.dataset.domState,
        value: el.value,
        active: document.activeElement === el,
        selectionStart: el.selectionStart,
      };
    });
  }"#,
    r#"  hydrateDom(preValues, stateful) {
    return stateful.map((el, index) => {
      const prev = preValues.find((prev) => el.dataset.domState === prev.id);
      if (prev) {
        el.value = prev.value;
        if (prev.active) {
          el.focus();
          el.selectionStart = prev.selectionStart;
        }
      }
    });
  }"#,
];

fn push_raw_lines(lines: &mut Vec<String>, raw: &str) {
    for l in raw.lines() {
        lines.push(l.to_string());
    }
}

fn generate_impl(component: &Value, modern: bool) -> String {
    let class_name = component
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or("Component")
        .to_string();
    let tag = dash_case(&class_name);

    let context_vars: Vec<String> = component
        .get("context")
        .and_then(|c| c.get("get"))
        .and_then(Value::as_object)
        .map(|m| m.keys().cloned().collect())
        .unwrap_or_default();
    let context_entries: Vec<(String, String)> = component
        .get("context")
        .and_then(|c| c.get("get"))
        .and_then(Value::as_object)
        .map(|m| {
            m.iter()
                .map(|(k, v)| {
                    let name = v.get("name").and_then(Value::as_str).unwrap_or("undefined");
                    (k.clone(), normalize_quotes(name))
                })
                .collect()
        })
        .unwrap_or_default();
    let has_context = !context_entries.is_empty();

    let props = collect_component_props(component);
    let update_deps = update_deps_array(component, "this", &context_vars);

    let mut comp = component.clone();
    let mut css_ctx = CssCollector {
        styles: Vec::new(),
        counts: HashMap::new(),
        hashes: HashMap::new(),
    };
    if modern {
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

    let mut opts = RenderOpts::new(&class_name, context_vars.clone(), modern);
    let mut html_lines = Vec::new();
    if let Some(children) = comp.get("children").and_then(Value::as_array) {
        html_lines.extend(render_children(children, &mut opts, &[], 6));
    }
    let mut inner_html = html_lines.join("\n");
    if !css.trim().is_empty() {
        let indented: String = css
            .lines()
            .map(|l| {
                if l.is_empty() {
                    String::new()
                } else {
                    format!("        {l}")
                }
            })
            .collect::<Vec<_>>()
            .join("\n");
        inner_html.push_str(&format!("\n      <style>\n{indented}\n      </style>"));
    }

    let has_show = opts.has_show;
    let has_loop = opts.has_loop;
    let has_input = opts.has_input;
    let changes = opts.changes.clone();
    let binding_attr = opts.binding_attr();
    let handlers = opts.handlers;

    let mut lines: Vec<String> = Vec::new();

    let imports = render_imports(component);
    if !imports.is_empty() {
        lines.extend(imports);
        lines.push(String::new());
    }

    lines.push("/**".to_string());
    lines.push(" * Usage:".to_string());
    lines.push(" *".to_string());
    lines.push(format!(" *  <{tag}></{tag}>"));
    lines.push(" *".to_string());
    lines.push(" */".to_string());
    lines.push(format!("class {class_name} extends HTMLElement {{"));
    lines.push("  get _root() {".to_string());
    lines.push("    return this.shadowRoot || this;".to_string());
    lines.push("  }".to_string());
    lines.push(String::new());

    // constructor
    lines.push("  constructor() {".to_string());
    lines.push("    super();".to_string());
    lines.push("    const self = this;".to_string());
    lines.push(String::new());
    lines.extend(render_state(component, &context_vars));
    lines.push("    if (!this.props) {".to_string());
    lines.push("      this.props = {};".to_string());
    lines.push("    }".to_string());
    lines.push(String::new());
    if !props.is_empty() {
        let list = props
            .iter()
            .map(|p| format!("\"{p}\""))
            .collect::<Vec<_>>()
            .join(", ");
        lines.push(format!("    this.componentProps = [{list}];"));
        lines.push(String::new());
    }
    if !update_deps.is_empty() {
        lines.push(format!(
            "    this.updateDeps = [{}];",
            update_deps.join(", ")
        ));
        lines.push(String::new());
    }
    lines.push("    // used to keep track of all nodes created by show/for".to_string());
    lines.push("    this.nodesToDestroy = [];".to_string());
    lines.push("    // batch updates".to_string());
    lines.push("    this.pendingUpdate = false;".to_string());
    for handler in &handlers {
        lines.push(String::new());
        lines.push(format!("    {}", handler.comment));
        lines.push(format!(
            "    this.{} = ({}) => {{",
            handler.fn_name,
            handler.args.join(", ")
        ));
        lines.extend(handler.body.iter().cloned());
        lines.push("    };".to_string());
    }
    lines.push(String::new());
    lines.push("    if (undefined) {".to_string());
    lines.push("      this.attachShadow({ mode: \"open\" });".to_string());
    lines.push("    }".to_string());
    lines.push("  }".to_string());
    lines.push(String::new());

    // disconnectedCallback (onUnMount)
    if let Some(on_unmount) = component
        .get("hooks")
        .and_then(|h| h.get("onUnMount"))
        .and_then(Value::as_object)
        .filter(|o| !o.is_empty())
    {
        lines.push("  disconnectedCallback() {".to_string());
        lines.push("    // onUnMount".to_string());
        if let Some(code) = on_unmount.get("code").and_then(Value::as_str) {
            lines.extend(format_hook_code(code, "this", &context_vars, 4));
        }
        lines.push(
            "    this.destroyAnyNodes(); // clean up nodes when component is destroyed".to_string(),
        );
        lines.push("  }".to_string());
        lines.push(String::new());
    }

    lines.push("  destroyAnyNodes() {".to_string());
    lines.push("    // destroy current view template refs before rendering again".to_string());
    lines.push("    this.nodesToDestroy.forEach((el) => el.remove());".to_string());
    lines.push("    this.nodesToDestroy = [];".to_string());
    lines.push("  }".to_string());
    lines.push(String::new());

    // connectedCallback
    lines.push("  connectedCallback() {".to_string());
    if has_context {
        for (key, name) in &context_entries {
            lines.push(format!(
                "    this.{key} = this.getContext(this._root, {name});"
            ));
        }
        lines.push(String::new());
    }
    if !props.is_empty() {
        lines.push("    this.getAttributeNames().forEach((attr) => {".to_string());
        lines.push("      const jsVar = attr.replace(/-/g, \"\");".to_string());
        lines.push("      const regexp = new RegExp(jsVar, \"i\");".to_string());
        lines.push("      this.componentProps.forEach((prop) => {".to_string());
        lines.push("        if (regexp.test(prop)) {".to_string());
        lines.push("          const attrValue = this.getAttribute(attr);".to_string());
        lines.push("          if (this.props[prop] !== attrValue) {".to_string());
        lines.push("            this.props[prop] = attrValue;".to_string());
        lines.push("          }".to_string());
        lines.push("        }".to_string());
        lines.push("      });".to_string());
        lines.push("    });".to_string());
        lines.push(String::new());
    }
    lines.push("    this._root.innerHTML = `".to_string());
    let content_lines: Vec<&str> = inner_html.lines().collect();
    for (i, l) in content_lines.iter().enumerate() {
        if i + 1 == content_lines.len() {
            lines.push(format!("{l}`;"));
        } else {
            lines.push((*l).to_string());
        }
    }
    lines.push("    this.pendingUpdate = true;".to_string());
    lines.push(String::new());
    lines.push("    this.render();".to_string());
    lines.push("    this.onMount();".to_string());
    lines.push("    this.pendingUpdate = false;".to_string());
    lines.push("    this.update();".to_string());
    lines.push("  }".to_string());
    lines.push(String::new());

    if has_show {
        push_raw_lines(&mut lines, SHOW_CONTENT);
        lines.push(String::new());
    }

    // onMount
    let on_mount = hook_array(component, "onMount");
    if on_mount.is_empty() {
        lines.push("  onMount() {}".to_string());
    } else {
        lines.push("  onMount() {".to_string());
        lines.push("    // onMount".to_string());
        for hook in &on_mount {
            let code = hook.get("code").and_then(Value::as_str).unwrap_or("");
            lines.extend(format_hook_code(code, "this", &context_vars, 4));
        }
        lines.push("  }".to_string());
    }
    lines.push(String::new());

    // onUpdate
    let on_update = hook_array(component, "onUpdate");
    let self_deps = update_deps_array(component, "self", &context_vars);
    if on_update.is_empty() {
        lines.push("  onUpdate() {}".to_string());
    } else {
        lines.push("  onUpdate() {".to_string());
        lines.push("    const self = this;".to_string());
        lines.push(String::new());
        for (idx, hook) in on_update.iter().enumerate() {
            let code = hook.get("code").and_then(Value::as_str).unwrap_or("");
            let deps = self_deps
                .get(idx)
                .cloned()
                .unwrap_or_else(|| "[]".to_string());
            lines.push("    (function (__prev, __next) {".to_string());
            lines.push(
                "      const __hasChange = __prev.find((val, index) => val !== __next[index]);"
                    .to_string(),
            );
            lines.push("      if (__hasChange !== undefined) {".to_string());
            lines.extend(format_hook_code(code, "self", &context_vars, 8));
            lines.push(format!("        self.updateDeps[{idx}] = __next;"));
            lines.push("      }".to_string());
            lines.push(format!("    }})(self.updateDeps[{idx}], {deps});"));
        }
        lines.push("  }".to_string());
    }
    lines.push(String::new());

    lines.push("  update() {".to_string());
    lines.push("    if (this.pendingUpdate === true) {".to_string());
    lines.push("      return;".to_string());
    lines.push("    }".to_string());
    lines.push("    this.pendingUpdate = true;".to_string());
    lines.push("    this.render();".to_string());
    lines.push("    this.onUpdate();".to_string());
    lines.push("    this.pendingUpdate = false;".to_string());
    lines.push("  }".to_string());
    lines.push(String::new());

    // render
    lines.push("  render() {".to_string());
    if has_input {
        lines.push("    // grab previous input state".to_string());
        lines.push("    const preStateful = this.getStateful(this._root);".to_string());
        lines.push("    const preValues = this.prepareHydrate(preStateful);".to_string());
        lines.push(String::new());
    }
    lines.push(
        "    // re-rendering needs to ensure that all nodes generated by for/show are refreshed"
            .to_string(),
    );
    lines.push("    this.destroyAnyNodes();".to_string());
    lines.push("    this.updateBindings();".to_string());
    if has_input {
        lines.push(String::new());
        lines.push("    // hydrate input state".to_string());
        lines.push("    if (preValues.length) {".to_string());
        lines.push("      const nextStateful = this.getStateful(this._root);".to_string());
        lines.push("      this.hydrateDom(preValues, nextStateful);".to_string());
        lines.push("    }".to_string());
    }
    lines.push("  }".to_string());
    lines.push(String::new());

    if has_input {
        for helper in HYDRATE_HELPERS {
            push_raw_lines(&mut lines, helper);
        }
        lines.push(String::new());
    }

    // updateBindings
    if changes.is_empty() {
        lines.push("  updateBindings() {}".to_string());
    } else {
        lines.push("  updateBindings() {".to_string());
        for (idx, (id, code)) in changes.iter().enumerate() {
            if idx > 0 {
                lines.push(String::new());
            }
            lines.push(format!(
                "    this._root.querySelectorAll(\"[{binding_attr}='{}']\").forEach((el) => {{",
                id
            ));
            emit_code_block(&mut lines, code, 6);
            lines.push("    });".to_string());
        }
        lines.push("  }".to_string());
    }
    lines.push(String::new());

    push_raw_lines(&mut lines, RENDER_TEXT_NODE);
    if has_loop || has_context {
        lines.push(String::new());
    }

    if has_loop {
        push_raw_lines(&mut lines, GET_SCOPE);
        lines.push(String::new());
        push_raw_lines(&mut lines, RENDER_LOOP);
        if has_context {
            lines.push(String::new());
        }
    }
    if has_context {
        push_raw_lines(&mut lines, GET_CONTEXT);
    }

    lines.push("}".to_string());
    lines.push(String::new());
    // Custom element names need a hyphen. In standard mode the tag gets
    // the same prefix as the reference in the parent (<my-header>) — otherwise
    // parent and definition point to different names.
    let define_tag = if modern && !tag.contains('-') {
        format!("my-{tag}")
    } else {
        tag.clone()
    };
    lines.push(format!(
        "customElements.define(\"{define_tag}\", {class_name});"
    ));
    lines.join("\n") + "\n"
}
