//! IR → Svelte. Reference: testdata/golden/<name>.svelte.txt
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

/// Lifts a `key` from the first child of a `For` into the loop scope.
/// Svelte writes the key into the `{#each}` line, not as an attribute.
fn process_for_keys(node: &mut Value, modern: bool) {
    if node.get("name").and_then(Value::as_str) == Some("For") {
        if !modern
            && let Some(bindings) = node.get_mut("bindings").and_then(Value::as_object_mut)
        {
            bindings.remove("key");
        }
        let mut key_code: Option<String> = None;
        if let Some(first) = node
            .get_mut("children")
            .and_then(Value::as_array_mut)
            .and_then(|a| a.first_mut())
        {
            if let Some(bindings) = first.get_mut("bindings").and_then(Value::as_object_mut)
                && let Some(k) = bindings.remove("key")
            {
                key_code = k.get("code").and_then(Value::as_str).map(str::to_string);
            }
            if key_code.is_none()
                && let Some(props) = first.get_mut("properties").and_then(Value::as_object_mut)
                && let Some(v) = props.remove("key")
            {
                key_code = v.as_str().map(str::to_string);
            }
        }
        if let Some(code) = key_code
            && let Some(bindings) = node.get_mut("bindings").and_then(Value::as_object_mut)
        {
            bindings.insert(
                "key".to_string(),
                serde_json::json!({
                    "bindingType": "expression",
                    "code": code,
                    "type": "single"
                }),
            );
        }
    }
    if let Some(children) = node.get_mut("children").and_then(Value::as_array_mut) {
        for child in children {
            process_for_keys(child, modern);
        }
    }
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

fn is_event_key(key: &str) -> bool {
    key.starts_with("on") && key.chars().nth(2).is_some_and(|c| c.is_ascii_uppercase())
}

fn strip_props(code: &str) -> String {
    let mut out = String::new();
    let chars: Vec<char> = code.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let is_start = chars[i].is_ascii_alphabetic() || chars[i] == '_' || chars[i] == '$';
        let prev_ok = i == 0 || !(chars[i - 1].is_ascii_alphanumeric() || chars[i - 1] == '_' || chars[i - 1] == '$');
        if is_start
            && prev_ok
            && chars[i..].starts_with(&['p', 'r', 'o', 'p', 's'])
            && (i + 5 >= chars.len()
                || !(chars[i + 5].is_ascii_alphanumeric() || chars[i + 5] == '_' || chars[i + 5] == '$'))
        {
            let mut j = i + 5;
            while j < chars.len() && chars[j] == ' ' {
                j += 1;
            }
            if j < chars.len() && chars[j] == '.' {
                i = j + 1;
                continue;
            }
        }
        out.push(chars[i]);
        i += 1;
    }
    out
}

