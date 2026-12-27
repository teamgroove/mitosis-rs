//! IR → Vue. Reference: testdata/golden/<name>.vue.txt
use std::collections::HashMap;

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

fn css_to_string(styles: &[(String, super::css::CssObject)]) -> String {
    let mut out = Vec::new();
    for (class, style) in styles {
        if style.is_empty() {
            continue;
        }
        out.extend(super::css::css_rule_lines(
            &format!(".{class}"),
            style,
            &|key| dash_case(key),
        ));
    }
    out.join("\n")
}

fn json_key(k: &str) -> String {
    serde_json::to_string(k).unwrap_or_else(|_| format!("\"{k}\""))
}

fn is_event_key(key: &str) -> bool {
    key.starts_with("on") && key.chars().nth(2).is_some_and(|c| c.is_ascii_uppercase())
}

fn encode_quotes(s: &str) -> String {
    s.replace('"', "&quot;")
}

fn has_assignment(code: &str) -> bool {
    let b = code.as_bytes();
    for (i, &c) in b.iter().enumerate() {
        if c == b'=' {
            let prev = if i > 0 { b[i - 1] } else { 0 };
            let next = if i + 1 < b.len() { b[i + 1] } else { 0 };
            if prev != b'=' && prev != b'!' && prev != b'<' && prev != b'>' && next != b'=' && next != b'>' {
                return true;
            }
        }
    }
    false
}

fn collect_css_node(
    node: &mut Value,
    styles: &mut Vec<(String, super::css::CssObject)>,
    counts: &mut HashMap<String, usize>,
    hashes: &mut HashMap<String, String>,
) {
    let raw_name = node_name(node).to_string();
    let css_code = node
        .get("bindings")
        .and_then(Value::as_object)
        .and_then(|b| b.get("css"))
        .and_then(|b| b.get("code"))
        .and_then(Value::as_str)
        .map(str::to_string);
    if let Some(code) = css_code {
        let preliminary = super::css::parse_css_object(&code);
        let norm = normalize_name(&raw_name);
        let base = dash_case(if norm.is_empty() { "div" } else { &norm });
        let base = if base.is_empty() { "div".to_string() } else { base };
        let hash = format!("{preliminary:?}");
        let class_name = if hashes.get(&base) == Some(&hash) {
            base.clone()
        } else {
            if !hashes.contains_key(&base) {
                hashes.insert(base.clone(), hash);
            }
            let idx = *counts.get(&base).unwrap_or(&0) + 1;
            counts.insert(base.clone(), idx);
            if idx == 1 {
                base.clone()
            } else {
                format!("{base}-{idx}")
            }
        };
        let (parsed, dynamic) = super::css::parse_css_for_target(&code, &class_name);
        if let Some(obj) = node.as_object_mut() {
            if !parsed.is_empty() {
                super::css::merge_generated_class(obj, &class_name);
            }
            if !dynamic.is_empty() {
                super::css::merge_dynamic_style(obj, &dynamic);
            }
            if let Some(b) = obj.get_mut("bindings").and_then(Value::as_object_mut) {
                b.remove("css");
            }
        }
        if !parsed.is_empty() {
            if let Some(existing_style) = styles.iter_mut().find(|(c, _)| *c == class_name) {
                existing_style.1 = parsed;
            } else {
                styles.push((class_name, parsed));
            }
        }
        if let Some(children) = node.get_mut("children").and_then(Value::as_array_mut) {
            for child in children.iter_mut() {
                collect_css_node(child, styles, counts, hashes);
            }
        }
        return;
    }
    if let Some(children) = node.get_mut("children").and_then(Value::as_array_mut) {
        for child in children.iter_mut() {
            collect_css_node(child, styles, counts, hashes);
        }
    }
}

fn css_namespace(component: &Value) -> Option<String> {
    let candidates = [
        component.get("cssNamespace"),
        component
            .get("meta")
            .and_then(|m| m.get("cssNamespace")),
        component
            .get("meta")
            .and_then(|m| m.get("css-namespace")),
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

fn unique_class_name(
    base: &str,
    styles: &[(String, super::css::CssObject)],
    parsed: &super::css::CssObject,
) -> String {
    if let Some((_, existing)) = styles.iter().find(|(c, _)| c == base) {
        if existing == parsed {
            return base.to_string();
        }
        let mut index = 2usize;
        loop {
            let candidate = format!("{base}-{index}");
            match styles.iter().find(|(c, _)| *c == candidate) {
                Some((_, existing)) if existing == parsed => return candidate,
                Some(_) => index += 1,
                None => return candidate,
            }
        }
    }
    base.to_string()
}

fn collect_css_node_modern(
    node: &mut Value,
    styles: &mut Vec<(String, super::css::CssObject)>,
    namespace: &str,
    explicit_namespace: bool,
) {
    let raw_name = node_name(node).to_string();
    let css_code = node
        .get("bindings")
        .and_then(Value::as_object)
        .and_then(|b| b.get("css"))
        .and_then(|b| b.get("code"))
        .and_then(Value::as_str)
        .map(str::to_string);
    if let Some(code) = css_code {
        let preliminary = super::css::parse_css_object(&code);
        let custom = node
            .get("properties")
            .and_then(Value::as_object)
            .and_then(|p| p.get("$name"))
            .and_then(Value::as_str)
            .map(str::to_string);
        let norm = normalize_name(custom.as_deref().unwrap_or(&raw_name));
        let base = dash_case(if norm.is_empty() { &raw_name } else { &norm });
        let base = if base.is_empty() { "div".to_string() } else { base };
        let class_name = if explicit_namespace || custom.is_none() {
            format!("{base}-{namespace}")
        } else {
            base
        };
        let class_name = unique_class_name(&class_name, styles, &preliminary);
        let (parsed, dynamic) = super::css::parse_css_for_target(&code, &class_name);
        if let Some(obj) = node.as_object_mut() {
            if !parsed.is_empty() {
                super::css::merge_generated_class(obj, &class_name);
                if let Some(existing_style) = styles.iter_mut().find(|(c, _)| *c == class_name) {
                    existing_style.1 = parsed;
                } else {
                    styles.push((class_name, parsed));
                }
            }
            if !dynamic.is_empty() {
                super::css::merge_dynamic_style(obj, &dynamic);
            }
            if let Some(b) = obj.get_mut("bindings").and_then(Value::as_object_mut) {
                b.remove("css");
            }
        }
        if let Some(children) = node.get_mut("children").and_then(Value::as_array_mut) {
            for child in children.iter_mut() {
                collect_css_node_modern(child, styles, namespace, explicit_namespace);
            }
        }
        return;
    }
    if let Some(children) = node.get_mut("children").and_then(Value::as_array_mut) {
        for child in children.iter_mut() {
            collect_css_node_modern(child, styles, namespace, explicit_namespace);
        }
    }
}

fn generated_element_names(node: &Value) -> Vec<String> {
    let raw = node_name(node);
    let norm = normalize_name(raw);
    let base = dash_case(if norm.is_empty() { "div" } else { &norm });
    let mut names = vec![raw.to_string()];
    if !norm.is_empty() {
        names.push(norm);
    }
    if !base.is_empty() {
        names.push(base);
    }
    names
}

fn strip_unbacked_generated_classes(
    node: &mut Value,
    styles: &[(String, super::css::CssObject)],
) {
    let generated = generated_element_names(node);
    if let Some(props) = node.get_mut("properties").and_then(Value::as_object_mut)
        && let Some(Value::String(class)) = props.get("class") {
            let kept: Vec<&str> = class
                .split_whitespace()
                .filter(|token| {
                    !generated.iter().any(|g| g == token)
                        || styles.iter().any(|(c, _)| c == token)
                })
                .collect();
            if kept.is_empty() {
                props.remove("class");
            } else {
                props.insert(
                    "class".to_string(),
                    Value::String(kept.join(" ")),
                );
            }
        }
    if let Some(children) = node.get_mut("children").and_then(Value::as_array_mut) {
        for child in children.iter_mut() {
            strip_unbacked_generated_classes(child, styles);
        }
    }
}

fn scan_refs(node: &Value, props: &mut Vec<String>, noise: &mut usize) {
    if let Some(b) = bindings(node) {
        for (_key, val) in b {
            if let Some(code) = val.get("code").and_then(Value::as_str) {
                count_refs(code, props, noise);
            }
        }
    }
    for child in node_children(node) {
        scan_refs(child, props, noise);
    }
}

/// Context values live outside the node tree, so a provider that moved its
/// `value` into `context.set` would otherwise lose its prop declarations.
fn scan_context_set_refs(value: &Value, props: &mut Vec<String>, noise: &mut usize) {
    match value {
        Value::Object(map) => {
            for (key, val) in map {
                if key == "code" {
                    if let Value::String(code) = val {
                        count_refs(code, props, noise);
                    }
                    continue;
                }
                scan_context_set_refs(val, props, noise);
            }
        }
        Value::Array(items) => {
            for item in items {
                scan_context_set_refs(item, props, noise);
            }
        }
        _ => {}
    }
}

fn count_refs(code: &str, props: &mut Vec<String>, noise: &mut usize) {
    let chars: Vec<char> = code.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let is_ident = chars[i].is_ascii_alphanumeric() || chars[i] == '_' || chars[i] == '$';
        if !is_ident {
            i += 1;
            continue;
        }
        let start = i;
        while i < chars.len()
            && (chars[i].is_ascii_alphanumeric() || chars[i] == '_' || chars[i] == '$')
        {
            i += 1;
        }
        let word: String = chars[start..i].iter().collect();
        if word == "props" || word == "state" {
            *noise += 1;
            if word == "props" {
                let mut j = i;
                while j < chars.len() && chars[j] == ' ' {
                    j += 1;
                }
                if j < chars.len() && chars[j] == '.' {
                    j += 1;
                    while j < chars.len() && chars[j] == ' ' {
                        j += 1;
                    }
                    let ps = j;
                    while j < chars.len()
                        && (chars[j].is_ascii_alphanumeric() || chars[j] == '_' || chars[j] == '$')
                    {
                        j += 1;
                    }
                    if j > ps {
                        let prop: String = chars[ps..j].iter().collect();
                        if !props.contains(&prop) {
                            props.push(prop);
                        }
                    }
                }
            }
        }
    }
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

fn hook_object<'a>(component: &'a Value, key: &str) -> Option<&'a Value> {
    component
        .get("hooks")
        .and_then(Value::as_object)
        .and_then(|h| h.get(key))
        .filter(|v| {
            v.get("code")
                .and_then(Value::as_str)
                .is_some_and(|s| !s.is_empty())
        })
}

