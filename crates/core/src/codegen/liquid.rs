//! IR → Liquid. Bildet den Original-Generator (`liquid/generator.ts`) nach.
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

fn dash_case(s: &str) -> String {
    let mut out = String::new();
    let mut prev_lower = false;
    for c in s.chars() {
        if c.is_ascii_uppercase() {
            if prev_lower {
                out.push('-');
            }
            out.push(c.to_ascii_lowercase());
            prev_lower = false;
        } else if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
            prev_lower = true;
        } else if c == '-' || c == '_' || c == ' ' {
            if !out.is_empty() && !out.ends_with('-') {
                out.push('-');
            }
            prev_lower = false;
        }
    }
    out.trim_matches('-').to_string()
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
    cleaned
        .trim_start_matches(|c: char| c.is_ascii_digit() || c == '-')
        .to_string()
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

fn collect_css_node(node: &mut Value, styles: &mut Vec<(String, Vec<(String, String)>)>) {
    let raw_name = node_name(node).to_string();
    let css_code = node
        .get("bindings")
        .and_then(Value::as_object)
        .and_then(|b| b.get("css"))
        .and_then(|b| b.get("code"))
        .and_then(Value::as_str)
        .map(str::to_string);
    if let Some(code) = css_code {
        let parsed = parse_css_object(&code);
        let norm = normalize_name(&raw_name);
        let base = dash_case(if norm.is_empty() { "div" } else { &norm });
        let base = if base.is_empty() { "div".to_string() } else { base };
        let existing = node
            .get("properties")
            .and_then(Value::as_object)
            .and_then(|p| p.get("class"))
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        let class_value = format!("{existing} {base}")
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        if let Some(obj) = node.as_object_mut() {
            if let Some(props) = obj.get_mut("properties").and_then(Value::as_object_mut) {
                props.insert("class".to_string(), Value::String(class_value));
            }
            if let Some(b) = obj.get_mut("bindings").and_then(Value::as_object_mut) {
                b.remove("css");
            }
        }
        if let Some(existing_style) = styles.iter_mut().find(|(c, _)| *c == base) {
            existing_style.1 = parsed;
        } else {
            styles.push((base, parsed));
        }
        return;
    }
    if let Some(children) = node.get_mut("children").and_then(Value::as_array_mut) {
        for child in children.iter_mut() {
            collect_css_node(child, styles);
        }
    }
}

fn css_to_string(styles: &[(String, Vec<(String, String)>)]) -> String {
    let mut out = Vec::new();
    for (class, decls) in styles {
        if decls.is_empty() {
            continue;
        }
        out.push(format!(".{class} {{"));
        for (key, value) in decls {
            out.push(format!("  {}: {value};", dash_case(key)));
        }
        out.push("}".to_string());
    }
    out.join("\n")
}

fn strip_state_and_props_refs(code: &str) -> String {
    let chars: Vec<char> = code.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < chars.len() {
        let is_start = chars[i].is_ascii_alphabetic() || chars[i] == '_' || chars[i] == '$';
        let prev = i > 0 && {
            let c = chars[i - 1];
            c.is_ascii_alphanumeric() || c == '_' || c == '$'
        };
        if is_start && !prev {
            let rest: String = chars[i..].iter().take(5).collect();
            let matched = if rest == "state" || rest == "props" {
                Some(5)
            } else {
                None
            };
            if let Some(len) = matched {
                let after = i + len;
                let boundary = after >= chars.len()
                    || !(chars[after].is_ascii_alphanumeric()
                        || chars[after] == '_'
                        || chars[after] == '$');
                if boundary {
                    if after + 1 < chars.len() && chars[after] == '.' {
                        i = after + 1;
                        continue;
                    }
                    if after + 2 < chars.len()
                        && chars[after] == '?'
                        && chars[after + 1] == '.'
                    {
                        i = after + 2;
                        continue;
                    }
                }
            }
        }
        out.push(chars[i]);
        i += 1;
    }
    out
}

fn is_valid_liquid_binding(code: &str) -> bool {
    if code.is_empty() {
        return false;
    }
    code.chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '.' || c.is_whitespace())
}

fn is_event_key(key: &str) -> bool {
    key.starts_with("on") && key.chars().nth(2).is_some_and(|c| c.is_ascii_uppercase())
}

fn is_self_closing(name: &str) -> bool {
    matches!(
        name,
        "area" | "base" | "br" | "col" | "embed" | "hr" | "img" | "input" | "link"
            | "meta" | "param" | "source" | "track" | "wbr"
    )
}