fn replace_getter_refs(code: &str, getters: &[String]) -> String {
    let chars: Vec<char> = code.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < chars.len() {
        let is_start = chars[i].is_ascii_alphabetic() || chars[i] == '_' || chars[i] == '$';
        let prev_ok = i == 0
            || !(chars[i - 1].is_ascii_alphanumeric()
                || chars[i - 1] == '_'
                || chars[i - 1] == '$');
        if is_start
            && prev_ok
            && chars[i..].starts_with(&['s', 't', 'a', 't', 'e'])
            && (i + 5 >= chars.len()
                || !(chars[i + 5].is_ascii_alphanumeric()
                    || chars[i + 5] == '_'
                    || chars[i + 5] == '$'))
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
                while j < chars.len()
                    && (chars[j].is_ascii_alphanumeric()
                        || chars[j] == '_'
                        || chars[j] == '$')
                {
                    j += 1;
                }
                let prop: String = chars[start..j].iter().collect();
                if getters.contains(&prop) {
                    out.push_str(&prop);
                    out.push_str("()");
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

fn strip_state_refs(code: &str) -> String {
    let chars: Vec<char> = code.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < chars.len() {
        let is_start = chars[i].is_ascii_alphabetic() || chars[i] == '_' || chars[i] == '$';
        let prev_ok = i == 0
            || (!(chars[i - 1].is_ascii_alphanumeric()
                || chars[i - 1] == '_'
                || chars[i - 1] == '$')
                && chars[i - 1] != '.');
        if is_start
            && prev_ok
            && chars[i..].starts_with(&['s', 't', 'a', 't', 'e'])
            && (i + 5 >= chars.len()
                || !(chars[i + 5].is_ascii_alphanumeric()
                    || chars[i + 5] == '_'
                    || chars[i + 5] == '$'))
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
                i = j;
                continue;
            }
        }
        out.push(chars[i]);
        i += 1;
    }
    out
}

fn transform_code(code: &str, getters: &[String]) -> String {
    normalize_quotes(&replace_getter_refs(&strip_props(code), getters))
}

fn transform_code_modern(code: &str, getters: &[String]) -> String {
    let transformed = replace_getter_refs(&strip_props(code), getters);
    normalize_quotes(&strip_state_refs(&transformed))
}

fn transform_component_modern(value: &mut Value, getters: &[String]) {
    match value {
        Value::Object(map) => {
            for (key, val) in map.iter_mut() {
                if key == "properties" || key == "defaultProps" {
                    continue;
                }
                if (key == "code" || key == "deps")
                    && let Value::String(code) = val {
                        *code = transform_code_modern(code, getters);
                        continue;
                    }
                if key == "depsArray" {
                    if let Value::Array(items) = val {
                        for item in items {
                            if let Value::String(code) = item {
                                *code = transform_code_modern(code, getters);
                            }
                        }
                    }
                    continue;
                }
                transform_component_modern(val, getters);
            }
        }
        Value::Array(items) => {
            for item in items {
                transform_component_modern(item, getters);
            }
        }
        _ => {}
    }
}

fn scan_props_code(code: &str, props: &mut Vec<String>) {
    let chars: Vec<char> = code.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let is_start = chars[i].is_ascii_alphabetic() || chars[i] == '_' || chars[i] == '$';
        let prev_ok = i == 0
            || !(chars[i - 1].is_ascii_alphanumeric()
                || chars[i - 1] == '_'
                || chars[i - 1] == '$');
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
            if j < chars.len() && chars[j] == '.' {
                j += 1;
                while j < chars.len() && chars[j] == ' ' {
                    j += 1;
                }
                let start = j;
                while j < chars.len()
                    && (chars[j].is_ascii_alphanumeric()
                        || chars[j] == '_'
                        || chars[j] == '$')
                {
                    j += 1;
                }
                if j > start {
                    let prop: String = chars[start..j].iter().collect();
                    if prop != "children"
                        && !prop.starts_with("slot")
                        && !props.contains(&prop)
                    {
                        props.push(prop);
                    }
                    i = j;
                    continue;
                }
            }
        }
        i += 1;
    }
}

fn scan_props(node: &Value, props: &mut Vec<String>) {
    if let Some(b) = bindings(node) {
        for (_key, val) in b {
            if let Some(code) = val.get("code").and_then(Value::as_str) {
                scan_props_code(code, props);
            }
        }
    }
    for child in node_children(node) {
        scan_props(child, props);
    }
}