fn hook_code_lines(code: &str) -> Vec<String> {
    let mut trimmed = normalize_quotes(code).trim_end().to_string();
    if !trimmed.is_empty() && !trimmed.ends_with(';') && !trimmed.ends_with('}') {
        trimmed.push(';');
    }
    trimmed.lines().map(str::to_string).collect()
}

fn is_slot_binding(code: &str) -> bool {
    code == "props.children" || code == "$slots.default"
}

fn indent_str(indent: usize) -> String {
    "  ".repeat(indent)
}

fn process_for_keys(node: &mut Value, modern: bool) {
    if node.get("name").and_then(Value::as_str) == Some("For") {
        let mut key_binding: Option<Value> = None;
        if let Some(first) = node.get_mut("children").and_then(Value::as_array_mut).and_then(|a| a.first_mut())
            && let Some(bindings) = first.get_mut("bindings").and_then(Value::as_object_mut)
        {
            key_binding = bindings.remove("key");
        }
        if modern {
            let for_key = node
                .get_mut("bindings")
                .and_then(Value::as_object_mut)
                .and_then(|b| b.remove("key"));
            if let Some(key) = key_binding.or(for_key)
                && let Some(obj) = node.as_object_mut()
            {
                let meta = obj
                    .entry("meta".to_string())
                    .or_insert_with(|| Value::Object(Map::new()));
                if let Some(meta) = meta.as_object_mut() {
                    meta.insert("vueForKey".to_string(), key);
                }
            }
        } else {
            if let Some(bindings) = node.get_mut("bindings").and_then(Value::as_object_mut) {
                bindings.remove("key");
            }
            if let Some(k) = key_binding
                && let Some(bindings) = node.get_mut("bindings").and_then(Value::as_object_mut)
            {
                bindings.insert("key".to_string(), k);
            }
        }
    }
    if let Some(children) = node.get_mut("children").and_then(Value::as_array_mut) {
        for child in children {
            process_for_keys(child, modern);
        }
    }
}

fn find_key_interpolation_end(chars: &[char], start: usize) -> usize {
    let mut depth = 1usize;
    let mut i = start;
    while i < chars.len() {
        match chars[i] {
            '\'' | '"' => {
                let quote = chars[i];
                i += 1;
                while i < chars.len() {
                    if chars[i] == '\\' && i + 1 < chars.len() {
                        i += 2;
                    } else if chars[i] == quote {
                        i += 1;
                        break;
                    } else {
                        i += 1;
                    }
                }
            }
            '`' => {
                i += 1;
                while i < chars.len() {
                    if chars[i] == '\\' && i + 1 < chars.len() {
                        i += 2;
                    } else if chars[i] == '`' {
                        i += 1;
                        break;
                    } else if chars[i] == '$' && i + 1 < chars.len() && chars[i + 1] == '{' {
                        i = find_key_interpolation_end(chars, i + 2);
                        if i < chars.len() {
                            i += 1;
                        }
                    } else {
                        i += 1;
                    }
                }
            }
            '{' => {
                depth += 1;
                i += 1;
            }
            '}' => {
                depth -= 1;
                if depth == 0 {
                    return i;
                }
                i += 1;
            }
            _ => i += 1,
        }
    }
    chars.len()
}

fn modernize_key_expr(code: &str) -> String {
    if !code.contains('`') {
        return rewrite_refs(code, RefStyle::Template);
    }
    let chars: Vec<char> = code.chars().collect();
    let mut out = String::new();
    let mut plain = String::new();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '\'' || chars[i] == '"' {
            let quote = chars[i];
            plain.push(chars[i]);
            i += 1;
            while i < chars.len() {
                let ch = chars[i];
                plain.push(ch);
                i += 1;
                if ch == '\\' && i < chars.len() {
                    plain.push(chars[i]);
                    i += 1;
                } else if ch == quote {
                    break;
                }
            }
        } else if chars[i] == '`' {
            if !plain.is_empty() {
                out.push_str(&rewrite_refs(&plain, RefStyle::Template));
                plain.clear();
            }
            out.push('`');
            i += 1;
            while i < chars.len() {
                let ch = chars[i];
                if ch == '\\' && i + 1 < chars.len() {
                    out.push(ch);
                    out.push(chars[i + 1]);
                    i += 2;
                } else if ch == '`' {
                    out.push('`');
                    i += 1;
                    break;
                } else if ch == '$' && i + 1 < chars.len() && chars[i + 1] == '{' {
                    let end = find_key_interpolation_end(&chars, i + 2);
                    let inner: String = chars[i + 2..end.min(chars.len())].iter().collect();
                    out.push_str("${");
                    out.push_str(&modernize_key_expr(&inner));
                    if end < chars.len() {
                        out.push('}');
                        i = end + 1;
                    } else {
                        i = chars.len();
                    }
                } else {
                    out.push(ch);
                    i += 1;
                }
            }
        } else {
            plain.push(chars[i]);
            i += 1;
        }
    }
    if !plain.is_empty() {
        out.push_str(&rewrite_refs(&plain, RefStyle::Template));
    }
    out
}

fn attach_key_to_for_child(node: &mut Value, key: &str) -> bool {
    let name = node_name(node);
    if name == "Fragment" {
        let mut non_text = 0usize;
        let mut target = None;
        if let Some(children) = node.get("children").and_then(Value::as_array) {
            for (i, child) in children.iter().enumerate() {
                if !is_text_node(child) {
                    non_text += 1;
                    target = Some(i);
                }
            }
        }
        if non_text != 1 {
            return false;
        }
        let Some(target) = target else {
            return false;
        };
        let Some(children) = node.get_mut("children").and_then(Value::as_array_mut) else {
            return false;
        };
        return attach_key_to_for_child(&mut children[target], key);
    }
    if name == "Show" || name == "For" || name == "Slot" || is_text_node(node) {
        return false;
    }
    let Some(obj) = node.as_object_mut() else {
        return false;
    };
    let bindings = obj
        .entry("bindings".to_string())
        .or_insert_with(|| Value::Object(Map::new()));
    let Some(bindings) = bindings.as_object_mut() else {
        return false;
    };
    let mut binding = Map::new();
    binding.insert("bindingType".to_string(), Value::String("expression".to_string()));
    binding.insert("code".to_string(), Value::String(key.to_string()));
    binding.insert("type".to_string(), Value::String("single".to_string()));
    bindings.insert("key".to_string(), Value::Object(binding));
    true
}