fn collapse_ws(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

enum Doc {
    Empty,
    Text(String),
    El {
        name: String,
        attrs: Vec<(String, String)>,
        children: Vec<Doc>,
        self_closing: bool,
    },
    Block {
        open: String,
        children: Vec<Doc>,
        close: String,
    },
}

fn build_doc(node: &Value) -> Option<Doc> {
    if let Some(text) = properties(node).and_then(|p| p.get("_text")).and_then(Value::as_str)
        && !text.is_empty()
    {
        return Some(Doc::Text(text.to_string()));
    }
    if let Some(code) = binding_code(node, "_text")
        && !code.is_empty()
    {
        if !is_valid_liquid_binding(code) {
            return Some(Doc::Empty);
        }
        return Some(Doc::Text(format!(
            "{{{{{}}}}}",
            strip_state_and_props_refs(code)
        )));
    }
    let raw_name = node_name(node);
    let name = if raw_name == "Slot" { "slot" } else { raw_name };
    if name == "For" {
        let each = binding_code(node, "each").unwrap_or("");
        let for_name = node
            .get("scope")
            .and_then(|s| s.get("forName"))
            .and_then(Value::as_str)
            .unwrap_or("");
        if !(is_valid_liquid_binding(each) && is_valid_liquid_binding(for_name)) {
            return Some(Doc::Empty);
        }
        let children = node_children(node).iter().filter_map(build_doc).collect();
        return Some(Doc::Block {
            open: format!(
                "{{% for {for_name} in {} %}}",
                strip_state_and_props_refs(each)
            ),
            children,
            close: "{% endfor %}".to_string(),
        });
    }
    if name == "Show" {
        let when = binding_code(node, "when").unwrap_or("");
        if !is_valid_liquid_binding(when) {
            return Some(Doc::Empty);
        }
        let children = node_children(node).iter().filter_map(build_doc).collect();
        return Some(Doc::Block {
            open: format!("{{% if {} %}}", strip_state_and_props_refs(when)),
            children,
            close: "{% endif %}".to_string(),
        });
    }
    let mut attrs: Vec<(String, String)> = Vec::new();
    if let Some(props) = properties(node) {
        for (key, value) in props {
            if key.starts_with('$') {
                continue;
            }
            let s = match value {
                Value::String(s) => s.clone(),
                other => other.to_string(),
            };
            attrs.push((key.clone(), format!("\"{s}\"")));
        }
    }
    if let Some(b) = bindings(node) {
        for (key, val) in b {
            if key == "_spread" || key == "ref" || key == "css" || key == "_text" || is_event_key(key) {
                continue;
            }
            let code = val.get("code").and_then(Value::as_str).unwrap_or("");
            let use_value = strip_state_and_props_refs(code);
            if is_valid_liquid_binding(&use_value) {
                attrs.push((key.clone(), format!("\"{{{{{use_value}}}}}\"")));
            }
        }
    }
    let children = node_children(node).iter().filter_map(build_doc).collect();
    Some(Doc::El {
        name: name.to_string(),
        attrs,
        children,
        self_closing: is_self_closing(name),
    })
}

fn block_inline(doc: &Doc) -> bool {
    match doc {
        Doc::Empty => true,
        Doc::Text(_) => true,
        Doc::Block { children, .. } => children.iter().all(|c| matches!(c, Doc::Text(_))),
        Doc::El { .. } => false,
    }
}

fn inline_repr(doc: &Doc) -> Option<String> {
    match doc {
        Doc::Empty => Some(String::new()),
        Doc::Text(t) => Some(collapse_ws(t)),
        Doc::El {
            name,
            attrs,
            children,
            self_closing,
        } => {
            let attrs_str: String = attrs
                .iter()
                .map(|(k, v)| format!(" {k}={v}"))
                .collect();
            if *self_closing {
                return Some(format!("<{name}{attrs_str} />"));
            }
            let mut inner = String::new();
            for (i, child) in children.iter().enumerate() {
                let r = inline_repr(child)?;
                if i > 0 && !inner.is_empty() && !r.is_empty() {
                    inner.push(' ');
                }
                inner.push_str(&r);
            }
            Some(format!("<{name}{attrs_str}>{inner}</{name}>"))
        }
        Doc::Block {
            open,
            children,
            close,
        } => {
            if !block_inline(doc) {
                return None;
            }
            let mut inner = String::new();
            for (i, child) in children.iter().enumerate() {
                let r = inline_repr(child)?;
                if i > 0 && !inner.is_empty() && !r.is_empty() {
                    inner.push(' ');
                }
                inner.push_str(&r);
            }
            Some(format!("{open}{inner}{close}"))
        }
    }
}

fn format_doc(doc: &Doc, indent: usize, out: &mut Vec<String>) {
    let prec = " ".repeat(indent * 2);
    match doc {
        Doc::Empty => {}
        Doc::Text(t) => {
            let text = collapse_ws(t);
            if !text.is_empty() {
                out.push(format!("{prec}{text}"));
            }
        }
        Doc::El {
            name,
            attrs,
            children,
            self_closing,
        } => {
            let attrs_str: String = attrs
                .iter()
                .map(|(k, v)| format!(" {k}={v}"))
                .collect();
            if *self_closing {
                out.push(format!("{prec}<{name}{attrs_str} />"));
                return;
            }
            let can_inline = children.is_empty()
                || (children.len() == 1 && inline_repr(&children[0]).is_some())
                || children.iter().all(|c| matches!(c, Doc::Text(_)));
            if can_inline
                && let Some(inner) = inline_repr(doc)
                && prec.len() + inner.len() <= 80
            {
                out.push(format!("{prec}{inner}"));
                return;
            }
            out.push(format!("{prec}<{name}{attrs_str}>"));
            let nonempty: Vec<usize> = children
                .iter()
                .enumerate()
                .filter(|(_, c)| !matches!(c, Doc::Empty))
                .map(|(i, _)| i)
                .collect();
            let first = nonempty.first().copied();
            let last = nonempty.last().copied();
            for (idx, child) in children.iter().enumerate() {
                if matches!(child, Doc::Empty) {
                    if first.is_some_and(|f| idx > f) && last.is_some_and(|l| idx < l) {
                        out.push(String::new());
                    }
                    continue;
                }
                if matches!(child, Doc::Text(_))
                    && idx > 0
                    && matches!(&children[idx - 1], Doc::Block { .. })
                    && let Some(last) = out.last_mut()
                {
                    if let Doc::Text(t) = child {
                        let text = collapse_ws(t);
                        if !text.is_empty() {
                            last.push(' ');
                            last.push_str(&text);
                        }
                    }
                } else {
                    format_doc(child, indent + 1, out);
                }
            }
            out.push(format!("{prec}</{name}>"));
        }
        Doc::Block {
            open,
            children,
            close,
        } => {
            if block_inline(doc)
                && let Some(inline) = inline_repr(doc)
                && prec.len() + inline.len() <= 80
            {
                out.push(format!("{prec}{inline}"));
                return;
            }
            // Verschachtelte einzelne Liquid-Blöcke kleben wie im Original aneinander.
            let mut opens = vec![open.clone()];
            let mut closes = vec![close.clone()];
            let mut current: &[Doc] = children;
            loop {
                if current.len() == 1
                    && let Doc::Block {
                        open: o,
                        children: c,
                        close: cl,
                    } = &current[0]
                    && !block_inline(&current[0])
                {
                    opens.push(o.clone());
                    closes.insert(0, cl.clone());
                    current = c;
                    continue;
                }
                break;
            }
            out.push(format!("{prec}{}", opens.concat()));
            if current.len() == 1 {
                format_doc(&current[0], indent, out);
            } else {
                for child in current {
                    format_doc(child, indent, out);
                }
            }
            out.push(format!("{prec}{}", closes.concat()));
        }
    }
}

pub fn generate(
    component: &Value,
    _path: &str,
    _options: super::Options,
) -> Result<String, String> {
    let mut comp = component.clone();
    let mut styles: Vec<(String, Vec<(String, String)>)> = Vec::new();
    if let Some(children) = comp.get_mut("children").and_then(Value::as_array_mut) {
        for child in children.iter_mut() {
            collect_css_node(child, &mut styles);
        }
    }
    let css = css_to_string(&styles);
    let mut lines = Vec::new();
    if let Some(children) = comp.get("children").and_then(Value::as_array) {
        for child in children {
            if let Some(doc) = build_doc(child) {
                format_doc(&doc, 0, &mut lines);
            }
        }
    }
    if !css.trim().is_empty() && !lines.is_empty() {
        lines.push("<style>".to_string());
        for l in css.lines() {
            if l.is_empty() {
                lines.push(String::new());
            } else {
                lines.push(format!("  {l}"));
            }
        }
        lines.push("</style>".to_string());
    }
    let mut out = lines.join("\n");
    if !out.is_empty() {
        out.push('\n');
    }
    Ok(out)
}