/// Context values live outside the node tree, so a provider that moved its
/// `value` into `context.set` would otherwise lose its prop declarations.
fn scan_props_value(value: &Value, props: &mut Vec<String>) {
    match value {
        Value::Object(map) => {
            for (key, val) in map {
                if key == "code" {
                    if let Value::String(code) = val {
                        scan_props_code(code, props);
                    }
                    continue;
                }
                scan_props_value(val, props);
            }
        }
        Value::Array(items) => {
            for item in items {
                scan_props_value(item, props);
            }
        }
        _ => {}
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

fn hook_lines(code: &str, getters: &[String]) -> Vec<String> {
    let mut trimmed = normalize_quotes(&transform_code(code, getters));
    let trimmed_str = trimmed.trim_end().to_string();
    trimmed = trimmed_str;
    if !trimmed.is_empty() && !trimmed.ends_with(';') && !trimmed.ends_with('}') {
        trimmed.push(';');
    }
    trimmed.lines().map(str::to_string).collect()
}

fn is_slot_code(code: &str) -> bool {
    code == "props.children" || code == "$$slots.default" || code == "children"
}

fn is_slot_node(node: &Value) -> bool {
    node_name(node) == "Slot" || binding_code(node, "_text").is_some_and(is_slot_code)
}

fn render_slot(node: &Value, level: usize, getters: &[String]) -> Vec<String> {
    let p = pad(level);
    let name_attr = properties(node)
        .and_then(|p| p.get("name"))
        .and_then(Value::as_str)
        .or_else(|| binding_code(node, "name"));
    let children = node_children(node);
    if children.is_empty() {
        return match name_attr {
            Some(name) => vec![format!("{p}<slot name=\"{name}\" />")],
            None => vec![format!("{p}<slot />")],
        };
    }
    let inner: String = children
        .iter()
        .map(|child| render_node(child, 0, getters).join(""))
        .collect();
    match name_attr {
        Some(name) => vec![format!("{p}<slot name=\"{name}\">{inner}</slot>")],
        None => vec![format!("{p}<slot >{inner}</slot >")],
    }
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

fn render_context_scalar(value: &Value) -> Option<String> {
    let obj = value.as_object()?;
    if let Some(code) = obj.get("code").and_then(Value::as_str) {
        return Some(normalize_quotes(code));
    }
    if let Some(r) = obj.get("ref").and_then(Value::as_str) {
        return Some(normalize_quotes(r));
    }
    let mut parts = Vec::new();
    for (key, val) in obj {
        parts.push(format!("{key}: {}", render_context_scalar(val)?));
    }
    if parts.is_empty() {
        Some("{}".to_string())
    } else {
        Some(format!("{{ {}, }}", parts.join(", ")))
    }
}

fn context_value_entries(value: &Value) -> Option<Vec<String>> {
    let obj = value.as_object()?;
    if obj.contains_key("code") || obj.contains_key("ref") {
        return None;
    }
    let mut lines = Vec::new();
    for (key, val) in obj {
        lines.push(format!("{key}: {}", render_context_scalar(val)?));
    }
    Some(lines)
}

fn pad(level: usize) -> String {
    "  ".repeat(level)
}

fn is_void_tag(name: &str) -> bool {
    matches!(
        name,
        "area" | "base" | "br" | "col" | "embed" | "hr" | "img" | "input" | "link" | "meta"
            | "param" | "source" | "track" | "wbr"
    )
}

fn is_block_tag(name: &str) -> bool {
    matches!(
        name,
        "div" | "p" | "h1" | "h2" | "h3" | "h4" | "h5" | "h6" | "ul" | "ol" | "li" | "form"
            | "section" | "article" | "header" | "footer" | "nav" | "main" | "table" | "thead"
            | "tbody" | "tr" | "td" | "th" | "blockquote" | "pre"
    )
}

fn is_text_node(node: &Value) -> bool {
    properties(node)
        .and_then(|p| p.get("_text"))
        .is_some_and(Value::is_string)
        || bindings(node).is_some_and(|b| b.contains_key("_text"))
}

fn is_block_child(node: &Value) -> bool {
    if is_text_node(node) {
        return false;
    }
    let name = node_name(node);
    is_block_tag(name) || matches!(name, "Show" | "For")
}

fn render_node(node: &Value, level: usize, getters: &[String]) -> Vec<String> {
    let p = pad(level);
    let name = node_name(node);
    if name == "Fragment" {
        let mut lines = Vec::new();
        for child in node_children(node) {
            lines.extend(render_node(child, level, getters));
        }
        return lines;
    }
    if name == "Slot" {
        return render_slot(node, level, getters);
    }
    if name == "For" {
        let each = transform_code(binding_code(node, "each").unwrap_or(""), getters);
        let for_name = node
            .get("scope")
            .and_then(|s| s.get("forName"))
            .and_then(Value::as_str)
            .unwrap_or("item");
        let index_name = node
            .get("scope")
            .and_then(|s| s.get("indexName"))
            .and_then(Value::as_str);
        let args = if let Some(idx) = index_name {
            format!("{for_name}, {idx}")
        } else {
            for_name.to_string()
        };
        let key = binding_code(node, "key");
        let key_suffix = key
            .map(|k| format!(" ({})", transform_code(k, getters)))
            .unwrap_or_default();
        let mut lines = vec![format!("{p}{{#each {each} as {args}{key_suffix}}}")];
        for child in node_children(node) {
            lines.extend(render_node(child, level + 1, getters));
        }
        lines.push(format!("{p}{{/each}}"));
        return lines;
    }
    if name == "Show" {
        let when = transform_code(binding_code(node, "when").unwrap_or(""), getters);
        let mut lines = vec![format!("{p}{{#if {when}}}")];
        for child in node_children(node) {
            lines.extend(render_node(child, level + 1, getters));
        }
        if let Some(alt) = node.get("meta").and_then(|m| m.get("else")) {
            lines.push(format!("{p}{{:else}}"));
            lines.extend(render_node(alt, level + 1, getters));
        }
        lines.push(format!("{p}{{/if}}"));
        return lines;
    }
    if let Some(text) = properties(node)
        .and_then(|p| p.get("_text"))
        .and_then(Value::as_str)
        && !text.is_empty()
    {
        return vec![format!("{p}{text}")];
    }
    if let Some(code) = binding_code(node, "_text")
        && !code.is_empty()
    {
        if is_slot_code(code) {
            return vec![format!("{p}<slot />")];
        }
        return vec![format!(
            "{p}{{{}}}",
            normalize_quotes(&transform_code(code, getters))
        )];
    }

    // Detect simple input bind value pattern.
    let mut bind_value: Option<String> = None;
    if bindings(node).is_some_and(|b| b.contains_key("value") && b.contains_key("onChange")) {
        let value_code = binding_code(node, "value").unwrap_or("");
        bind_value = Some(transform_code(value_code, getters));
    }

    let mut props_attrs: Vec<String> = Vec::new();
    if let Some(p) = properties(node) {
        for (key, value) in p {
            if key == "_text" || key == "className" || key.starts_with('$') {
                continue;
            }
            let s = match value {
                Value::String(s) => s.clone(),
                other => other.to_string(),
            };
            props_attrs.push(format!("{key}=\"{s}\""));
        }
    }

    let mut event_data: Option<(String, String, Vec<String>)> = None;
    let mut other_bindings: Vec<String> = Vec::new();
    if let Some(b) = bindings(node) {
        for (key, val) in b {
            if key == "_text" || key == "css" || key == "when" || key == "each" {
                continue;
            }
            if bind_value.is_some()
                && (key == "value" || key == "onChange" || key == "onInput")
            {
                continue;
            }
            if val.get("type").and_then(Value::as_str) == Some("spread") {
                continue;
            }
            if key == "ref" {
                let code = val.get("code").and_then(Value::as_str).unwrap_or("");
                other_bindings.push(format!("bind:this={{{}}}", transform_code(code, getters)));
                continue;
            }
            if key == "bind:value" {
                let code = val.get("code").and_then(Value::as_str).unwrap_or("");
                other_bindings.push(format!("bind:value={{{}}}", transform_code(code, getters)));
                continue;
            }
            if is_event_key(key) {
                let event = key[2..].to_lowercase();
                let code = val.get("code").and_then(Value::as_str).unwrap_or("");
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
                let mut body = transform_code(code, getters).trim().to_string();
                if !body.ends_with(';') {
                    body.push(';');
                }
                event_data = Some((event, format!("({}) => {{", args.join(", ")), vec![body]));
            } else if key == "style" {
                let code = val.get("code").and_then(Value::as_str).unwrap_or("");
                let transformed = transform_code(code, getters);
                if let Some(css_template) = super::css::style_object_to_css_template(&transformed)
                {
                    other_bindings.push(format!("style={{`{css_template}`}}"));
                } else {
                    other_bindings.push(format!("style={{{transformed}}}"));
                }
            } else {
                let code = val.get("code").and_then(Value::as_str).unwrap_or("");
                other_bindings.push(format!("{key}={{{}}}", transform_code(code, getters)));
            }
        }
    }
    if let Some(v) = bind_value {
        other_bindings.insert(0, format!("bind:value={{{v}}}"));
    }

    if let Some((event, header, body_lines)) = event_data {
        let mut lines = vec![format!("{p}<{name}")];
        for attr in props_attrs.iter().chain(other_bindings.iter()) {
            lines.push(format!("{}{}", pad(level + 1), attr));
        }
        lines.push(format!("{}on:{event}={{{header}", pad(level + 1)));
        for body in &body_lines {
            for body_line in body.lines() {
                lines.push(format!("{}{}", pad(level + 2), body_line.trim()));
            }
        }
        let children = node_children(node);
        if is_void_tag(name) {
            lines.push(format!("{}{}", pad(level + 1), "}}"));
            lines.push(format!("{}/>", p));
            return lines;
        }
        let multiline_text = children.len() == 1
            && properties(&children[0])
                .and_then(|p| p.get("_text"))
                .and_then(Value::as_str)
                .is_some_and(|t| t.contains('\n'));
        if multiline_text {
            let text = properties(&children[0])
                .and_then(|p| p.get("_text"))
                .and_then(Value::as_str)
                .unwrap_or("")
                .trim();
            lines.push(format!("{}{}", pad(level + 1), "}}"));
            lines.push(format!("{p}>"));
            for tl in text.lines() {
                lines.push(format!("{}{}", pad(level + 1), tl.trim()));
            }
            lines.push(format!("{p}</{name}>"));
            return lines;
        }
        let mut content = String::new();
        for child in children {
            let block = render_node(child, level + 1, getters);
            let child_pad = pad(level + 1);
            for (idx, line) in block.iter().enumerate() {
                if idx == 0 {
                    content.push_str(line.strip_prefix(&child_pad).unwrap_or(line));
                } else {
                    content.push(' ');
                    content.push_str(line.trim());
                }
            }
        }
        lines.push(format!("{}{}>{}</{}", pad(level + 1), "}}", content, name));
        lines.push(format!("{p}>"));
        return lines;
    }

    let mut all_attrs: Vec<String> = props_attrs;
    all_attrs.extend(other_bindings);
    let attr_join = if all_attrs.is_empty() {
        String::new()
    } else {
        format!(" {}", all_attrs.join(" "))
    };

    if is_void_tag(name) {
        return vec![format!("{p}<{name}{attr_join} />")];
    }

    let children = node_children(node);
    if children.is_empty() {
        return vec![format!("{p}<{name}{attr_join}></{name}>")];
    }
    let child_blocks: Vec<Vec<String>> = children
        .iter()
        .map(|child| render_node(child, level + 1, getters))
        .collect();
    let has_newline_text = |node: &Value| {
        properties(node)
            .and_then(|p| p.get("_text"))
            .and_then(Value::as_str)
            .is_some_and(|t| t.contains('\n'))
    };
    let all_inline_single = children
        .iter()
        .all(|c| !is_block_child(c) && !has_newline_text(c))
        && child_blocks.iter().all(|b| b.len() == 1);
    if all_inline_single {
        let child_pad = pad(level + 1);
        let mut joined = String::new();
        for block in &child_blocks {
            joined.push_str(block[0].strip_prefix(&child_pad).unwrap_or(&block[0]));
        }
        let one = format!("{p}<{name}{attr_join}>{joined}</{name}>");
        if one.len() <= 80 {
            return vec![one];
        }
    }
    let has_direct_special = children
        .iter()
        .any(|c| matches!(node_name(c), "Show" | "For"));
    let child_pad = pad(level + 1);
    if !has_direct_special
        && !children.iter().any(has_newline_text)
        && child_blocks.iter().all(|b| b.len() == 1)
    {
        let mut joined = String::new();
        for block in &child_blocks {
            joined.push_str(block[0].strip_prefix(&child_pad).unwrap_or(&block[0]));
        }
        let one = format!("{p}<{name}{attr_join}>{joined}</{name}>");
        if one.len() <= 80 {
            return vec![one];
        }
    }
    if !is_block_tag(name) && has_direct_special {
        let mut lines = vec![format!("{p}<{name}{attr_join}>")];
        for block in child_blocks {
            lines.extend(block);
        }
        if let Some(last) = lines.last_mut() {
            last.push_str(&format!("</{name}"));
        }
        lines.push(format!("{p}>"));
        return lines;
    }
    if !is_block_tag(name) {
        let mut lines = vec![format!("{p}<{name}{attr_join}")];
        let child_pad = pad(level + 1);
        let mut first_child = true;
        for block in child_blocks {
            if block.is_empty() {
                continue;
            }
            if first_child {
                let first = block[0].strip_prefix(&child_pad).unwrap_or(&block[0]);
                lines.push(format!("{}>{}", child_pad, first));
                for l in block.iter().skip(1) {
                    lines.push(l.clone());
                }
                first_child = false;
            } else {
                let first = block[0].strip_prefix(&child_pad).unwrap_or(&block[0]);
                if let Some(last) = lines.last_mut() {
                    last.push_str(first);
                }
                for l in block.iter().skip(1) {
                    lines.push(l.clone());
                }
            }
        }
        if let Some(last) = lines.last_mut() {
            last.push_str(&format!("</{name}"));
        }
        lines.push(format!("{p}>"));
        return lines;
    }
    let mut lines = vec![format!("{p}<{name}{attr_join}>")];
    let child_pad = pad(level + 1);
    let mut prev_inline = false;
    let mut prev_show = false;
    for (child, block) in children.iter().zip(child_blocks) {
        let inline = !is_block_child(child);
        let slot_after_show = prev_show && is_slot_node(child);
        if (inline && prev_inline) || slot_after_show {
            if !block.is_empty() {
                let first = block[0].strip_prefix(&child_pad).unwrap_or(&block[0]);
                if let Some(last) = lines.last_mut() {
                    last.push_str(first);
                }
                for l in block.iter().skip(1) {
                    lines.push(l.clone());
                }
            }
        } else {
            lines.extend(block);
        }
        prev_inline = inline;
        prev_show = node_name(child) == "Show";
    }
    lines.push(format!("{p}</{name}>"));
    lines
}

fn state_kind(val: &Value) -> &str {
    val.get("type").and_then(Value::as_str).unwrap_or("property")
}

/// Emits a Mitosis context module (`*.context.lite.ts`) as a Svelte context key.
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
    let modern = options.modern;
    let typed = options.types && options.modern;
    let mut comp = component.clone();
    let mut styles: Vec<(String, super::css::CssObject)> = Vec::new();
    let mut counts: HashMap<String, usize> = HashMap::new();
    let mut hashes: HashMap<String, String> = HashMap::new();
    if let Some(children) = comp.get_mut("children").and_then(Value::as_array_mut) {
        for child in children.iter_mut() {
            collect_css_node(child, &mut styles, &mut counts, &mut hashes);
        }
    }
    let css = super::css::merge_component_style(css_to_string(&styles), &comp);
    if let Some(children) = comp.get_mut("children").and_then(Value::as_array_mut) {
        for child in children.iter_mut() {
            process_for_keys(child, modern);
        }
    }

    let mut props: Vec<String> = Vec::new();
    if let Some(children) = comp.get("children").and_then(Value::as_array) {
        for child in children {
            scan_props(child, &mut props);
        }
    }
    if let Some(set) = comp
        .get("context")
        .and_then(|c| c.get("set"))
        .and_then(Value::as_object)
    {
        for entry in set.values() {
            if let Some(value) = entry.get("value") {
                scan_props_value(value, &mut props);
            }
        }
    }
    let getters: Vec<String> = comp
        .get("state")
        .and_then(Value::as_object)
        .map(|s| {
            s.iter()
                .filter(|(_, v)| state_kind(v) == "getter")
                .map(|(k, _)| k.clone())
                .collect()
        })
        .unwrap_or_default();
    {
        let on_mount = hook_array(&comp, "onMount");
        let on_update = hook_array(&comp, "onUpdate");
        let on_unmount = hook_object(&comp, "onUnMount");
        for hook in &on_mount {
            if let Some(code) = hook.get("code").and_then(Value::as_str) {
                scan_props_code(code, &mut props);
            }
        }
        for hook in &on_update {
            if let Some(code) = hook.get("code").and_then(Value::as_str) {
                scan_props_code(code, &mut props);
            }
        }
        if let Some(hook) = on_unmount
            && let Some(code) = hook.get("code").and_then(Value::as_str)
        {
            scan_props_code(code, &mut props);
        }
    }
    let refs = super::refs_of(&comp);
    let forward_ref = super::is_forward_ref(&comp);
    if !refs.is_empty() || forward_ref {
        let mut replacements: Vec<(String, String)> =
            refs.iter().map(|r| (r.name.clone(), r.name.clone())).collect();
        if forward_ref {
            replacements.push(("ref".to_string(), "ref".to_string()));
        }
        super::walk_code_strings(&mut comp, &mut |code| {
            *code = super::rewrite_ref_members(code, &replacements);
        });
    }
    if modern {
        transform_component_modern(&mut comp, &getters);
    } else if let Some(set) = comp
        .get_mut("context")
        .and_then(Value::as_object_mut)
        .and_then(|c| c.get_mut("set"))
    {
        // In compatibility mode the node bindings already lose `props.`; a
        // context value is not a node, so it needs the same rewrite or the
        // emitted script references an identifier that does not exist.
        super::walk_code_strings(set, &mut |code| {
            *code = transform_code(code, &getters);
        });
    }
    let has_refs = !refs.is_empty() || forward_ref;
    let state = comp.get("state").and_then(Value::as_object);
    let has_state = state.is_some_and(|s| !s.is_empty());
    let on_mount = hook_array(&comp, "onMount");
    let on_update = hook_array(&comp, "onUpdate");
    let on_unmount = hook_object(&comp, "onUnMount");
    let has_update_without_deps = on_update.iter().any(|h| {
        h.get("depsArray")
            .and_then(Value::as_array)
            .map(|a| a.is_empty())
            .unwrap_or(true)
    });
    let has_hooks =
        !on_mount.is_empty() || !on_update.is_empty() || on_unmount.is_some();
    let default_props = comp.get("defaultProps").and_then(Value::as_object);
    let context_get = comp
        .get("context")
        .and_then(|c| c.get("get"))
        .and_then(Value::as_object);
    let context_set = comp
        .get("context")
        .and_then(|c| c.get("set"))
        .and_then(Value::as_object);
    let has_get = context_get.is_some_and(|m| !m.is_empty());
    let has_set = context_set.is_some_and(|m| !m.is_empty());
    let has_context = has_get || has_set;
    let user_imports = render_user_imports(&comp, "svelte", options.modern);

    let mut out = String::new();
    if has_state || !props.is_empty() || has_hooks || has_context || has_refs || !user_imports.is_empty() {
        if typed {
            out.push_str("<script lang=\"ts\">\n");
        } else {
            out.push_str("<script>\n");
        }
        let mut wrote = false;
        let mut context_names: Vec<&str> = Vec::new();
        if has_get {
            context_names.push("getContext");
        }
        if has_set {
            context_names.push("setContext");
        }
        if !context_names.is_empty() {
            out.push_str(&format!(
                "  import {{ {} }} from \"svelte\";\n",
                context_names.join(", ")
            ));
            wrote = true;
        }
        if !user_imports.is_empty() {
            if wrote {
                out.push('\n');
            }
            for line in &user_imports {
                out.push_str(&format!("  {line}\n"));
            }
            wrote = true;
        }
        let mut need_svelte_import = false;
        if !on_mount.is_empty() {
            need_svelte_import = true;
        }
        if on_unmount.is_some() {
            need_svelte_import = true;
        }
        if has_update_without_deps {
            need_svelte_import = true;
        }
        if wrote {
            out.push('\n');
        }
        if has_state && !modern {
            out.push_str("  import onChange from \"on-change\";\n");
        }
        if need_svelte_import {
            let mut names: Vec<&str> = Vec::new();
            if !on_mount.is_empty() {
                names.push("onMount");
            }
            if on_unmount.is_some() {
                names.push("onDestroy");
            }
            if has_update_without_deps {
                names.push("afterUpdate");
            }
            out.push_str(&format!(
                "  import {{ {} }} from \"svelte\";\n",
                names.join(", ")
            ));
        }
        if !props.is_empty() {
            for p in &props {
                let default_code = default_props
                    .and_then(|d| d.get(p))
                    .and_then(|v| v.get("code"))
                    .and_then(Value::as_str);
                let mut optional_without_default = false;
                let annotation = if typed {
                    match super::types::declared_prop_type(component, p) {
                        Some((ty, optional)) if default_code.is_none() && optional => {
                            optional_without_default = true;
                            format!(": {}", super::types::optional_prop_type(&ty))
                        }
                        Some((ty, _)) => format!(": {ty}"),
                        None => ": any".to_string(),
                    }
                } else {
                    String::new()
                };
                if let Some(code) = default_code {
                    out.push_str(&format!(
                        "  export let {p}{annotation} = {};\n",
                        normalize_quotes(code)
                    ));
                } else if optional_without_default {
                    out.push_str(&format!("  export let {p}{annotation} = undefined;\n"));
                } else {
                    out.push_str(&format!("  export let {p}{annotation};\n"));
                }
            }
        }
        if forward_ref {
            if typed {
                out.push_str("  export let ref: any;\n");
            } else {
                out.push_str("  export let ref;\n");
            }
        }
        if !refs.is_empty() {
            for r in &refs {
                out.push_str(&format!("  let {};\n", r.name));
            }
            out.push('\n');
        }
        if has_state && let Some(state) = state {
            let mut special_lines: Vec<String> = Vec::new();
            let mut property_lines: Vec<String> = Vec::new();
            let property_prefix = if modern { "let " } else { "" };
            let mut entries: Vec<(u8, String, Value)> = Vec::new();
            for (key, val) in state {
                let kind = state_kind(val);
                let rank = match kind {
                    "getter" => 1u8,
                    "method" | "setter" => 0u8,
                    "property" | "normal" => 2u8,
                    _ => 3u8,
                };
                entries.push((rank, key.clone(), val.clone()));
            }
            entries.sort_by_key(|(rank, _, _)| *rank);
            for (_rank, key, val) in entries {
                let kind = state_kind(&val);
                let code = val.get("code").and_then(Value::as_str).unwrap_or("0");
                if kind == "getter" {
                    let cleaned = code.trim().strip_prefix("get ").unwrap_or(code.trim());
                    let body = match cleaned.find('{') {
                        Some(idx) => &cleaned[idx..],
                        None => cleaned,
                    };
                    special_lines.push(format!(
                        "  $: {key} = () => {};",
                        normalize_quotes(body)
                    ));
                } else if kind == "method" || kind == "setter" {
                    special_lines.push(format!("  function {}", normalize_quotes(code.trim())));
                } else if kind == "function" {
                    special_lines.push(format!("  const {key} = {};", normalize_quotes(code)));
                } else {
                    property_lines.push(format!(
                        "  {property_prefix}{key} = {};",
                        normalize_quotes(code)
                    ));
                }
            }
            for line in special_lines {
                out.push_str(&line);
                out.push('\n');
            }
            if !property_lines.is_empty() {
                out.push('\n');
                for line in property_lines {
                    out.push_str(&line);
                    out.push('\n');
                }
            }
            out.push('\n');
        }
        if has_context {
            if !out.ends_with("\n\n") && out != "<script>\n" {
                out.push('\n');
            }
            if let Some(get) = context_get {
                for (var, info) in get {
                    let name = info.get("name").and_then(Value::as_str).unwrap_or("");
                    out.push_str(&format!(
                        "  let {var} = getContext({}.key);\n",
                        normalize_quotes(name)
                    ));
                }
            }
            if has_get && has_set {
                out.push('\n');
            }
            if let Some(set) = context_set {
                for entry in set.values() {
                    let name = entry.get("name").and_then(Value::as_str).unwrap_or("");
                    let key_expr = if name.starts_with('\'') || name.starts_with('"') {
                        normalize_quotes(name)
                    } else {
                        format!("{name}.key")
                    };
                    let value = entry.get("value");
                    let entries = value.and_then(context_value_entries);
                    match (entries, value) {
                        (Some(entries), _) => {
                            out.push_str(&format!("  setContext({key_expr}, {{\n"));
                            for line in entries {
                                out.push_str(&format!("    {line},\n"));
                            }
                            out.push_str("  });\n");
                        }
                        (None, Some(value)) => {
                            let scalar = render_context_scalar(value)
                                .unwrap_or_else(|| "{}".to_string());
                            out.push_str(&format!("  setContext({key_expr}, {scalar});\n"));
                        }
                        (None, None) => {}
                    }
                }
            }
        }
        for hook in &on_mount {
            let code = hook.get("code").and_then(Value::as_str).unwrap_or("");
            out.push_str("  onMount(() => {\n");
            for line in hook_lines(code, &getters) {
                out.push_str(&format!("    {line}\n"));
            }
            out.push_str("  });\n\n");
        }
        for (idx, hook) in on_update.iter().enumerate() {
            let code = hook.get("code").and_then(Value::as_str).unwrap_or("");
            let deps_array = hook
                .get("depsArray")
                .and_then(Value::as_array)
                .map(|a| {
                    a.iter()
                        .filter_map(Value::as_str)
                        .map(|d| normalize_quotes(&transform_code(d, &getters)))
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default();
            if deps_array.is_empty() {
                out.push_str("  afterUpdate(() => {\n");
                for line in hook_lines(code, &getters) {
                    out.push_str(&format!("    {line}\n"));
                }
                out.push_str("  });\n\n");
            } else {
                out.push_str(&format!("  function onUpdateFn_{idx}(..._args) {{\n"));
                for line in hook_lines(code, &getters) {
                    out.push_str(&format!("    {line}\n"));
                }
                out.push_str("  }\n\n");
                out.push_str(&format!(
                    "  $: onUpdateFn_{idx}(...[{}]);\n\n",
                    deps_array.join(", ")
                ));
            }
        }
        if let Some(hook) = on_unmount {
            let code = hook.get("code").and_then(Value::as_str).unwrap_or("");
            out.push_str("  onDestroy(() => {\n");
            for line in hook_lines(code, &getters) {
                out.push_str(&format!("    {line}\n"));
            }
            out.push_str("  });\n\n");
        }
        if out.ends_with("\n\n") {
            out.pop();
        }
        out.push_str("</script>\n\n");
    }

    if let Some(children) = comp.get("children").and_then(Value::as_array) {
        for child in children {
            for l in render_node(child, 0, &getters) {
                out.push_str(&l);
                out.push('\n');
            }
        }
    }

    if !css.trim().is_empty() {
        out.push('\n');
        out.push_str("<style>\n");
        for line in css.lines() {
            if line.is_empty() {
                out.push('\n');
            } else {
                out.push_str("  ");
                out.push_str(line);
                out.push('\n');
            }
        }
        out.push_str("</style>\n");
    }
    if out.ends_with('\n') {
        out.pop();
    }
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
            let ir_path = format!("{}/../../testdata/golden/{}.ir.json", env!("CARGO_MANIFEST_DIR"), name);
            let golden_path = format!("{}/../../testdata/golden/{}.svelte.txt", env!("CARGO_MANIFEST_DIR"), name);
            let ir: Value = serde_json::from_str(&std::fs::read_to_string(&ir_path).unwrap()).unwrap();
            let golden = std::fs::read_to_string(&golden_path).unwrap();
            let path = format!("testdata/components/{}.lite.tsx", name);
            let got = generate(&ir, &path, crate::codegen::Options::COMPAT);
            assert_eq!(normalize(&got), normalize(&golden), "svelte golden mismatch: {name}\n--- got ---\n{got}\n--- want ---\n{golden}");
        }
    }

    const FRAGMENT_KEYED_FIXTURE: &str =
        include_str!("../../../../testdata/challenges/fragment-keyed.lite.tsx");

    #[test]
    fn keyed_fragment_keeps_keyed_each() {
        let ir = crate::build(FRAGMENT_KEYED_FIXTURE).expect("valid component");
        for options in [
            crate::codegen::Options::COMPAT,
            crate::codegen::Options::MODERN,
        ] {
            let out = generate(&ir, "testdata/challenges/fragment-keyed.lite.tsx", options);
            assert!(!out.contains("<Fragment"), "{out}");
            assert!(
                out.contains("{#each items as option (`key-${option}`)}"),
                "{out}"
            );
        }
    }

    #[test]
    fn on_update_without_or_empty_deps_emits_after_update() {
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
            out.contains("afterUpdate(() => {\n    console.log(\"every update\", state.count);\n  });"),
            "absent deps must emit afterUpdate:\n{out}"
        );
        assert!(
            out.contains("afterUpdate(() => {\n    console.log(\"empty deps\", state.count);\n  });"),
            "empty deps must emit afterUpdate:\n{out}"
        );
        assert!(
            out.contains("$: onUpdateFn_2(...[state.count]);"),
            "non-empty deps must keep the reactive statement:\n{out}"
        );
        assert!(
            out.contains("import { afterUpdate } from \"svelte\";")
                || out.contains("import { onMount, afterUpdate } from \"svelte\";"),
            "afterUpdate must be imported:\n{out}"
        );
    }
}