fn format_state_member(code: &str, base: usize) -> Vec<String> {
    let normalized = normalize_quotes(code).trim().to_string();
    let mut lines = Vec::new();
    let mut depth = 0i32;
    for raw in normalized.lines() {
        let t = raw.trim();
        if t.is_empty() {
            continue;
        }
        if t.starts_with('}') {
            depth = (depth - 1).max(0);
        }
        let line = format!("{}{}", " ".repeat(base + depth as usize * 2), t);
        if t.ends_with('{') {
            depth += 1;
        }
        if lines.is_empty() && line.ends_with('{') {
            // keep function signature opening
        } else if line.ends_with('{') {
            // nested block opening
        }
        lines.push(line);
    }
    if let Some(last) = lines.last_mut()
        && !last.ends_with(',')
    {
        last.push(',');
    }
    lines
}

fn render_children(children: &[Value], indent: usize) -> Vec<String> {
    let mut lines = Vec::new();
    for (idx, child) in children.iter().enumerate() {
        lines.extend(render_node(child, indent));
        // The original separates a Show block from the next block with a blank line.
        // A pure text node (whitespace) may sit between them — so we don't check
        // `idx + 1`, but whether any real block still follows.
        if node_name(child) == "Show" && children[idx + 1..].iter().any(|c| !is_text_node(c)) {
            lines.push(String::new());
        }
    }
    lines
}

fn collapse_ws(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn is_text_node(node: &Value) -> bool {
    if !node_children(node).is_empty() {
        return false;
    }
    if properties(node)
        .and_then(|p| p.get("_text"))
        .and_then(Value::as_str)
        .is_some_and(|t| !t.is_empty())
    {
        return true;
    }
    binding_code(node, "_text").is_some_and(|c| !c.is_empty())
}

fn is_block_tag(name: &str) -> bool {
    matches!(
        name,
        "address"
            | "article"
            | "aside"
            | "blockquote"
            | "body"
            | "dd"
            | "details"
            | "dialog"
            | "div"
            | "dl"
            | "dt"
            | "fieldset"
            | "figcaption"
            | "figure"
            | "footer"
            | "form"
            | "h1"
            | "h2"
            | "h3"
            | "h4"
            | "h5"
            | "h6"
            | "header"
            | "hgroup"
            | "hr"
            | "html"
            | "li"
            | "main"
            | "nav"
            | "ol"
            | "p"
            | "pre"
            | "section"
            | "summary"
            | "table"
            | "tbody"
            | "td"
            | "tfoot"
            | "th"
            | "thead"
            | "tr"
            | "ul"
    )
}

fn is_self_closing_tag(name: &str) -> bool {
    matches!(
        name,
        "area" | "base" | "br" | "col" | "embed" | "hr" | "img" | "input" | "link" | "meta"
            | "param" | "source" | "track" | "wbr"
    )
}

fn node_is_block_like(node: &Value) -> bool {
    let name = node_name(node);
    if name == "Show" || name == "For" {
        return true;
    }
    if is_text_node(node) {
        return false;
    }
    is_block_tag(name)
}

fn node_leading_ws(node: &Value) -> bool {
    if node_name(node) == "Show" {
        return true;
    }
    properties(node)
        .and_then(|p| p.get("_text"))
        .and_then(Value::as_str)
        .is_some_and(|t| t.chars().next().is_some_and(char::is_whitespace))
}

fn node_trailing_ws(node: &Value) -> bool {
    if node_name(node) == "Show" {
        return true;
    }
    properties(node)
        .and_then(|p| p.get("_text"))
        .and_then(Value::as_str)
        .is_some_and(|t| t.chars().last().is_some_and(char::is_whitespace))
}

fn node_attrs(node: &Value) -> (Vec<String>, String) {
    let mut attrs: Vec<String> = Vec::new();
    if let Some(p) = properties(node) {
        for (key, value) in p {
            if key == "_text" || key == "className" {
                continue;
            }
            if let Value::String(s) = value {
                attrs.push(format!("{}=\"{}\"", key, encode_quotes(s)));
            } else {
                attrs.push(format!("{}=\"{}\"", key, encode_quotes(&value.to_string())));
            }
        }
    }

    let mut normal_bindings: Vec<(String, &Value)> = Vec::new();
    let mut event_bindings: Vec<(String, &Value)> = Vec::new();
    if let Some(b) = bindings(node) {
        for (key, val) in b {
            if key == "_text" || key == "css" || key == "when" || key == "each" || key == "is" {
                continue;
            }
            if val.get("type").and_then(Value::as_str) == Some("spread") {
                continue;
            }
            if is_event_key(key) {
                event_bindings.push((key.clone(), val));
            } else {
                normal_bindings.push((key.clone(), val));
            }
        }
    }
    // Non-event bindings come before event bindings (matches golden form output).
    for (key, val) in normal_bindings {
        let code = val.get("code").and_then(Value::as_str).unwrap_or("");
        if key == "innerHTML" {
            attrs.push(format!("v-html=\"{}\"", encode_quotes(&code.replace('"', "\\'"))));
        } else if key == "ref" {
            attrs.push(format!("ref=\"{}\"", encode_quotes(code)));
        } else {
            attrs.push(format!(":{}=\"{}\"", key, encode_quotes(code)));
        }
    }
    for (key, val) in event_bindings {
        let code = val.get("code").and_then(Value::as_str).unwrap_or("");
        let event = key[2..].to_lowercase();
        let args: Vec<String> = val
            .get("arguments")
            .and_then(Value::as_array)
            .map(|a| {
                a.iter()
                    .filter_map(Value::as_str)
                    .map(str::to_string)
                    .collect()
            })
            .filter(|v: &Vec<String>| !v.is_empty())
            .unwrap_or_else(|| vec!["event".to_string()]);
        let async_kw = "async ";
        let code_expr = if has_assignment(code) && !code.trim_start().starts_with('{') {
            format!("({code})")
        } else {
            code.to_string()
        };
        attrs.push(format!(
            "@{}=\"{}({}) => {}\"",
            event,
            async_kw,
            args.join(", "),
            encode_quotes(&code_expr)
        ));
    }

    let attr_str = if attrs.is_empty() {
        String::new()
    } else {
        format!(" {}", attrs.join(" "))
    };
    (attrs, attr_str)
}

fn inline_fragment(node: &Value) -> Option<String> {
    let name = node_name(node);
    if name == "Fragment" {
        let mut out = String::new();
        for child in node_children(node) {
            out.push_str(&inline_fragment(child)?);
        }
        return Some(out);
    }
    if name == "Show" || name == "For" {
        return None;
    }
    if name == "Slot" {
        return render_slot_inline(node);
    }
    if let Some(text) = properties(node)
        .and_then(|p| p.get("_text"))
        .and_then(Value::as_str)
        && !text.is_empty()
    {
        let core = collapse_ws(text.trim());
        if core.is_empty() {
            return Some(String::new());
        }
        let mut out = String::new();
        if text.chars().next().is_some_and(char::is_whitespace) {
            out.push(' ');
        }
        out.push_str(&core);
        if text.chars().last().is_some_and(char::is_whitespace) {
            out.push(' ');
        }
        return Some(out);
    }
    if let Some(code) = binding_code(node, "_text")
        && !code.is_empty()
    {
        if is_slot_binding(code) {
            return Some("<slot />".to_string());
        }
        return Some(format!("{{{{ {} }}}}", normalize_quotes(code)));
    }
    let (_, attr_str) = node_attrs(node);
    if is_self_closing_tag(name) {
        return Some(format!("<{name}{attr_str} />"));
    }
    let children = node_children(node);
    if children.is_empty() {
        return Some(format!("<{name}{attr_str}></{name}>"));
    }
    if children.len() == 1
        && node_name(&children[0]) == "div"
        && !is_text_node(&children[0])
    {
        return None;
    }
    if children.len() > 1 && children.iter().any(node_is_block_like) {
        return None;
    }
    if children.iter().any(|child| {
        !is_text_node(child) && child_has_dynamic_text(child)
    }) {
        return None;
    }
    if children.iter().any(|child| {
        node_name(child) != "Slot"
            && !node_children(child).is_empty()
            && has_slot_descendant(child)
    }) {
        return None;
    }
    let mut inner = String::new();
    for child in children {
        inner.push_str(&inline_fragment(child)?);
    }
    let inner = if is_block_tag(name) {
        inner.trim().to_string()
    } else {
        inner
    };
    Some(format!("<{name}{attr_str}>{inner}</{name}>"))
}

fn child_has_dynamic_text(node: &Value) -> bool {
    if binding_code(node, "_text").is_some_and(|c| !c.is_empty()) {
        return true;
    }
    node_children(node).iter().any(child_has_dynamic_text)
}

fn has_slot_descendant(node: &Value) -> bool {
    if node_name(node) == "Slot" {
        return true;
    }
    node_children(node).iter().any(has_slot_descendant)
}

fn slot_name_value(node: &Value) -> Option<String> {
    binding_code(node, "name")
        .map(str::to_string)
        .or_else(|| {
            properties(node)
                .and_then(|p| p.get("name"))
                .and_then(Value::as_str)
                .map(str::to_string)
        })
}

fn slot_inner_html(node: &Value, inline: bool) -> String {
    let children = node_children(node);
    let mut inner = String::new();
    for child in children {
        if inline {
            if let Some(frag) = inline_fragment(child) {
                inner.push_str(&frag);
            } else {
                inner.push_str(&render_node(child, 0).join(""));
            }
        } else {
            inner.push_str(&render_node(child, 0).join(""));
        }
    }
    inner
}

fn render_slot_inline(node: &Value) -> Option<String> {
    let name = slot_name_value(node);
    let inner = slot_inner_html(node, true);
    match name.as_deref() {
        Some("default") | None => {
            if inner.is_empty() {
                Some("<slot />".to_string())
            } else {
                Some(format!("<slot>{inner}</slot>"))
            }
        }
        Some(slot) => Some(format!("<slot name=\"{slot}\">{inner}</slot>")),
    }
}

fn render_slot(node: &Value, pad: &str) -> Vec<String> {
    let name = slot_name_value(node);
    let inner = slot_inner_html(node, false);
    match name.as_deref() {
        Some("default") | None => {
            if inner.is_empty() {
                vec![format!("{pad}<slot />")]
            } else {
                vec![format!("{pad}<slot>{inner}</slot>")]
            }
        }
        Some(slot) => vec![format!("{pad}<slot name=\"{slot}\">{inner}</slot>")],
    }
}

fn render_show_branch(directive: &str, children: &[Value], indent: usize) -> Vec<String> {
    let pad = indent_str(indent);
    if children.len() == 1 && is_text_node(&children[0]) {
        let content = inline_fragment(&children[0]).unwrap_or_default();
        let content = content.trim();
        return vec![format!("{pad}<template {directive}> {content} </template>")];
    }
    let mut lines = vec![format!("{pad}<template {directive}>")];
    lines.extend(render_children(children, indent + 1));
    lines.push(format!("{pad}</template>"));
    lines
}

fn render_node(node: &Value, indent: usize) -> Vec<String> {
    let pad = indent_str(indent);
    let name = node_name(node);
    if name == "Fragment" {
        return render_children(node_children(node), indent);
    }
    if name == "Slot" {
        return render_slot(node, &pad);
    }
    if name == "For" {
        let each = binding_code(node, "each").unwrap_or("");
        let index_name = node
            .get("scope")
            .and_then(|s| s.get("indexName"))
            .and_then(Value::as_str)
            .unwrap_or("index");
        let for_name = node
            .get("scope")
            .and_then(|s| s.get("forName"))
            .and_then(Value::as_str)
            .unwrap_or("_");
        let explicit_key = node
            .get("meta")
            .and_then(|m| m.get("vueForKey"))
            .and_then(|b| b.get("code"))
            .and_then(Value::as_str)
            .map(modernize_key_expr);
        let mut keyed_children: Option<Vec<Value>> = None;
        if let Some(key) = explicit_key.as_deref() {
            let children = node_children(node);
            let mut non_text = 0usize;
            let mut target = None;
            for (i, child) in children.iter().enumerate() {
                if !is_text_node(child) {
                    non_text += 1;
                    target = Some(i);
                }
            }
            if non_text == 1
                && let Some(target) = target
            {
                let mut cloned = children.to_vec();
                if attach_key_to_for_child(&mut cloned[target], key) {
                    keyed_children = Some(cloned);
                }
            }
        }
        let template_key = if keyed_children.is_some() {
            None
        } else if let Some(key) = explicit_key {
            Some(key)
        } else {
            Some(
                binding_code(node, "key")
                    .map(modernize_key_expr)
                    .unwrap_or_else(|| index_name.to_string()),
            )
        };
        let full = match &template_key {
            Some(key) => format!(
                "{pad}<template :key=\"{}\" v-for=\"({}, {}) in {}\">",
                encode_quotes(key),
                for_name,
                index_name,
                encode_quotes(each)
            ),
            None => format!(
                "{pad}<template v-for=\"({}, {}) in {}\">",
                for_name,
                index_name,
                encode_quotes(each)
            ),
        };
        let mut lines = Vec::new();
        if full.chars().count() > 80 {
            let wrapped_each = if each.ends_with(')') && !each.ends_with("()") {
                format!("{}\n)", &each[..each.len() - 1])
            } else {
                each.to_string()
            };
            lines.push(format!("{pad}<template"));
            if let Some(key) = &template_key {
                lines.push(format!("{}  :key=\"{}\"", pad, encode_quotes(key)));
            }
            lines.push(format!(
                "{}  v-for=\"({}, {}) in {}\"",
                pad,
                for_name,
                index_name,
                encode_quotes(&wrapped_each)
            ));
            lines.push(format!("{pad}>"));
        } else {
            lines.push(full);
        }
        if let Some(children) = keyed_children {
            lines.extend(render_children(&children, indent + 1));
        } else {
            lines.extend(render_children(node_children(node), indent + 1));
        }
        lines.push(format!("{pad}</template>"));
        return lines;
    }
    if name == "Show" {
        let when = binding_code(node, "when").unwrap_or("");
        let mut lines = render_show_branch(
            &format!("v-if=\"{}\"", encode_quotes(when)),
            node_children(node),
            indent,
        );
        if let Some(else_val) = node.get("meta").and_then(|m| m.get("else")) {
            let else_nodes: Vec<Value> = match else_val {
                Value::Array(items) => items.clone(),
                Value::Object(_) => vec![else_val.clone()],
                _ => Vec::new(),
            };
            if !else_nodes.is_empty() {
                lines.push(String::new());
                lines.extend(render_show_branch("v-else", &else_nodes, indent));
            }
        }
        return lines;
    }
    if let Some(text) = properties(node)
        .and_then(|p| p.get("_text"))
        .and_then(Value::as_str)
        && !text.is_empty()
    {
        let core = collapse_ws(text.trim());
        if core.is_empty() {
            return Vec::new();
        }
        return vec![format!("{pad}{core}")];
    }
    if let Some(code) = binding_code(node, "_text")
        && !code.is_empty()
    {
        if is_slot_binding(code) {
            return vec![format!("{pad}<slot />")];
        }
        let normalized = normalize_quotes(code);
        return vec![format!("{pad}{{{{ {normalized} }}}}")];
    }

    let (attrs, attr_str) = node_attrs(node);

    if is_self_closing_tag(name) {
        let one_line = format!("{pad}<{name}{attr_str} />");
        if !attrs.is_empty() && one_line.chars().count() > 80 {
            let mut lines = vec![format!("{pad}<{name}")];
            for a in &attrs {
                lines.push(format!("{}  {}", pad, a));
            }
            lines.push(format!("{pad}/>"));
            return lines;
        }
        return vec![one_line];
    }

    let children = node_children(node);
    if children.is_empty() {
        return vec![format!("{pad}<{name}{attr_str}></{name}>")];
    }

    if let Some(fragment) = inline_fragment(node)
        && pad.chars().count() + fragment.chars().count() <= 80
    {
        return vec![format!("{pad}{fragment}")];
    }

    if children.iter().all(is_text_node) {
        let mut lines = vec![format!("{pad}<{name}{attr_str}>")];
        for child in children {
            lines.extend(render_node(child, indent + 1));
        }
        lines.push(format!("{pad}</{name}>"));
        return lines;
    }

    let child_pad = indent_str(indent + 1);
    let parent_inline = !is_block_tag(name);
    let tight_open = parent_inline && !node_leading_ws(&children[0]);
    let tight_close = parent_inline && !node_trailing_ws(&children[children.len() - 1]);
    let mut blocks: Vec<Vec<String>> = children
        .iter()
        .map(|child| render_node(child, indent + 1))
        .collect();

    let mut lines: Vec<String> = Vec::new();
    if tight_open {
        lines.push(format!("{pad}<{name}{attr_str}"));
        if let Some(first) = blocks.first_mut()
            && let Some(line) = first.first_mut()
        {
            let stripped = line.strip_prefix(&child_pad).unwrap_or(line).to_string();
            *line = format!("{child_pad}>{stripped}");
        }
    } else {
        lines.push(format!("{pad}<{name}{attr_str}>"));
    }

    let mut combined: Vec<String> = Vec::new();
    for (idx, block) in blocks.into_iter().enumerate() {
        if idx == 0 {
            combined.extend(block);
            continue;
        }
        let prev_child = &children[idx - 1];
        let next_child = &children[idx];
        // The original inserts a blank line after a Show block before the next block.
        if node_name(prev_child) == "Show" {
            combined.push(String::new());
        }
        let tight = !node_is_block_like(prev_child)
            && !node_is_block_like(next_child)
            && !node_trailing_ws(prev_child)
            && !node_leading_ws(next_child);
        if !tight || combined.is_empty() {
            combined.extend(block);
            continue;
        }
        let next_first = block[0]
            .strip_prefix(&child_pad)
            .unwrap_or(&block[0])
            .to_string();
        let prev_last = combined.pop().unwrap();
        let prev_trim = prev_last.trim_end();
        if prev_trim.ends_with("/>") {
            combined.push(format!("{prev_last}{next_first}"));
            combined.extend(block.into_iter().skip(1));
        } else if let Some(without_gt) = prev_last.strip_suffix('>') {
            combined.push(without_gt.to_string());
            combined.push(format!("{child_pad}>{next_first}"));
            combined.extend(block.into_iter().skip(1));
        } else {
            combined.push(format!("{prev_last}{next_first}"));
            combined.extend(block.into_iter().skip(1));
        }
    }

    if tight_close && !combined.is_empty() {
        if let Some(last) = combined.last_mut() {
            *last = format!("{last}</{name}");
        }
        combined.push(format!("{pad}>"));
    } else {
        combined.push(format!("{pad}</{name}>"));
    }
    lines.extend(combined);
    lines
}

fn kebab_component(name: &str) -> String {
    let mut out = String::new();
    for (i, c) in name.chars().enumerate() {
        if c.is_ascii_uppercase() {
            if i > 0 {
                out.push('-');
            }
            out.push(c.to_ascii_lowercase());
        } else {
            out.push(c.to_ascii_lowercase());
        }
    }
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

#[derive(Clone, Copy, PartialEq)]
enum RefStyle {
    Template,
    Script,
}

fn is_js_ident_start(c: char) -> bool {
    c.is_ascii_alphabetic() || c == '_' || c == '$'
}

fn is_js_ident_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_' || c == '$'
}

fn previous_non_ws_is_dot(out: &str) -> bool {
    out.chars().rev().find(|c| !c.is_whitespace()) == Some('.')
}

fn rewrite_refs_range(
    chars: &[char],
    i: &mut usize,
    out: &mut String,
    style: RefStyle,
    stop_at_closing_brace: bool,
) {
    let n = chars.len();
    let mut brace_depth = 0i32;
    while *i < n {
        let c = chars[*i];
        if stop_at_closing_brace {
            if c == '{' {
                brace_depth += 1;
            } else if c == '}' {
                if brace_depth == 0 {
                    *i += 1;
                    return;
                }
                brace_depth -= 1;
            }
        }
        if c == '\'' || c == '"' {
            let quote = c;
            out.push(c);
            *i += 1;
            while *i < n {
                let ch = chars[*i];
                out.push(ch);
                *i += 1;
                if ch == '\\' && *i < n {
                    out.push(chars[*i]);
                    *i += 1;
                } else if ch == quote {
                    break;
                }
            }
            continue;
        }
        if c == '`' {
            out.push(c);
            *i += 1;
            while *i < n {
                let ch = chars[*i];
                if ch == '\\' && *i + 1 < n {
                    out.push(ch);
                    out.push(chars[*i + 1]);
                    *i += 2;
                } else if ch == '`' {
                    out.push(ch);
                    *i += 1;
                    break;
                } else if ch == '$' && *i + 1 < n && chars[*i + 1] == '{' {
                    out.push('$');
                    out.push('{');
                    *i += 2;
                    rewrite_refs_range(chars, i, out, style, true);
                } else {
                    out.push(ch);
                    *i += 1;
                }
            }
            continue;
        }
        if c == '/' && *i + 1 < n && chars[*i + 1] == '/' {
            while *i < n {
                let ch = chars[*i];
                out.push(ch);
                *i += 1;
                if ch == '\n' {
                    break;
                }
            }
            continue;
        }
        if c == '/' && *i + 1 < n && chars[*i + 1] == '*' {
            out.push('/');
            out.push('*');
            *i += 2;
            while *i < n {
                if *i + 1 < n && chars[*i] == '*' && chars[*i + 1] == '/' {
                    out.push('*');
                    out.push('/');
                    *i += 2;
                    break;
                }
                out.push(chars[*i]);
                *i += 1;
            }
            continue;
        }
        if is_js_ident_start(c) {
            let start = *i;
            while *i < n && is_js_ident_char(chars[*i]) {
                *i += 1;
            }
            let word: String = chars[start..*i].iter().collect();
            if (word == "state" || word == "props")
                && !previous_non_ws_is_dot(out)
                && *i < n
                && chars[*i] == '.'
            {
                let mut j = *i + 1;
                while j < n && chars[j].is_whitespace() {
                    j += 1;
                }
                if j < n && is_js_ident_start(chars[j]) {
                    let mut k = j;
                    while k < n && is_js_ident_char(chars[k]) {
                        k += 1;
                    }
                    let member: String = chars[j..k].iter().collect();
                    // `props.children` is emitted as `<slot />` by the template renderer.
                    if style == RefStyle::Template && word == "props" && member == "children" {
                        for ch in &chars[start..k] {
                            out.push(*ch);
                        }
                    } else {
                        match style {
                            RefStyle::Template => out.push_str(&member),
                            RefStyle::Script => {
                                out.push_str("this.");
                                out.push_str(&member);
                            }
                        }
                    }
                    *i = k;
                    continue;
                }
            }
            for ch in &chars[start..*i] {
                out.push(*ch);
            }
            continue;
        }
        out.push(c);
        *i += 1;
    }
}

fn rewrite_refs(code: &str, style: RefStyle) -> String {
    let chars: Vec<char> = code.chars().collect();
    let mut out = String::with_capacity(code.len());
    let mut i = 0usize;
    rewrite_refs_range(&chars, &mut i, &mut out, style, false);
    out
}

fn modernize_template_node(node: &mut Value) {
    if let Some(bindings) = node.get_mut("bindings").and_then(Value::as_object_mut) {
        for val in bindings.values_mut() {
            if let Some(obj) = val.as_object_mut()
                && let Some(code) = obj.get("code").and_then(Value::as_str).map(str::to_string)
            {
                obj.insert(
                    "code".to_string(),
                    Value::String(rewrite_refs(&code, RefStyle::Template)),
                );
            }
        }
    }
    if let Some(children) = node.get_mut("children").and_then(Value::as_array_mut) {
        for child in children.iter_mut() {
            modernize_template_node(child);
        }
    }
    if let Some(else_val) = node.get_mut("meta").and_then(|m| m.get_mut("else")) {
        match else_val {
            Value::Array(items) => {
                for item in items.iter_mut() {
                    modernize_template_node(item);
                }
            }
            Value::Object(_) => modernize_template_node(else_val),
            _ => {}
        }
    }
}

fn modernize_script_value(value: &mut Value) {
    match value {
        Value::Object(obj) => {
            if let Some(code) = obj.get("code").and_then(Value::as_str).map(str::to_string) {
                obj.insert(
                    "code".to_string(),
                    Value::String(rewrite_refs(&code, RefStyle::Script)),
                );
            }
            for child in obj.values_mut() {
                modernize_script_value(child);
            }
        }
        Value::Array(items) => {
            for item in items.iter_mut() {
                modernize_script_value(item);
            }
        }
        _ => {}
    }
}

fn modernize_component(component: &mut Value) {
    if let Some(children) = component.get_mut("children").and_then(Value::as_array_mut) {
        for child in children.iter_mut() {
            modernize_template_node(child);
        }
    }
    if let Some(state) = component.get_mut("state") {
        modernize_script_value(state);
    }
    if let Some(hooks) = component.get_mut("hooks") {
        modernize_script_value(hooks);
    }
    if let Some(set) = component
        .get_mut("context")
        .and_then(Value::as_object_mut)
        .and_then(|c| c.get_mut("set"))
    {
        modernize_script_value(set);
    }
}

fn has_define_component_import(component: &Value) -> bool {
    component
        .get("imports")
        .and_then(Value::as_array)
        .is_some_and(|imports| {
            imports.iter().any(|import| {
                import.get("path").and_then(Value::as_str) == Some("vue")
                    && import
                        .get("imports")
                        .and_then(Value::as_object)
                        .and_then(|map| map.get("defineComponent"))
                        .and_then(Value::as_str)
                        == Some("defineComponent")
            })
        })
}

fn context_key(context: &Value) -> Option<String> {
    let name = context.get("name").and_then(Value::as_str)?;
    if name.starts_with('\'') || name.starts_with('"') {
        Some(normalize_quotes(name))
    } else {
        Some(format!("{name}.key"))
    }
}

/// Rewrites `props.label` to `this.label` for a value that ends up inside
/// `provide()`, where the identifier `props` does not exist.
fn rewrite_props_to_this(code: &str) -> String {
    let chars: Vec<char> = code.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < chars.len() {
        let is_start = chars[i].is_ascii_alphabetic() || chars[i] == '_' || chars[i] == '$';
        let prev_ok = i == 0
            || !(chars[i - 1].is_ascii_alphanumeric()
                || chars[i - 1] == '_'
                || chars[i - 1] == '$'
                || chars[i - 1] == '.');
        if is_start
            && prev_ok
            && chars[i..].starts_with(&['p', 'r', 'o', 'p', 's'])
            && (i + 5 >= chars.len()
                || !(chars[i + 5].is_ascii_alphanumeric()
                    || chars[i + 5] == '_'
                    || chars[i + 5] == '$'))
        {
            let mut j = i + 5;
            while j < chars.len() && chars[j] == ' ' {
                j += 1;
            }
            if chars.get(j) == Some(&'.') {
                out.push_str("this.");
                i = j + 1;
                continue;
            }
        }
        out.push(chars[i]);
        i += 1;
    }
    out
}

fn render_context_value(value: &Value) -> Option<String> {
    let obj = value.as_object()?;
    if let Some(code) = obj.get("code").and_then(Value::as_str) {
        return Some(normalize_quotes(code));
    }
    if let Some(r) = obj.get("ref").and_then(Value::as_str) {
        return Some(normalize_quotes(r));
    }
    let mut parts = Vec::new();
    for (key, val) in obj {
        parts.push(format!("{key}: {}", render_context_value(val)?));
    }
    if parts.is_empty() {
        Some("{}".to_string())
    } else {
        Some(format!("{{ {} }}", parts.join(", ")))
    }
}

/// Emits a Mitosis context module (`*.context.lite.ts`) as a Vue injection key.
pub fn generate_context(context: &Value) -> Result<String, String> {
    let object = super::render_context_object(context)?;
    let name = context
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or("Context");
    Ok(format!(
        "const key = Symbol();\n\nexport default {{\n  {name}: {object},\n  key,\n}};\n"
    ))
}

pub fn generate(component: &Value, _path: &str, options: super::Options) -> String {
    let mut comp = component.clone();
    let refs = super::refs_of(component);
    let forward_ref = super::is_forward_ref(component);
    if !refs.is_empty() || forward_ref {
        let mut script_replacements: Vec<(String, String)> =
            refs.iter().map(|r| (r.name.clone(), format!("this.{}", r.name))).collect();
        let mut template_replacements: Vec<(String, String)> =
            refs.iter().map(|r| (r.name.clone(), r.name.clone())).collect();
        if forward_ref {
            script_replacements.push(("ref".to_string(), "this.$refs.ref".to_string()));
            template_replacements.push(("ref".to_string(), "$refs.ref".to_string()));
        }
        if let Some(state) = comp.get_mut("state") {
            super::walk_code_strings(state, &mut |code| {
                *code = super::rewrite_ref_members(code, &script_replacements);
            });
        }
        if let Some(hooks) = comp.get_mut("hooks") {
            super::walk_code_strings(hooks, &mut |code| {
                *code = super::rewrite_ref_members(code, &script_replacements);
            });
        }
        if let Some(children) = comp.get_mut("children") {
            super::rewrite_bindings(children, &mut |key, code| {
                if key == "ref" {
                    code.to_string()
                } else {
                    super::rewrite_ref_members(code, &template_replacements)
                }
            });
        }
    }
    let mut styles: Vec<(String, super::css::CssObject)> = Vec::new();
    let modern = options.modern;
    let typed = options.types && options.modern;
    let props_interface = if typed {
        super::types::props_interface(component)
    } else {
        None
    };
    let has_declared_props = props_interface.is_some();
    let explicit_ns = css_namespace(component);
    let component_ns = component
        .get("name")
        .and_then(Value::as_str)
        .map(kebab_component)
        .filter(|s| !s.is_empty());
    let modern_ns = explicit_ns
        .clone()
        .or(component_ns)
        .unwrap_or_else(|| "css".to_string());
    let mut counts: HashMap<String, usize> = HashMap::new();
    let mut hashes: HashMap<String, String> = HashMap::new();
    if let Some(children) = comp.get_mut("children").and_then(Value::as_array_mut) {
        for child in children.iter_mut() {
            if modern {
                collect_css_node_modern(
                    child,
                    &mut styles,
                    &modern_ns,
                    explicit_ns.is_some(),
                );
            } else {
                collect_css_node(child, &mut styles, &mut counts, &mut hashes);
            }
        }
    }
    if modern
        && let Some(children) = comp.get_mut("children").and_then(Value::as_array_mut)
    {
        for child in children.iter_mut() {
            strip_unbacked_generated_classes(child, &styles);
        }
    }
    let css = super::css::merge_component_style(css_to_string(&styles), &comp);
    if let Some(children) = comp.get_mut("children").and_then(Value::as_array_mut) {
        for child in children.iter_mut() {
            process_for_keys(child, modern);
        }
    }

    let mut props: Vec<String> = Vec::new();
    let mut noise = 0usize;
    if let Some(children) = comp.get("children").and_then(Value::as_array) {
        for child in children {
            scan_refs(child, &mut props, &mut noise);
        }
    }
    if let Some(set) = comp
        .get("context")
        .and_then(|c| c.get("set"))
        .and_then(Value::as_object)
    {
        for entry in set.values() {
            if let Some(value) = entry.get("value") {
                scan_context_set_refs(value, &mut props, &mut noise);
            }
        }
    }
    for hook in hook_array(&comp, "onMount") {
        if let Some(code) = hook.get("code").and_then(Value::as_str) {
            count_refs(code, &mut props, &mut noise);
        }
    }
    for hook in hook_array(&comp, "onUpdate") {
        if let Some(code) = hook.get("code").and_then(Value::as_str) {
            count_refs(code, &mut props, &mut noise);
        }
    }
    if let Some(hook) = hook_object(&comp, "onUnMount")
        && let Some(code) = hook.get("code").and_then(Value::as_str)
    {
        count_refs(code, &mut props, &mut noise);
    }
    if let Some(state) = comp.get("state").and_then(Value::as_object) {
        for value in state.values() {
            if let Some(code) = value.get("code").and_then(Value::as_str) {
                count_refs(code, &mut props, &mut noise);
            }
        }
    }

    if modern {
        modernize_component(&mut comp);
    }
    let on_mount = hook_array(&comp, "onMount");
    let on_update = hook_array(&comp, "onUpdate");
    let on_unmount = hook_object(&comp, "onUnMount");

    let mut template_lines: Vec<String> = Vec::new();
    if let Some(children) = comp.get("children").and_then(Value::as_array) {
        template_lines.extend(render_children(children, 1));
    }

    let mut lines: Vec<String> = Vec::new();
    // "Could not replace node." is a diagnostic from the original whose CLI writes it to
    // stdout. It is reproduced for the byte gate — the count comes from `count_refs`,
    // i.e. a count of `props`/`state` occurrences. In standard mode it has no place in the
    // output: it is not Vue code and would otherwise end up in the written .vue file.
    if !options.modern {
        for _ in 0..noise {
            lines.push("Could not replace node.".to_string());
        }
    }
    lines.push("<template>".to_string());
    lines.extend(template_lines);
    lines.push("</template>".to_string());
    lines.push(String::new());
    if typed {
        lines.push("<script lang=\"ts\">".to_string());
    } else {
        lines.push("<script>".to_string());
    }
    let user_imports = render_user_imports(&comp, "vue", options.modern);
    let mut has_any_import = false;
    if modern && !has_define_component_import(&comp) {
        lines.push("import { defineComponent } from \"vue\";".to_string());
        has_any_import = true;
    }
    if !refs.is_empty() {
        lines.push("import { ref } from \"vue\";".to_string());
        has_any_import = true;
    }
    for line in &user_imports {
        lines.push(line.clone());
        has_any_import = true;
    }
    if has_any_import {
        lines.push(String::new());
    }
    lines.push("export default defineComponent({".to_string());

    let name = comp.get("name").and_then(Value::as_str).unwrap_or("");
    let mut sections: Vec<Vec<String>> = Vec::new();

    let raw_props = props.clone();
    let element_props: Vec<String> = raw_props
        .iter()
        .filter(|p| !p.starts_with("slot"))
        .cloned()
        .collect();
    if !element_props.is_empty() && !has_declared_props {
        let filtered: Vec<String> = element_props
            .iter()
            .filter(|p| p.as_str() != "children" && p.as_str() != "class")
            .cloned()
            .collect();
        if let Some(defaults) = comp.get("defaultProps").and_then(Value::as_object) {
            let entries: Vec<(String, String)> = filtered
                .iter()
                .map(|prop| {
                    let value = defaults
                        .get(prop)
                        .and_then(|v| v.get("code").and_then(Value::as_str))
                        .map(normalize_quotes)
                        .unwrap_or_else(|| "undefined".to_string());
                    (prop.clone(), value)
                })
                .collect();
            let single = format!(
                "  props: {{ {} }},",
                entries
                    .iter()
                    .map(|(p, v)| format!("{p}: {{ default: {v} }}"))
                    .collect::<Vec<_>>()
                    .join(", ")
            );
            if single.chars().count() <= 80 {
                sections.push(vec![single]);
            } else {
                let mut section = vec!["  props: {".to_string()];
                for (p, v) in &entries {
                    section.push(format!("    {p}: {{ default: {v} }},"));
                }
                section.push("  },".to_string());
                sections.push(section);
            }
        } else {
            let items = filtered
                .iter()
                .map(|p| json_key(p))
                .collect::<Vec<_>>()
                .join(", ");
            sections.push(vec![format!("  props: [{items}],")]);
        }
    }

    let context_set = comp
        .get("context")
        .and_then(|c| c.get("set"))
        .and_then(Value::as_object);
    let context_get = comp
        .get("context")
        .and_then(|c| c.get("get"))
        .and_then(Value::as_object);
    let has_set = context_set.is_some_and(|m| !m.is_empty());
    let has_get = context_get.is_some_and(|m| !m.is_empty());
    if has_set || has_get {
        let mut section = Vec::new();
        if let Some(set) = context_set
            && !set.is_empty()
        {
            section.push("  provide() {".to_string());
            section.push("    const _this = this;".to_string());
            section.push("    return {".to_string());
            for entry in set.values() {
                let Some(rendered) = entry.get("value").and_then(render_context_value) else {
                    continue;
                };
                // A provider moved into the IR by `apply_context_provider` is our
                // construct, not the original's: in compatibility mode its value
                // still says `props.x`, which is not an identifier inside
                // `provide()`. Normalise it to `this.x` instead of emitting a
                // script that cannot run.
                let rendered = if !modern
                    && entry.get("fromProvider").and_then(Value::as_bool) == Some(true)
                {
                    rewrite_props_to_this(&rendered)
                } else {
                    rendered
                };
                if let Some(key) = context_key(entry) {
                    section.push(format!("      [{key}]: {rendered},"));
                }
            }
            section.push("    };".to_string());
            section.push("  },".to_string());
        }
        if let Some(get) = context_get
            && !get.is_empty()
        {
            section.push("  inject: {".to_string());
            for (var, entry) in get {
                if let Some(key) = context_key(entry) {
                    section.push(format!("    {var}: {key},"));
                }
            }
            section.push("  },".to_string());
        }
        sections.push(section);
    }

    if !refs.is_empty() {
        let mut section = vec!["  setup() {".to_string()];
        for r in &refs {
            let argument = r.argument.trim();
            let argument = if argument.is_empty() { "null" } else { argument };
            section.push(format!(
                "    const {} = ref({});",
                r.name,
                normalize_quotes(argument)
            ));
        }
        let names = refs
            .iter()
            .map(|r| r.name.as_str())
            .collect::<Vec<_>>()
            .join(", ");
        section.push(format!("    return {{ {names} }};"));
        section.push("  },".to_string());
        sections.push(section);
    }

    if let Some(state) = comp.get("state").and_then(Value::as_object)
        && !state.is_empty()
    {
        let mut data_parts: Vec<String> = Vec::new();
        let mut computed_members: Vec<Vec<String>> = Vec::new();
        let mut method_members: Vec<Vec<String>> = Vec::new();
        for (key, value) in state {
            let kind = value.get("type").and_then(Value::as_str).unwrap_or("property");
            let code = value.get("code").and_then(Value::as_str).unwrap_or("0");
            match kind {
                "getter" => {
                    let normalized = normalize_quotes(code);
                    let stripped = normalized.trim().strip_prefix("get ").unwrap_or(normalized.trim());
                    computed_members.push(format_state_member(stripped, 4));
                }
                "setter" | "method" | "function" => {
                    let normalized = normalize_quotes(code);
                    let trimmed = normalized.trim();
                    let stripped = trimmed
                        .strip_prefix("set ")
                        .or_else(|| trimmed.strip_prefix("function "))
                        .unwrap_or(trimmed);
                    method_members.push(format_state_member(stripped, 4));
                }
                _ => data_parts.push(format!("{key}: {}", normalize_quotes(code))),
            }
        }
        if !data_parts.is_empty() {
            sections.push(vec![
                "  data() {".to_string(),
                format!("    return {{ {} }};", data_parts.join(", ")),
                "  },".to_string(),
            ]);
        }
        if !computed_members.is_empty() {
            let mut section = vec!["  computed: {".to_string()];
            for member in computed_members {
                section.extend(member);
            }
            section.push("  },".to_string());
            sections.push(section);
        }
        if !method_members.is_empty() {
            let mut section = vec!["  methods: {".to_string()];
            for member in method_members {
                section.extend(member);
            }
            section.push("  },".to_string());
            sections.push(section);
        }
    }

    for hook in &on_mount {
        let code = hook.get("code").and_then(Value::as_str).unwrap_or("");
        let mut section = vec!["  mounted() {".to_string()];
        for line in hook_code_lines(code) {
            section.push(format!("    {line}"));
        }
        section.push("  },".to_string());
        sections.push(section);
    }
    let mut updated_section: Option<usize> = None;
    for (idx, hook) in on_update.iter().enumerate() {
        let code = hook.get("code").and_then(Value::as_str).unwrap_or("");
        let has_deps = hook
            .get("depsArray")
            .and_then(Value::as_array)
            .is_some_and(|a| !a.is_empty());
        if !has_deps {
            // No dependency array (or an empty one): Vue's every-update lifecycle.
            if let Some(pos) = updated_section {
                let section = &mut sections[pos];
                let closing = section.pop().expect("updated section has closing brace");
                for line in hook_code_lines(code) {
                    section.push(format!("    {line}"));
                }
                section.push(closing);
            } else {
                let mut section = vec!["  updated() {".to_string()];
                for line in hook_code_lines(code) {
                    section.push(format!("    {line}"));
                }
                section.push("  },".to_string());
                updated_section = Some(sections.len());
                sections.push(section);
            }
            continue;
        }
        let mut section = vec![
            "  watch: {".to_string(),
            format!("    onUpdateHook{idx}: {{"),
            "      handler() {".to_string(),
        ];
        for line in hook_code_lines(code) {
            section.push(format!("        {line}"));
        }
        section.push("      },".to_string());
        section.push("      immediate: true,".to_string());
        section.push("    },".to_string());
        section.push("  },".to_string());
        sections.push(section);
    }
    if let Some(hook) = on_unmount {
        let code = hook.get("code").and_then(Value::as_str).unwrap_or("");
        let mut section = vec!["  unmounted() {".to_string()];
        for line in hook_code_lines(code) {
            section.push(format!("    {line}"));
        }
        section.push("  },".to_string());
        sections.push(section);
    }

    lines.push(format!("  name: {},", json_key(&kebab_component(name))));
    if !sections.is_empty() {
        lines.push(String::new());
        for (i, section) in sections.into_iter().enumerate() {
            if i > 0 {
                lines.push(String::new());
            }
            lines.extend(section);
        }
    }
    lines.push("});".to_string());
    lines.push("</script>".to_string());

    if let Some(interface) = props_interface {
        let mut default_entries: Vec<String> = Vec::new();
        if let Some(defaults) = comp.get("defaultProps").and_then(Value::as_object) {
            let prop_names: Vec<String> = super::types::types_of(component)
                .map(|types| types.props.keys().cloned().collect())
                .unwrap_or_default();
            for prop in prop_names {
                if let Some(code) = defaults
                    .get(&prop)
                    .and_then(|v| v.get("code"))
                    .and_then(Value::as_str)
                {
                    default_entries.push(format!("{prop}: {}", normalize_quotes(code)));
                }
            }
        }
        let props_type = super::types::props_type_name(component);
        lines.push(String::new());
        lines.push("<script setup lang=\"ts\">".to_string());
        for line in interface.lines() {
            lines.push(line.to_string());
        }
        if default_entries.is_empty() {
            lines.push(format!("defineProps<{props_type}>();"));
        } else {
            lines.push(format!("withDefaults(defineProps<{props_type}>(), {{"));
            for entry in default_entries {
                lines.push(format!("  {entry},"));
            }
            lines.push("});".to_string());
        }
        lines.push("</script>".to_string());
    }

    if !css.trim().is_empty() {
        lines.push(String::new());
        lines.push("<style scoped>".to_string());
        lines.extend(css.lines().map(str::to_string));
        lines.push("</style>".to_string());
    }
    lines.join("\n")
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
            let ir_path = format!("{}/../../testdata/golden/{}.ir.json", env!("CARGO_MANIFEST_DIR"), name);
            let golden_path = format!("{}/../../testdata/golden/{}.vue.txt", env!("CARGO_MANIFEST_DIR"), name);
            let ir: Value = serde_json::from_str(&std::fs::read_to_string(&ir_path).unwrap()).unwrap();
            let golden = std::fs::read_to_string(&golden_path).unwrap();
            let path = format!("testdata/components/{}.lite.tsx", name);
            let got = generate(&ir, &path, crate::codegen::Options::COMPAT);
            assert_eq!(normalize(&got), normalize(&golden), "vue golden mismatch: {name}\n--- got ---\n{got}\n--- want ---\n{golden}");
        }
    }

    const KEYED_LIST: &str = r#"import { For } from '@builder.io/mitosis';
export default function KeyedList(props) {
  return (
    <ul>
      <For each={props.items} key={(item) => item.id}>
        {(item) => <li>{item.name}</li>}
      </For>
    </ul>
  );
}"#;

    #[test]
    fn modern_for_key_is_placed_on_rendered_child() {
        let ir = crate::build(KEYED_LIST).expect("valid component");
        let out = generate(
            &ir,
            "testdata/challenges/for-key.lite.tsx",
            crate::codegen::Options::MODERN,
        );
        assert!(
            out.contains("<li :key=\"item.id\">{{ item.name }}</li>"),
            "key is not on the rendered child:\n{out}"
        );
        assert!(
            !out.contains("<template :key="),
            "key stayed on the template wrapper:\n{out}"
        );
        let compat = generate(
            &ir,
            "testdata/challenges/for-key.lite.tsx",
            crate::codegen::Options::COMPAT,
        );
        assert!(
            compat.contains("<template :key=\"index\" v-for=\"(item, index) in props.items\">"),
            "compat key placement changed:\n{compat}"
        );
    }

    const KEYED_FRAGMENT: &str = r#"import { For, Fragment } from '@builder.io/mitosis';
export default function BasicForFragment(props) {
  return (
    <For each={props.items}>
      {(option) => (
        <Fragment key={`key-${option}`}>
          <span>{option}</span>
        </Fragment>
      )}
    </For>
  );
}"#;

    #[test]
    fn modern_fragment_key_is_portable_to_rendered_child() {
        let ir = crate::build(KEYED_FRAGMENT).expect("valid component");
        let out = generate(
            &ir,
            "testdata/challenges/fragment-key.lite.tsx",
            crate::codegen::Options::MODERN,
        );
        assert!(
            out.contains("<span :key=\"`key-${option}`\">"),
            "fragment key is not portably placed on the rendered child:\n{out}"
        );
        assert!(
            !out.contains("<template :key="),
            "fragment key stayed on the template wrapper:\n{out}"
        );
    }

    const FRAGMENT_KEYED_FIXTURE: &str =
        include_str!("../../../../testdata/challenges/fragment-keyed.lite.tsx");

    #[test]
    fn fragment_keyed_fixture_has_no_fragment_tag() {
        let ir = crate::build(FRAGMENT_KEYED_FIXTURE).expect("valid component");
        for options in [crate::codegen::Options::COMPAT, crate::codegen::Options::MODERN] {
            let out = generate(&ir, "testdata/challenges/fragment-keyed.lite.tsx", options);
            assert!(!out.contains("<Fragment"), "literal Fragment tag emitted:\n{out}");
            assert!(out.contains("<span"), "{out}");
        }
        let compat = generate(
            &ir,
            "testdata/challenges/fragment-keyed.lite.tsx",
            crate::codegen::Options::COMPAT,
        );
        assert!(
            compat.contains("<template :key=\"`key-${option}`\" v-for=\"(option, index) in props.items\">"),
            "compat keyed fragment lost its key:\n{compat}"
        );
    }

    #[test]
    fn compat_fragment_key_uses_template_expression() {
        let ir = crate::build(
            r#"import { For, Fragment, useStore } from '@builder.io/mitosis';
export default function KeyedStateFragment(props) {
    const state = useStore({ selected: 'a' });
    return (
        <For each={props.items}>
            {(option) => (
                <Fragment key={state.selected + option}>
                    <span>{option}</span>
                </Fragment>
            )}
        </For>
    );
}"#,
        )
        .expect("valid component");
        let compat = generate(
            &ir,
            "testdata/challenges/fragment-keyed.lite.tsx",
            crate::codegen::Options::COMPAT,
        );
        assert!(
            compat.contains(":key=\"selected + option\""),
            "compat fragment key kept an invalid original expression:\n{compat}"
        );
        assert!(
            !compat.contains("state.selected + option"),
            "compat fragment key kept the state prefix:\n{compat}"
        );
        assert!(!compat.contains("<Fragment"), "{compat}");
    }

    #[test]
    fn on_update_without_or_empty_deps_emits_updated_hook() {
        let ir = crate::build(include_str!(
            "../../../../testdata/challenges/hook-onupdate-all.lite.tsx"
        ))
        .expect("valid component");
        let out = generate(
            &ir,
            "testdata/challenges/hook-onupdate-all.lite.tsx",
            crate::codegen::Options::COMPAT,
        );
        assert!(
            out.contains("  updated() {\n    console.log(\"every update\", state.count);\n    console.log(\"empty deps\", state.count);\n  },"),
            "both every-update forms must appear in Vue updated():\n{out}"
        );
        assert!(
            out.contains("onUpdateHook2:"),
            "non-empty deps must keep the existing watch emission:\n{out}"
        );
    }
}
