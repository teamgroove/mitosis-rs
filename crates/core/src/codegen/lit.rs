//! IR → Lit.
//!
//! Compatibility mode: reproduces the original generator
//! (`packages/core/src/generators/lit/generate.ts`), including
//! its quirks (static classes are dropped, unquoted
//! attribute expressions, etc.). Modern mode produces cleaner, self-contained
//! Lit code without these artifacts.
use serde_json::{Map, Value};
use std::collections::{HashMap, HashSet};

pub fn generate(
    component: &Value,
    path: &str,
    options: super::Options,
) -> Result<String, String> {
    let refs = super::refs_of(component);
    let forward_ref = super::is_forward_ref(component);
    let mut transformed;
    let component = if !refs.is_empty() || forward_ref {
        transformed = component.clone();
        let mut replacements: Vec<(String, String)> =
            refs.iter().map(|r| (r.name.clone(), r.name.clone())).collect();
        if forward_ref {
            replacements.push(("ref".to_string(), "ref".to_string()));
        }
        super::walk_code_strings(&mut transformed, &mut |code| {
            *code = super::rewrite_ref_members(code, &replacements);
        });
        &transformed
    } else {
        component
    };
    if options.modern {
        Ok(generate_modern(component, path))
    } else {
        Ok(generate_compat(component))
    }
}

// ---------------------------------------------------------------------------
// Gemeinsame IR-Helfer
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

fn prop_string(node: &Value, key: &str) -> Option<String> {
    let value = properties(node)?.get(key)?;
    match value {
        Value::String(s) => Some(s.clone()),
        other => Some(other.to_string()),
    }
}

fn is_binding_text_node(node: &Value) -> bool {
    prop_string(node, "_text").is_none() && binding_code(node, "_text").is_some()
}

fn is_empty_text_node(node: &Value) -> bool {
    prop_string(node, "_text").is_some_and(|s| s.trim().is_empty())
    && binding_code(node, "_text").is_none()
}

fn filter_empty_children(node: &Value) -> Vec<&Value> {
    node_children(node)
        .iter()
        .filter(|child| !is_empty_text_node(child))
        .collect()
}

fn is_self_closing_tag(name: &str) -> bool {
    matches!(
        name,
        "area" | "base" | "br" | "col" | "embed" | "hr" | "img" | "input" | "link"
            | "meta" | "param" | "source" | "track" | "wbr"
    )
}

fn is_event_key(key: &str) -> bool {
    key.starts_with("on") && key.chars().nth(2).is_some_and(|c| c.is_ascii_uppercase())
}

fn first_char_upper(s: &str) -> bool {
    s.chars().next().is_some_and(|c| c.is_ascii_uppercase())
}

fn is_ident_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_' || c == '$'
}

fn is_ident_start(c: char) -> bool {
    c.is_ascii_alphabetic() || c == '_' || c == '$'
}

fn dash_case(s: &str) -> String {
    // Lodash kebabCase for the component/node names occurring here.
    let mut out = String::new();
    let mut prev_alnum_lower = false;
    for c in s.chars() {
        if c.is_ascii_uppercase() {
            if prev_alnum_lower {
                out.push('-');
            }
            out.push(c.to_ascii_lowercase());
            prev_alnum_lower = false;
        } else if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
            prev_alnum_lower = true;
        } else if c == '-' || c == '_' || c == ' ' {
            if !out.is_empty() && !out.ends_with('-') {
                out.push('-');
            }
            prev_alnum_lower = false;
        }
    }
    out.trim_matches('-').to_string()
}

fn get_custom_tag_name(name: &str) -> String {
    if name.is_empty() || !first_char_upper(name) {
        return name.to_string();
    }
    let kebab = dash_case(name);
    if kebab.contains('-') {
        kebab
    } else {
        format!("my-{kebab}")
    }
}

fn normalize_css_name(name: &str) -> String {
    if name.trim().is_empty() || name.chars().all(|c| !c.is_ascii_alphanumeric()) {
        return String::new();
    }
    let cleaned: String = name
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .collect();
    if cleaned.chars().all(|c| c.is_ascii_digit() || c == '-') {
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

fn collapse_ws(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn normalize_quotes_safe(code: &str) -> String {
    let chars: Vec<char> = code.chars().collect();
    let len = chars.len();
    let mut out = String::new();
    let mut i = 0;
    while i < len {
        let c = chars[i];
        if c == '\'' {
            i += 1;
            let mut buf = String::new();
            while i < len {
                let ch = chars[i];
                if ch == '\\' && i + 1 < len {
                    let next = chars[i + 1];
                    match next {
                        '\'' => {
                            buf.push('\'');
                            i += 2;
                            continue;
                        }
                        '"' => {
                            buf.push_str("\\\"");
                            i += 2;
                            continue;
                        }
                        _ => {
                            buf.push('\\');
                            buf.push(next);
                            i += 2;
                            continue;
                        }
                    }
                }
                if ch == '\'' {
                    i += 1;
                    break;
                }
                if ch == '"' {
                    buf.push_str("\\\"");
                } else {
                    buf.push(ch);
                }
                i += 1;
            }
            out.push('"');
            out.push_str(&buf);
            out.push('"');
        } else if c == '"' || c == '`' {
            let quote = c;
            out.push(c);
            i += 1;
            while i < len {
                let ch = chars[i];
                out.push(ch);
                if ch == '\\' && i + 1 < len {
                    out.push(chars[i + 1]);
                    i += 2;
                    continue;
                }
                i += 1;
                if ch == quote {
                    break;
                }
            }
        } else {
            out.push(c);
            i += 1;
        }
    }
    out
}

/// Replaces `state.x`/`props.x` with `this.x` (like `stripStateAndPropsRefs`).
fn process_binding(code: &str) -> String {
    let chars: Vec<char> = code.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c == '\'' || c == '"' || c == '`' {
            let quote = c;
            out.push(c);
            i += 1;
            while i < chars.len() {
                let ch = chars[i];
                out.push(ch);
                if ch == '\\' && i + 1 < chars.len() {
                    out.push(chars[i + 1]);
                    i += 2;
                    continue;
                }
                i += 1;
                if ch == quote {
                    break;
                }
            }
            continue;
        }
        if is_ident_start(c) && (i == 0 || !is_ident_char(chars[i - 1])) {
            let start = i;
            let mut j = i + 1;
            while j < chars.len() && is_ident_char(chars[j]) {
                j += 1;
            }
            let ident: String = chars[start..j].iter().collect();
            let prev_is_dot = start > 0
                && (chars[start - 1] == '.'
                    || (start >= 2 && chars[start - 1] == '?' && chars[start - 2] == '.'));
            if !prev_is_dot && (ident == "props" || ident == "state") {
                out.push_str("this");
            } else {
                out.push_str(&ident);
            }
            i = j;
        } else {
            out.push(c);
            i += 1;
        }
    }
    out
}

fn format_expr(code: &str, ts_ok: bool) -> String {
    if ts_ok {
        normalize_quotes_safe(code)
    } else {
        code.to_string()
    }
}

fn has_top_level_assignment(code: &str) -> bool {
    let chars: Vec<char> = code.chars().collect();
    let mut depth = 0i32;
    let mut i = 0;
    let mut quote: Option<char> = None;
    while i < chars.len() {
        let c = chars[i];
        if let Some(q) = quote {
            if c == '\\' {
                i += 2;
                continue;
            }
            if c == q {
                quote = None;
            }
            i += 1;
            continue;
        }
        if c == '\'' || c == '"' || c == '`' {
            quote = Some(c);
            i += 1;
            continue;
        }
        match c {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth -= 1,
            '=' if depth == 0 => {
                let prev = if i > 0 { chars[i - 1] } else { '\0' };
                let next = chars.get(i + 1).copied().unwrap_or('\0');
                let compound = matches!(
                    next,
                    '=' | '>' | '<' | '!' | '*' | '/' | '%' | '+' | '-' | '&' | '|' | '^' | '?'
                ) || matches!(prev, '=' | '<' | '>' | '!' | '*' | '/' | '%' | '+' | '-' | '&' | '|' | '^' | '?');
                if !compound {
                    return true;
                }
            }
            _ => {}
        }
        i += 1;
    }
    false
}

// ---------------------------------------------------------------------------
// Compatibility mode
// ---------------------------------------------------------------------------

fn collect_props(component: &Value) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut push_code = |code: &str| {
        let chars: Vec<char> = code.chars().collect();
        let mut i = 0;
        while i < chars.len() {
            let c = chars[i];
            if c == '\'' || c == '"' || c == '`' {
                let quote = c;
                i += 1;
                while i < chars.len() {
                    if chars[i] == '\\' {
                        i += 2;
                        continue;
                    }
                    if chars[i] == quote {
                        i += 1;
                        break;
                    }
                    i += 1;
                }
                continue;
            }
            if is_ident_start(c) && (i == 0 || !is_ident_char(chars[i - 1])) {
                let start = i;
                let mut j = i + 1;
                while j < chars.len() && is_ident_char(chars[j]) {
                    j += 1;
                }
                let ident: String = chars[start..j].iter().collect();
                if ident == "props" && i == start {
                    let mut k = j;
                    while k < chars.len() && chars[k].is_whitespace() {
                        k += 1;
                    }
                    if k < chars.len() && chars[k] == '.' {
                        k += 1;
                        while k < chars.len() && chars[k].is_whitespace() {
                            k += 1;
                        }
                        let prop_start = k;
                        while k < chars.len() && is_ident_char(chars[k]) {
                            k += 1;
                        }
                        if k > prop_start {
                            let prop: String = chars[prop_start..k].iter().collect();
                            if !out.contains(&prop) {
                                out.push(prop);
                            }
                        }
                        i = k;
                        continue;
                    }
                }
                i = j;
                continue;
            }
            i += 1;
        }
    };

    let scan_hook_value = |value: &Value, out: &mut Vec<String>, push: &mut dyn FnMut(&str, &mut Vec<String>)| {
        let _ = value;
        let _ = out;
        let _ = push;
    };
    let _ = scan_hook_value;

    // 1. hooks in IR order
    if let Some(hooks) = component.get("hooks").and_then(Value::as_object) {
        for (_key, value) in hooks {
            let entries: Vec<&Value> = if let Some(arr) = value.as_array() {
                arr.iter().collect()
            } else {
                vec![value]
            };
            for hook in entries {
                if let Some(code) = hook.get("code").and_then(Value::as_str) {
                    push_code(code);
                }
                if let Some(deps) = hook.get("deps").and_then(Value::as_str) {
                    push_code(deps);
                }
                if let Some(arr) = hook.get("depsArray").and_then(Value::as_array) {
                    for dep in arr {
                        if let Some(s) = dep.as_str() {
                            push_code(s);
                        }
                    }
                }
            }
        }
    }
    // 2. state
    if let Some(state) = component.get("state").and_then(Value::as_object) {
        for (_key, val) in state {
            if let Some(code) = val.get("code").and_then(Value::as_str) {
                push_code(code);
            }
            if let Some(tp) = val.get("typeParameter").and_then(Value::as_str) {
                push_code(tp);
            }
        }
    }
    // 3. context.set
    if let Some(set) = component
        .get("context")
        .and_then(|c| c.get("set"))
        .and_then(Value::as_object)
    {
        for (_key, entry) in set {
            if let Some(r) = entry.get("ref").and_then(Value::as_str) {
                push_code(r);
            }
            if let Some(values) = entry.get("value").and_then(Value::as_object) {
                for (_k, v) in values {
                    if let Some(code) = v.get("code").and_then(Value::as_str) {
                        push_code(code);
                    }
                }
            }
        }
    }
    // 4. nodes (pre-order)
    fn scan_node(node: &Value, push_code: &mut dyn FnMut(&str)) {
        if let Some(b) = bindings(node) {
            for (_key, val) in b {
                if let Some(code) = val.get("code").and_then(Value::as_str) {
                    push_code(code);
                }
            }
        }
        for child in node_children(node) {
            scan_node(child, push_code);
        }
    }
    if let Some(children) = component.get("children").and_then(Value::as_array) {
        for child in children {
            scan_node(child, &mut push_code);
        }
    }
    let _ = &mut push_code;
    out
}

fn css_property_name(key: &str) -> String {
    if key.starts_with("--") {
        return key.to_string();
    }
    let mut out = dash_case(key);
    if first_char_upper(key) {
        out = format!("-{out}");
    }
    out
}

struct CssDecl {
    class: String,
    decls: super::css::CssObject,
}

fn collect_css_compat(component: &mut Value, styles: &mut Vec<CssDecl>) {
    let mut counts: HashMap<String, usize> = HashMap::new();
    let mut last_hash: HashMap<String, String> = HashMap::new();

    fn walk(
        node: &mut Value,
        styles: &mut Vec<CssDecl>,
        counts: &mut HashMap<String, usize>,
        last_hash: &mut HashMap<String, String>,
    ) {
        let css_code = node
            .get("bindings")
            .and_then(Value::as_object)
            .and_then(|b| b.get("css"))
            .and_then(|v| v.get("code"))
            .and_then(Value::as_str)
            .map(str::to_string);
        if let Some(code) = css_code {
            if code.trim().len() > 6 {
                let preliminary = super::css::parse_css_object(&code);
                let node_nm = node_name(node).to_string();
                let explicit = node
                    .get("properties")
                    .and_then(Value::as_object)
                    .and_then(|p| p.get("$name"))
                    .and_then(Value::as_str)
                    .map(str::to_string);
                let normalized = normalize_css_name(explicit.as_deref().unwrap_or(""));
                let base_name = if !normalized.is_empty() {
                    dash_case(&normalized)
                } else if matches!(node_nm.as_str(), "h1" | "h2" | "h3" | "h4" | "h5" | "h6") {
                    node_nm.clone()
                } else {
                    let n = normalize_css_name(&node_nm);
                    let dashed = dash_case(if n.is_empty() { "div" } else { &n });
                    if dashed.is_empty() { "div".to_string() } else { dashed }
                };
                let hash = format!("{:?}", preliminary);
                let class_name = if last_hash.get(&base_name).is_some_and(|h| *h == hash) {
                    base_name.clone()
                } else {
                    last_hash.insert(base_name.clone(), hash);
                    let count = counts.entry(base_name.clone()).or_insert(0);
                    *count += 1;
                    if *count == 1 {
                        base_name.clone()
                    } else {
                        format!("{base_name}-{count}")
                    }
                };
                let (decls, dynamic) = super::css::parse_css_for_target(&code, &class_name);
                if !decls.is_empty() {
                    if let Some(obj) = node.as_object_mut() {
                        super::css::merge_generated_class(obj, &class_name);
                    }
                    styles.push(CssDecl {
                        class: class_name,
                        decls,
                    });
                }
                if !dynamic.is_empty()
                    && let Some(obj) = node.as_object_mut()
                {
                    super::css::merge_dynamic_style(obj, &dynamic);
                }
            }
            if let Some(obj) = node.as_object_mut()
                && let Some(b) = obj.get_mut("bindings").and_then(Value::as_object_mut)
            {
                b.remove("css");
            }
        }
        if let Some(children) = node.get_mut("children").and_then(Value::as_array_mut) {
            for child in children {
                walk(child, styles, counts, last_hash);
            }
        }
    }

    if let Some(children) = component.get_mut("children").and_then(Value::as_array_mut) {
        for child in children {
            walk(child, styles, &mut counts, &mut last_hash);
        }
    }
}

fn render_css_compat(styles: &[CssDecl]) -> String {
    let mut css = String::new();
    for style in styles {
        for line in super::css::css_rule_lines(
            &format!(".{}", style.class),
            &style.decls,
            &|key| css_property_name(key),
        ) {
            css.push_str(&line);
            css.push('\n');
        }
    }
    if !css.is_empty() && !css.ends_with('\n') {
        css.push('\n');
    }
    css
}

fn binding_order(node: &Value) -> Vec<(&String, &Value)> {
    let Some(map) = bindings(node) else {
        return Vec::new();
    };
    let mut non_events = Vec::new();
    let mut events = Vec::new();
    for (key, val) in map {
        if is_event_key(key) {
            events.push((key, val));
        } else {
            non_events.push((key, val));
        }
    }
    non_events.extend(events);
    non_events
}

fn render_event_attr(key: &str, binding: &Value, ts_ok: bool) -> String {
    let args: Vec<String> = binding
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
    let raw_code = binding.get("code").and_then(Value::as_str).unwrap_or("");
    let mut code = process_binding(raw_code);
    if ts_ok {
        code = normalize_quotes_safe(&code);
        if has_top_level_assignment(&code) {
            code = format!("({code})");
        }
    }
    let args_str = args.join(if ts_ok { ", " } else { "," });
    let async_kw = if binding.get("async").and_then(Value::as_bool) == Some(true) {
        "async "
    } else {
        ""
    };
    let event = key[2..].to_lowercase();
    format!("@{event}=${{{async_kw}({args_str}) => {code}}}")
}

fn raw_attr_for_binding(
    node: &Value,
    key: &str,
    binding: &Value,
    ts_ok: bool,
) -> (String, bool) {
    let raw_code = binding.get("code").and_then(Value::as_str).unwrap_or("");
    let binding_type = binding.get("type").and_then(Value::as_str).unwrap_or("");
    if key == "_text" || key == "css" || key.starts_with('$') {
        return (String::new(), false);
    }
    if key == "class" || key == "className" {
        return (String::new(), false);
    }
    if binding_type == "spread" {
        return (format!("${{spread({raw_code})}}"), true);
    }
    if key == "ref" {
        return (format!("ref=\"{raw_code}\""), false);
    }
    if is_event_key(key) {
        return (render_event_attr(key, binding, ts_ok), true);
    }
    let value = format_expr(&process_binding(raw_code), ts_ok);
    if key == "style"
        && let Some(entries) = super::css::style_object_entries(raw_code)
    {
        let parts: Vec<String> = entries
            .into_iter()
            .map(|(k, v)| {
                let prop = if k.starts_with("--") {
                    k
                } else {
                    css_property_name(&k)
                };
                format!("{prop}: ${{{}}};", process_binding(&v))
            })
            .collect();
        return (format!("style=\"{}\"", parts.join(" ")), true);
    }
    if key.contains('-') {
        (format!("{key}=${{{value}}}"), true)
    } else {
        let name = node_name(node);
        let is_native = !name.contains('-') && !first_char_upper(name);
        let prop = if is_native && key == "closedby" {
            "closedBy"
        } else {
            key
        };
        (format!(".{prop}=${{{value}}}"), true)
    }
}

/// Unformatted original HTML (for length decisions and previews).
fn raw_preview(node: &Value) -> String {
    if let Some(text) = prop_string(node, "_text") {
        return text;
    }
    if let Some(code) = binding_code(node, "_text") {
        return format!("${{{}}}", process_binding(code));
    }
    let name = node_name(node);
    if name == "For" {
        let each = process_binding(binding_code(node, "each").unwrap_or(""));
        let scope = node.get("scope");
        let for_name = scope
            .and_then(|s| s.get("forName"))
            .and_then(Value::as_str)
            .unwrap_or("_");
        let index_name = scope
            .and_then(|s| s.get("indexName"))
            .and_then(Value::as_str)
            .unwrap_or("index");
        let children: Vec<String> = filter_empty_children(node)
            .into_iter()
            .map(raw_preview)
            .collect();
        return format!(
            "${{{each}?.map(({for_name}, {index_name}) => (\nhtml`{}`\n))}}",
            children.join("\n")
        );
    }
    if name == "Show" {
        let when = process_binding(binding_code(node, "when").unwrap_or(""));
        let children: Vec<String> = filter_empty_children(node)
            .into_iter()
            .map(raw_preview)
            .collect();
        let else_part = node
            .get("meta")
            .and_then(|m| m.get("else"))
            .filter(|v| !v.is_null())
            .map(|v| format!("html`{}`", raw_preview(v)))
            .unwrap_or_else(|| "null".to_string());
        return format!(
            "${{{when} ?\nhtml`{}`\n: {else_part}}}",
            children.join("\n")
        );
    }
    let tag = get_custom_tag_name(name);
    let mut s = format!("<{tag} ");
    if let Some(p) = properties(node) {
        for (key, value) in p {
            if key == "_text" || key == "class" || key == "className" || key.starts_with('$') {
                continue;
            }
            let val = match value {
                Value::String(s) => s.clone(),
                other => other.to_string(),
            };
            s.push_str(&format!(" {key}=\"{val}\" "));
        }
    }
    for (key, binding) in binding_order(node) {
        let (attr, _) = raw_attr_for_binding(node, key, binding, true);
        if !attr.is_empty() {
            s.push_str(&format!(" {attr} "));
        }
    }
    if is_self_closing_tag(name) {
        s.push_str(" />");
        return s;
    }
    s.push('>');
    let children: Vec<String> = node_children(node).iter().map(raw_preview).collect();
    s.push_str(&children.join("\n"));
    s.push_str(&format!("</{tag}>"));
    s
}

fn html_format_fails(component: &Value) -> bool {
    fn scan(node: &Value) -> bool {
        let name = node_name(node);
        if name != "For" && name != "Show" && !is_self_closing_tag(name) {
            for (key, binding) in binding_order(node) {
                if key == "_text" || key == "css" || key.starts_with('$') {
                    continue;
                }
                if key == "class" || key == "className" {
                    continue;
                }
                let (attr, _) = raw_attr_for_binding(node, key, binding, true);
                let btype = binding.get("type").and_then(Value::as_str).unwrap_or("");
                if btype != "spread"
                    && key != "ref"
                    && attr
                        .split_once('=')
                        .is_some_and(|(_, val)| val.contains('>'))
                {
                    return true;
                }
            }
        }
        for child in node_children(node) {
            if scan(child) {
                return true;
            }
        }
        false
    }
    component
        .get("children")
        .and_then(Value::as_array)
        .is_some_and(|children| children.iter().any(scan))
}

fn has_quote_split_error(component: &Value) -> bool {
    fn scan(node: &Value) -> bool {
        let name = node_name(node);
        if name != "For"
            && name != "Show"
            && !is_self_closing_tag(name)
            && !name.contains('-')
            || (!is_self_closing_tag(name)
                && name != "For"
                && name != "Show"
                && name.contains('-'))
        {
            for (key, binding) in binding_order(node) {
                if key == "_text"
                    || key == "css"
                    || key == "class"
                    || key == "className"
                    || key == "ref"
                    || key.starts_with('$')
                {
                    continue;
                }
                let btype = binding.get("type").and_then(Value::as_str).unwrap_or("");
                if btype == "spread" {
                    continue;
                }
                let code = process_binding(binding.get("code").and_then(Value::as_str).unwrap_or(""));
                if code.chars().any(char::is_whitespace) {
                    return true;
                }
            }
        }
        for child in node_children(node) {
            if scan(child) {
                return true;
            }
        }
        false
    }
    component
        .get("children")
        .and_then(Value::as_array)
        .is_some_and(|children| children.iter().any(scan))
}

fn quote_split_attr(attr: &str) -> String {
    let Some((name, value)) = attr.split_once('=') else {
        return attr.to_string();
    };
    if !value.starts_with("${") {
        return attr.to_string();
    }
    let rest = &value[2..];
    match rest.char_indices().find(|(_, c)| c.is_whitespace()) {
        Some((idx, _)) => {
            let split = 2 + idx;
            format!("{name}=\"{}\"{}", &value[..split], &value[split..])
        }
        None => format!("{name}=\"{value}\""),
    }
}

struct CompatConfig {
    html_ok: bool,
    ts_ok: bool,
}

fn render_binding_text(node: &Value, cfg: &CompatConfig, spaced: bool) -> String {
    let expr = format_expr(
        &process_binding(binding_code(node, "_text").unwrap_or("")),
        cfg.ts_ok,
    );
    if spaced {
        format!("${{ {expr} }}")
    } else {
        format!("${{{expr}}}")
    }
}

fn render_show_compat(node: &Value, cfg: &CompatConfig) -> String {
    let when = format_expr(
        &process_binding(binding_code(node, "when").unwrap_or("")),
        cfg.ts_ok,
    );
    let children: Vec<String> = filter_empty_children(node)
        .into_iter()
        .map(|child| render_node_compat(child, cfg, None))
        .collect();
    let html_body = children.join(" ");
    let else_expr = node
        .get("meta")
        .and_then(|m| m.get("else"))
        .filter(|v| !v.is_null())
        .map(|node| {
            let rendered = render_node_compat(node, cfg, None);
            format!("html`{rendered}`")
        })
        .unwrap_or_else(|| "null".to_string());
    let expr = format!("{when} ? html`{html_body}` : {else_expr}");
    let spaced = cfg.ts_ok && collapse_ws(&expr).chars().count() > 80;
    if spaced {
        format!("${{ {expr} }}")
    } else {
        format!("${{{expr}}}")
    }
}

fn render_for_compat(node: &Value, cfg: &CompatConfig) -> String {
    let mut each = format_expr(
        &process_binding(binding_code(node, "each").unwrap_or("")),
        cfg.ts_ok,
    );
    let scope = node.get("scope");
    let for_name = scope
        .and_then(|s| s.get("forName"))
        .and_then(Value::as_str)
        .unwrap_or("_");
    let index_name = scope
        .and_then(|s| s.get("indexName"))
        .and_then(Value::as_str)
        .unwrap_or("index");
    let children_nodes = filter_empty_children(node);
    let children: Vec<String> = children_nodes
        .iter()
        .map(|child| render_node_compat(child, cfg, None))
        .collect();
    let inner = children.join(" ");
    let child_is_block = children_nodes.iter().any(|child| {
        let name = node_name(child);
        matches!(
            name,
            "div" | "p" | "h1" | "h2" | "h3" | "h4" | "h5" | "h6" | "ul" | "ol" | "li"
                | "form" | "section" | "article" | "header" | "footer" | "nav" | "main"
                | "table" | "thead" | "tbody" | "tr" | "td" | "th" | "blockquote" | "pre"
        )
    });
    let template_body = inner.clone();
    let html_template = if cfg.html_ok && child_is_block {
        format!("html` {template_body} `")
    } else {
        format!("html`{template_body}`")
    };
    let args = format!("({for_name}, {index_name})");
    let compact = format!("{each}?.map({args} => {html_template})");
    let spaced_map = if cfg.html_ok {
        true
    } else {
        collapse_ws(&compact).chars().count() > 80
    };
    let map_suffix = if each.contains(".filter(") {
        each = each.replace(".filter(", " .filter(");
        " ?.map("
    } else {
        "?.map("
    };
    let sep = if spaced_map { " " } else { "" };
    let expr = format!(
        "{each}{map_suffix}{sep}{args} => {html_template}{sep})"
    );
    format!("${{{expr}}}")
}

fn render_node_compat(
    node: &Value,
    cfg: &CompatConfig,
    parent: Option<(&Value, bool, Option<String>, String)>,
) -> String {
    if let Some(text) = prop_string(node, "_text") {
        if cfg.html_ok {
            return text.trim().to_string();
        }
        return text;
    }
    if is_binding_text_node(node) {
        let mut spaced = false;
        if cfg.ts_ok
            && let Some((parent_node, expanded, prev_name, prev_render)) = &parent
        {
            let base = render_binding_text(node, cfg, false);
            if node_name(parent_node) == "button" {
                let len = collapse_ws(&raw_preview(parent_node)).chars().count();
                if len > 70 {
                    spaced = true;
                }
            }
            if *expanded
                && prev_name.as_deref() == Some("Show")
                && !prev_render.is_empty()
            {
                let combined = collapse_ws(&format!("{prev_render} {base}"))
                    .chars()
                    .count();
                if combined > 70 {
                    spaced = true;
                }
            }
        }
        return render_binding_text(node, cfg, spaced);
    }
    let name = node_name(node);
    if name == "Fragment" {
        let children = filter_empty_children(node);
        return children
            .iter()
            .map(|child| render_node_compat(child, cfg, None))
            .collect::<Vec<_>>()
            .join("");
    }
    if name == "For" {
        return render_for_compat(node, cfg);
    }
    if name == "Show" {
        return render_show_compat(node, cfg);
    }

    let tag = get_custom_tag_name(name);
    let self_closing = is_self_closing_tag(name);
    let mut attrs: Vec<(String, bool)> = Vec::new();
    if let Some(p) = properties(node) {
        for (key, value) in p {
            if key == "_text" || key == "class" || key == "className" || key.starts_with('$') {
                continue;
            }
            let val = match value {
                Value::String(s) => s.clone(),
                other => other.to_string(),
            };
            attrs.push((format!("{key}=\"{val}\""), false));
        }
    }
    // dynamic class (compat: only the binding, without static classes)
    if let Some(b) = bindings(node) {
        let mut dynamic_classes = Vec::new();
        for key in ["class", "className"] {
            if let Some(code) = b.get(key).and_then(|v| v.get("code")).and_then(Value::as_str) {
                dynamic_classes.push(code.to_string());
            }
        }
        if !dynamic_classes.is_empty() {
            attrs.push((
                format!("class={{{}}}", dynamic_classes.join(" + ' ' + ")),
                false,
            ));
        }
    }
    for (key, binding) in binding_order(node) {
        let (attr, dynamic) = raw_attr_for_binding(node, key, binding, cfg.ts_ok);
        if !attr.is_empty() {
            attrs.push((attr, dynamic));
        }
    }
    let formatted_attrs: Vec<String> = attrs
        .into_iter()
        .map(|(attr, dynamic)| {
            if cfg.html_ok && !self_closing && dynamic && attr.contains("=${") {
                quote_split_attr(&attr)
            } else {
                attr
            }
        })
        .collect();
    let attr_join = if formatted_attrs.is_empty() {
        String::new()
    } else {
        format!(" {}", formatted_attrs.join(" "))
    };

    if self_closing {
        if cfg.html_ok {
            return format!("<{tag}{attr_join} />");
        }
        return format!("<{tag}{attr_join} />");
    }

    let expanded = cfg.html_ok
        && !node_children(node).is_empty()
        && collapse_ws(&raw_preview(node)).chars().count() > 80;

    let open = if cfg.html_ok {
        if tag == "label" && expanded {
            if attr_join.is_empty() {
                "<label >".to_string()
            } else {
                format!("<label{attr_join} >")
            }
        } else {
            format!("<{tag}{attr_join}>")
        }
    } else if attr_join.is_empty() {
        format!("<{tag} >")
    } else {
        format!("<{tag}{attr_join} >")
    };

    if node_children(node).is_empty() {
        if cfg.html_ok {
            return format!("{open}</{tag}>");
        }
        return format!("{open}</{tag}>");
    }

    let mut rendered_children = Vec::new();
    let mut prev_name: Option<String> = None;
    let mut prev_render = String::new();
    for child in node_children(node) {
        let rendered = if is_binding_text_node(child) {
            let parent_info = (node, expanded, prev_name.clone(), prev_render.clone());
            render_node_compat(child, cfg, Some(parent_info))
        } else {
            render_node_compat(child, cfg, None)
        };
        prev_name = Some(node_name(child).to_string());
        prev_render = rendered.clone();
        rendered_children.push(rendered);
    }
    let inner = rendered_children.join(" ");
    if cfg.html_ok {
        if expanded {
            if tag == "label" {
                format!("{open}{inner}</label >")
            } else {
                format!("{open} {inner} </{tag}>")
            }
        } else {
            format!("{open}{inner}</{tag}>")
        }
    } else {
        format!("{open}{inner}</{tag}>")
    }
}

fn render_user_imports_compat(component: &Value, quote: char) -> Vec<String> {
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
            lines.push(format!("import * as {ns} from {quote}{raw_path}{quote};"));
        } else if !defaults.is_empty() {
            let default = defaults[0].clone();
            if named.is_empty() {
                lines.push(format!("import {default} from {quote}{raw_path}{quote};"));
            } else {
                lines.push(format!(
                    "import {default}, {{ {} }} from {quote}{raw_path}{quote};",
                    named.join(", ")
                ));
            }
        } else if !named.is_empty() {
            lines.push(format!(
                "import {{ {} }} from {quote}{raw_path}{quote};",
                named.join(", ")
            ));
        }
    }
    lines
}

fn process_js_code(code: &str, ts_ok: bool) -> String {
    let processed = process_binding(code.trim());
    if !ts_ok {
        return processed.trim().to_string();
    }
    let mut out = normalize_quotes_safe(&processed).trim().to_string();
    if !out.is_empty() && !out.ends_with(';') && !out.ends_with('}') {
        out.push(';');
    }
    out
}

fn generate_compat(component: &Value) -> String {
    let mut comp = component.clone();
    let props = collect_props(&comp);
    let mut styles = Vec::new();
    collect_css_compat(&mut comp, &mut styles);
    let css = super::css::merge_component_style(render_css_compat(&styles), &comp);

    let html_ok = !html_format_fails(&comp);
    let ts_ok = !(html_ok && has_quote_split_error(&comp));
    let cfg = CompatConfig { html_ok, ts_ok };

    let children: Vec<String> = comp
        .get("children")
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .map(|child| render_node_compat(child, &cfg, None))
                .collect()
        })
        .unwrap_or_default();
    let html = children.join(" ");

    let tag = comp
        .get("meta")
        .and_then(|m| m.get("useMetadata"))
        .and_then(|m| m.get("tagName"))
        .and_then(Value::as_str)
        .map(str::to_string)
        .unwrap_or_else(|| {
            get_custom_tag_name(comp.get("name").and_then(Value::as_str).unwrap_or("Component"))
        });
    let class_name = comp
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or("Component");
    let quote = if ts_ok { '"' } else { '\'' };

    let mut out = String::new();
    for line in render_user_imports_compat(&comp, quote) {
        out.push_str(&line);
        out.push(' ');
    }
    out.push_str(&format!(
        "import {{ LitElement, html, css }} from {quote}lit{quote}; "
    ));
    out.push_str(&format!(
        "import {{ customElement, property, state, query }} from {quote}lit/decorators.js{quote}; "
    ));
    out.push_str(&format!(
        "@customElement({quote}{tag}{quote}) export default class {class_name} extends LitElement {{ createRenderRoot() {{ return this; }} "
    ));

    let semi = if ts_ok { ";" } else { "" };
    for prop in &props {
        out.push_str(&format!("@property() {prop}: any{semi} "));
    }
    for ref_name in collect_refs(&comp) {
        out.push_str(&format!(
            "@query('[ref=\"{ref_name}\"]') {ref_name}!: HTMLElement; "
        ));
    }

    let state = comp.get("state").and_then(Value::as_object);
    if let Some(state) = state {
        for (key, val) in state {
            let kind = val.get("type").and_then(Value::as_str).unwrap_or("property");
            if kind == "property" || kind == "normal" {
                let code = val.get("code").and_then(Value::as_str).unwrap_or("0");
                let processed = process_binding(code);
                let formatted = if ts_ok {
                    normalize_quotes_safe(&processed)
                } else {
                    processed
                };
                out.push_str(&format!("@state() {key} = {formatted}{semi} "));
            }
        }
        for (_key, val) in state {
            let kind = val.get("type").and_then(Value::as_str).unwrap_or("property");
            if matches!(kind, "getter" | "method" | "setter" | "function") {
                let code = val.get("code").and_then(Value::as_str).unwrap_or("");
                let processed = process_js_code(code, ts_ok);
                out.push_str(&processed);
                out.push(' ');
            }
        }
    }

    // Hooks
    let hooks = comp.get("hooks");
    let on_mount: Vec<&Value> = hooks
        .and_then(|h| h.get("onMount"))
        .and_then(Value::as_array)
        .map(|a| a.iter().collect())
        .unwrap_or_default();
    if !on_mount.is_empty() {
        let body = if on_mount.len() == 1 {
            process_js_code(
                on_mount[0].get("code").and_then(Value::as_str).unwrap_or(""),
                ts_ok,
            )
        } else {
            let mut s = String::new();
            for (idx, hook) in on_mount.iter().enumerate() {
                let code = process_js_code(
                    hook.get("code").and_then(Value::as_str).unwrap_or(""),
                    ts_ok,
                );
                s.push_str(&format!(
                    "const onMountHook_{idx} = () => {{ {code} }} onMountHook_{idx}(); "
                ));
            }
            s
        };
        out.push_str(&format!("connectedCallback() {{ {body} }} "));
    }
    if let Some(code) = hooks
        .and_then(|h| h.get("onUnMount"))
        .and_then(|v| v.get("code"))
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
    {
        let body = process_js_code(code, ts_ok);
        out.push_str(&format!("disconnectedCallback() {{ {body} }} "));
    }
    if let Some(updates) = hooks
        .and_then(|h| h.get("onUpdate"))
        .and_then(Value::as_array)
        .filter(|a| !a.is_empty())
    {
        let bodies: Vec<String> = updates
            .iter()
            .map(|hook| {
                process_js_code(
                    hook.get("code").and_then(Value::as_str).unwrap_or(""),
                    ts_ok,
                )
            })
            .collect();
        out.push_str(&format!("updated() {{ {} }} ", bodies.join(" ")));
    }

    let template_content = if css.is_empty() {
        html
    } else {
        format!("<style>{css}</style> {html}")
    };
    let render_semi = if ts_ok { ";" } else { "" };
    out.push_str(&format!(
        "render() {{ return html` {template_content} `{render_semi} }} }}"
    ));
    out
}

// ---------------------------------------------------------------------------
// Moderner Modus
// ---------------------------------------------------------------------------

const JS_WORDS: &[&str] = &[
    "abstract", "as", "async", "await", "break", "case", "catch", "class", "const",
    "continue", "debugger", "default", "delete", "do", "else", "enum", "export", "extends",
    "false", "finally", "for", "from", "function", "get", "if", "implements", "import", "in",
    "instanceof", "interface", "let", "new", "null", "of", "package", "private", "protected",
    "public", "return", "set", "static", "super", "switch", "this", "throw", "true", "try",
    "type", "typeof", "undefined", "var", "void", "while", "with", "yield",
];

const JS_GLOBALS: &[&str] = &[
    "Array", "Boolean", "Date", "Error", "Event", "HTMLElement", "JSON", "Map", "Math",
    "Number", "Object", "Promise", "RegExp", "Set", "String", "Symbol", "WeakMap", "WeakSet",
    "alert", "cancelAnimationFrame", "clearInterval", "clearTimeout", "console", "decodeURI",
    "decodeURIComponent", "document", "encodeURI", "encodeURIComponent", "event", "fetch",
    "globalThis", "history", "isFinite", "isNaN", "localStorage", "location", "navigator",
    "parseFloat", "parseInt", "performance", "queueMicrotask", "requestAnimationFrame",
    "requestIdleCallback", "screen", "sessionStorage", "setInterval", "setTimeout", "window",
];

fn is_js_word(name: &str) -> bool {
    JS_WORDS.contains(&name)
}

fn is_js_global(name: &str) -> bool {
    JS_GLOBALS.contains(&name)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum JsTokKind {
    Ident,
    Number,
    StringLit,
    TemplateLit,
    Punct,
    Whitespace,
    Comment,
}

struct JsTok {
    kind: JsTokKind,
    text: String,
}

fn tokenize_js(src: &str) -> Vec<JsTok> {
    let chars: Vec<char> = src.chars().collect();
    let len = chars.len();
    let mut out = Vec::new();
    let mut i = 0;
    while i < len {
        let c = chars[i];
        let start = i;
        if c.is_whitespace() {
            i += 1;
            while i < len && chars[i].is_whitespace() {
                i += 1;
            }
            out.push(JsTok {
                kind: JsTokKind::Whitespace,
                text: chars[start..i].iter().collect(),
            });
        } else if c == '/' && i + 1 < len && chars[i + 1] == '/' {
            i += 2;
            while i < len && chars[i] != '\n' {
                i += 1;
            }
            out.push(JsTok {
                kind: JsTokKind::Comment,
                text: chars[start..i].iter().collect(),
            });
        } else if c == '/' && i + 1 < len && chars[i + 1] == '*' {
            i += 2;
            while i + 1 < len && !(chars[i] == '*' && chars[i + 1] == '/') {
                i += 1;
            }
            if i + 1 < len {
                i += 2;
            } else {
                i = len;
            }
            out.push(JsTok {
                kind: JsTokKind::Comment,
                text: chars[start..i].iter().collect(),
            });
        } else if c == '\'' || c == '"' {
            let quote = c;
            i += 1;
            while i < len {
                if chars[i] == '\\' {
                    i += 2;
                    continue;
                }
                if chars[i] == quote {
                    i += 1;
                    break;
                }
                i += 1;
            }
            out.push(JsTok {
                kind: JsTokKind::StringLit,
                text: chars[start..i.min(len)].iter().collect(),
            });
        } else if c == '`' {
            i += 1;
            let mut depth = 0usize;
            while i < len {
                if chars[i] == '\\' {
                    i += 2;
                    continue;
                }
                if chars[i] == '`' && depth == 0 {
                    i += 1;
                    break;
                }
                if chars[i] == '$' && i + 1 < len && chars[i + 1] == '{' {
                    depth += 1;
                    i += 2;
                    continue;
                }
                if chars[i] == '}' && depth > 0 {
                    depth -= 1;
                    i += 1;
                    continue;
                }
                i += 1;
            }
            out.push(JsTok {
                kind: JsTokKind::TemplateLit,
                text: chars[start..i.min(len)].iter().collect(),
            });
        } else if is_ident_start(c) {
            i += 1;
            while i < len && is_ident_char(chars[i]) {
                i += 1;
            }
            out.push(JsTok {
                kind: JsTokKind::Ident,
                text: chars[start..i].iter().collect(),
            });
        } else if c == '=' && i + 1 < len && chars[i + 1] == '>' {
            i += 2;
            out.push(JsTok {
                kind: JsTokKind::Punct,
                text: "=>".to_string(),
            });
        } else if c.is_ascii_digit() {
            i += 1;
            while i < len
                && (chars[i].is_ascii_alphanumeric() || chars[i] == '.' || chars[i] == '_')
            {
                i += 1;
            }
            out.push(JsTok {
                kind: JsTokKind::Number,
                text: chars[start..i].iter().collect(),
            });
        } else {
            i += 1;
            out.push(JsTok {
                kind: JsTokKind::Punct,
                text: chars[start..i].iter().collect(),
            });
        }
    }
    out
}

fn significant_indices(tokens: &[JsTok]) -> Vec<usize> {
    tokens
        .iter()
        .enumerate()
        .filter(|(_, t)| !matches!(t.kind, JsTokKind::Whitespace | JsTokKind::Comment))
        .map(|(i, _)| i)
        .collect()
}

fn prev_sig(tokens: &[JsTok], idx: usize) -> Option<&JsTok> {
    (0..idx).rev().map(|i| &tokens[i]).find(|t| {
        !matches!(t.kind, JsTokKind::Whitespace | JsTokKind::Comment)
    })
}

fn next_sig(tokens: &[JsTok], idx: usize) -> Option<&JsTok> {
    tokens
        .iter()
        .skip(idx + 1)
        .find(|t| !matches!(t.kind, JsTokKind::Whitespace | JsTokKind::Comment))
}

fn matching_paren(tokens: &[JsTok], sig: &[usize], open_pos: usize) -> Option<usize> {
    if open_pos >= sig.len() || tokens[sig[open_pos]].text != "(" {
        return None;
    }
    let mut depth = 0i32;
    for (pos, &ti) in sig.iter().enumerate().skip(open_pos) {
        match tokens[ti].text.as_str() {
            "(" => depth += 1,
            ")" => {
                depth -= 1;
                if depth == 0 {
                    return Some(pos);
                }
            }
            _ => {}
        }
    }
    None
}

fn add_param_idents(
    tokens: &[JsTok],
    sig: &[usize],
    from: usize,
    to: usize,
    locals: &mut HashSet<String>,
) {
    if from >= to || to > sig.len() {
        return;
    }
    let mut depth = 1i32;
    let mut expect_name = true;
    for &ti in &sig[from..to] {
        let tok = &tokens[ti];
        if tok.text == "(" || tok.text == "[" || tok.text == "{" {
            depth += 1;
            if depth == 2 {
                expect_name = true;
            }
            continue;
        }
        if tok.text == ")" || tok.text == "]" || tok.text == "}" {
            depth -= 1;
            continue;
        }
        if tok.text == "," {
            if depth <= 2 {
                expect_name = true;
            }
            continue;
        }
        if tok.text == "=" || tok.text == ":" {
            expect_name = false;
            continue;
        }
        if (depth == 1 || depth == 2)
            && expect_name
            && tok.kind == JsTokKind::Ident
            && !is_js_word(&tok.text)
        {
            locals.insert(tok.text.clone());
        }
    }
}

fn collect_local_names(code: &str, scope: &[String], extra: &[String]) -> HashSet<String> {
    let tokens = tokenize_js(code);
    let sig = significant_indices(&tokens);
    let mut locals: HashSet<String> = HashSet::new();
    for s in scope.iter().chain(extra.iter()) {
        if !s.is_empty() {
            locals.insert(s.clone());
        }
    }
    let mut k = 0usize;
    while k < sig.len() {
        let ti = sig[k];
        let tok = &tokens[ti];
        if tok.kind == JsTokKind::Ident {
            let name = tok.text.as_str();
            if matches!(name, "const" | "let" | "var") {
                if k + 1 < sig.len() {
                    let next = &tokens[sig[k + 1]];
                    if next.kind == JsTokKind::Ident && !is_js_word(&next.text) {
                        locals.insert(next.text.clone());
                    }
                }
            } else if name == "function" {
                let mut j = k + 1;
                if j < sig.len() && tokens[sig[j]].kind == JsTokKind::Ident {
                    let fname = &tokens[sig[j]].text;
                    if !is_js_word(fname) {
                        locals.insert(fname.clone());
                    }
                    j += 1;
                }
                if j < sig.len()
                    && tokens[sig[j]].text == "("
                    && let Some(close) = matching_paren(&tokens, &sig, j)
                {
                    add_param_idents(&tokens, &sig, j + 1, close, &mut locals);
                }
            } else if name == "catch" {
                if k + 1 < sig.len()
                    && tokens[sig[k + 1]].text == "("
                    && let Some(close) = matching_paren(&tokens, &sig, k + 1)
                {
                    add_param_idents(&tokens, &sig, k + 2, close, &mut locals);
                }
            } else if k + 1 < sig.len() && tokens[sig[k + 1]].text == "(" {
                let before_ok = k == 0 || tokens[sig[k - 1]].text != ".";
                if before_ok
                    && !matches!(name, "if" | "for" | "while" | "switch" | "with")
                    && let Some(close) = matching_paren(&tokens, &sig, k + 1)
                    && close + 1 < sig.len()
                    && matches!(tokens[sig[close + 1]].text.as_str(), "{" | "=>")
                {
                    add_param_idents(&tokens, &sig, k + 2, close, &mut locals);
                }
            }
        } else if tok.text == "=>" {
            if k > 0 && tokens[sig[k - 1]].text == ")" {
                // search backwards for the matching opening bracket
                let mut depth = 0i32;
                let mut open = None;
                let mut p = k - 1;
                loop {
                    match tokens[sig[p]].text.as_str() {
                        ")" => depth += 1,
                        "(" => {
                            depth -= 1;
                            if depth == 0 {
                                open = Some(p);
                                break;
                            }
                        }
                        _ => {}
                    }
                    if p == 0 {
                        break;
                    }
                    p -= 1;
                }
                if let Some(op) = open {
                    add_param_idents(&tokens, &sig, op + 1, k - 1, &mut locals);
                }
            } else if k > 0
                && tokens[sig[k - 1]].kind == JsTokKind::Ident
                && !is_js_word(&tokens[sig[k - 1]].text)
            {
                locals.insert(tokens[sig[k - 1]].text.clone());
            }
        }
        k += 1;
    }
    locals
}

fn rewrite_modern_code(
    code: &str,
    context_vars: &[String],
    ref_names: &[String],
    free_names: &[String],
    scope: &[String],
    extra_locals: &[String],
) -> String {
    let tokens = tokenize_js(code);
    let locals = collect_local_names(code, scope, extra_locals);
    let mut out = String::with_capacity(code.len() + 16);
    for (idx, tok) in tokens.iter().enumerate() {
        if tok.kind == JsTokKind::Ident {
            let name = tok.text.as_str();
            let prev = prev_sig(&tokens, idx).map(|t| t.text.as_str()).unwrap_or("");
            let next = next_sig(&tokens, idx).map(|t| t.text.as_str()).unwrap_or("");
            let prev_dot = prev == "." || prev.ends_with('.');
            let is_obj_key = next == ":" && prev != "?";
            if !prev_dot && !is_obj_key && !locals.contains(name) {
                if name == "props" || name == "state" {
                    out.push_str("this");
                    continue;
                }
                if context_vars.iter().any(|v| v == name)
                    || ref_names.iter().any(|v| v == name)
                    || free_names.iter().any(|v| v == name)
                {
                    out.push_str("this.");
                    out.push_str(name);
                    continue;
                }
            }
        }
        out.push_str(&tok.text);
    }
    out
}

fn free_idents_in_code(
    code: &str,
    known: &HashSet<String>,
    scope: &[String],
) -> Vec<String> {
    let tokens = tokenize_js(code);
    let locals = collect_local_names(code, scope, &[]);
    let mut out = Vec::new();
    for (idx, tok) in tokens.iter().enumerate() {
        if tok.kind != JsTokKind::Ident {
            continue;
        }
        let name = tok.text.as_str();
        let prev = prev_sig(&tokens, idx).map(|t| t.text.as_str()).unwrap_or("");
        let next = next_sig(&tokens, idx).map(|t| t.text.as_str()).unwrap_or("");
        if prev == "." || prev.ends_with('.') {
            continue;
        }
        if next == ":" && prev != "?" {
            continue;
        }
        if name == "props" || name == "state" || name == "this" {
            continue;
        }
        if locals.contains(name)
            || known.contains(name)
            || is_js_word(name)
            || is_js_global(name)
        {
            continue;
        }
        if !out.iter().any(|v| v == name) {
            out.push(name.to_string());
        }
    }
    out
}

fn code_identifiers(code: &str) -> Vec<String> {
    let mut out = Vec::new();
    for tok in tokenize_js(code) {
        if tok.kind == JsTokKind::Ident && !out.contains(&tok.text) {
            out.push(tok.text);
        }
    }
    out
}

fn quote_norm(code: &str) -> String {
    normalize_quotes_safe(code)
}

fn is_statement_semicolon_needed(line: &str) -> bool {
    let t = line.trim();
    if t.is_empty()
        || t.starts_with("//")
        || t.starts_with("/*")
        || t.starts_with("case ")
        || t.starts_with("default:")
        || t.starts_with('@')
    {
        return false;
    }
    let last = t.chars().last().unwrap_or('\0');
    if matches!(last, ';' | '{' | '}' | ':' | ',' | '(' | '[' | '=' | '?' | '>' | '+'
        | '-' | '*' | '/' | '%' | '&' | '|' | '^' | '!' | '~' | '.')
    {
        return false;
    }
    if matches!(t, "else" | "try" | "finally" | "do") {
        return false;
    }
    true
}

fn add_missing_semicolons(code: &str) -> String {
    let mut lines = Vec::new();
    for line in code.split('\n') {
        let t = line.trim_end();
        if t.trim().is_empty() {
            continue;
        }
        if is_statement_semicolon_needed(t) {
            lines.push(format!("{t};"));
        } else {
            lines.push(t.to_string());
        }
    }
    lines.join("\n")
}

fn brace_delta(line: &str) -> i32 {
    let chars: Vec<char> = line.chars().collect();
    let mut i = 0usize;
    let mut delta = 0i32;
    let mut quote: Option<char> = None;
    while i < chars.len() {
        let c = chars[i];
        if let Some(q) = quote {
            if c == '\\' {
                i += 2;
                continue;
            }
            if c == q {
                quote = None;
            }
            i += 1;
            continue;
        }
        if c == '\'' || c == '"' || c == '`' {
            quote = Some(c);
        } else if c == '/' && i + 1 < chars.len() && chars[i + 1] == '/' {
            break;
        } else if c == '{' {
            delta += 1;
        } else if c == '}' {
            delta -= 1;
        }
        i += 1;
    }
    delta
}

fn reindent_js_lines(code: &str, base_indent: usize) -> Vec<String> {
    let mut out = Vec::new();
    let mut depth = 0i32;
    for line in code.split('\n') {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let leading_close = if trimmed.starts_with('}') || trimmed.starts_with(')') {
            1
        } else {
            0
        };
        let display_depth = (depth - leading_close).max(0) as usize;
        out.push(format!(
            "{}{}",
            " ".repeat(base_indent + display_depth * 2),
            trimmed
        ));
        depth = (depth + brace_delta(trimmed)).max(0);
    }
    out
}

fn normalize_js_block(
    code: &str,
    context_vars: &[String],
    ref_names: &[String],
    free_names: &[String],
    scope: &[String],
    extra_locals: &[String],
) -> String {
    let rewritten = rewrite_modern_code(
        code,
        context_vars,
        ref_names,
        free_names,
        scope,
        extra_locals,
    );
    let normalized = quote_norm(&rewritten);
    add_missing_semicolons(&normalized)
}

fn inline_expr(code: &str) -> String {
    let t = code.trim();
    if !t.contains('\n') {
        return t.to_string();
    }
    t.split('\n')
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

fn escape_template_text(text: &str) -> String {
    let mut out = String::new();
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c == '\\' {
            out.push_str("\\\\");
            i += 1;
        } else if c == '`' {
            out.push_str("\\`");
            i += 1;
        } else if c == '$' && i + 1 < chars.len() && chars[i + 1] == '{' {
            out.push_str("\\${");
            i += 2;
        } else {
            out.push(c);
            i += 1;
        }
    }
    out
}

fn escape_attr_static(text: &str) -> String {
    let escaped = escape_template_text(text);
    escaped
        .replace('&', "&amp;")
        .replace('"', "&quot;")
        .replace('<', "&lt;")
}

fn normalize_static_text(raw: &str) -> String {
    if raw.is_empty() {
        return String::new();
    }
    let leading: String = raw.chars().take_while(|c| c.is_whitespace()).collect();
    let trailing_rev: String = raw
        .chars()
        .rev()
        .take_while(|c| c.is_whitespace())
        .collect();
    let trailing: String = trailing_rev.chars().rev().collect();
    let trim_leading = leading.contains('\n');
    let trim_trailing = trailing.contains('\n');
    let mut out = String::new();
    let mut prev_space = false;
    for c in raw.chars() {
        if c.is_whitespace() {
            if !prev_space {
                out.push(' ');
                prev_space = true;
            }
        } else {
            out.push(c);
            prev_space = false;
        }
    }
    if trim_leading && out.starts_with(' ') {
        out.remove(0);
    }
    if trim_trailing && out.ends_with(' ') {
        out.pop();
    }
    out
}

struct ModernProp {
    name: String,
    type_name: String,
    default_raw: Option<String>,
}

struct ModernStateField {
    name: String,
    raw_code: String,
}

enum ContextInit {
    Missing,
    Empty,
    Object(Vec<(String, String)>),
    Expr(String),
}

struct ModernContextField {
    name: String,
    init: ContextInit,
}

struct ModernInfo {
    props: Vec<ModernProp>,
    state_fields: Vec<ModernStateField>,
    state_members: Vec<String>,
    refs: Vec<String>,
    context_vars: Vec<String>,
    contexts: Vec<ModernContextField>,
    free_names: Vec<String>,
}

impl ModernInfo {
    fn rewrite(&self, code: &str, scope: &[String], extra: &[String]) -> String {
        rewrite_modern_code(
            code,
            &self.context_vars,
            &self.refs,
            &self.free_names,
            scope,
            extra,
        )
    }

    fn expr(&self, code: &str, scope: &[String]) -> String {
        inline_expr(&quote_norm(&self.rewrite(code, scope, &[])))
    }
}

struct CodeUse {
    code: String,
    scope: Vec<String>,
    locals: Vec<String>,
}

fn push_code_use(
    uses: &mut Vec<CodeUse>,
    code: &str,
    scope: &[String],
    locals: &[String],
) {
    if !code.trim().is_empty() {
        uses.push(CodeUse {
            code: code.to_string(),
            scope: scope.to_vec(),
            locals: locals.to_vec(),
        });
    }
}

fn is_simple_ident(s: &str) -> bool {
    let mut chars = s.chars();
    match chars.next() {
        Some(c) if is_ident_start(c) => chars.all(is_ident_char),
        _ => false,
    }
}

fn strip_quotes(s: &str) -> String {
    let t = s.trim();
    for q in ['\'', '"'] {
        if t.len() >= 2 && t.starts_with(q) && t.ends_with(q) {
            return t[1..t.len() - 1].to_string();
        }
    }
    t.to_string()
}

fn static_value_string(value: &Value) -> Option<String> {
    match value {
        Value::String(s) => Some(s.clone()),
        Value::Number(n) => Some(n.to_string()),
        Value::Bool(b) => Some(b.to_string()),
        _ => None,
    }
}

fn code_contains_props_children(code: &str) -> bool {
    let tokens = tokenize_js(code);
    let sig = significant_indices(&tokens);
    for w in sig.windows(3) {
        let a = &tokens[w[0]];
        let b = &tokens[w[1]];
        let c = &tokens[w[2]];
        if a.kind == JsTokKind::Ident
            && a.text == "props"
            && b.text == "."
            && c.kind == JsTokKind::Ident
            && c.text == "children"
        {
            return true;
        }
    }
    false
}

fn walk_tree_nodes<'a>(node: &'a Value, f: &mut dyn FnMut(&'a Value)) {
    f(node);
    for child in node_children(node) {
        walk_tree_nodes(child, f);
    }
    if let Some(else_val) = node.get("meta").and_then(|m| m.get("else")) {
        if let Some(arr) = else_val.as_array() {
            for v in arr {
                if v.is_object() {
                    walk_tree_nodes(v, f);
                }
            }
        } else if else_val.is_object() {
            walk_tree_nodes(else_val, f);
        }
    }
}

fn scan_children_usage(comp: &Value) -> (bool, bool) {
    let mut exact = false;
    let mut needs = false;
    let mut scan_code = |code: &str, is_text: bool| {
        if is_text && code.trim() == "props.children" {
            exact = true;
        } else if code_contains_props_children(code) {
            needs = true;
        }
    };
    if let Some(defaults) = comp.get("defaultProps").and_then(Value::as_object) {
        for val in defaults.values() {
            if let Some(code) = val.get("code").and_then(Value::as_str) {
                scan_code(code, false);
            }
        }
    }
    if let Some(state) = comp.get("state").and_then(Value::as_object) {
        for val in state.values() {
            if let Some(code) = val.get("code").and_then(Value::as_str) {
                scan_code(code, false);
            }
        }
    }
    if let Some(hooks) = comp.get("hooks").and_then(Value::as_object) {
        for val in hooks.values() {
            let entries: Vec<&Value> = if let Some(arr) = val.as_array() {
                arr.iter().collect()
            } else if val.is_object() {
                vec![val]
            } else {
                Vec::new()
            };
            for entry in entries {
                if let Some(code) = entry.get("code").and_then(Value::as_str) {
                    scan_code(code, false);
                }
            }
        }
    }
    if let Some(set) = comp
        .get("context")
        .and_then(|c| c.get("set"))
        .and_then(Value::as_object)
    {
        for entry in set.values() {
            if let Some(r) = entry.get("ref").and_then(Value::as_str) {
                scan_code(r, false);
            }
            if let Some(values) = entry.get("value").and_then(Value::as_object) {
                for v in values.values() {
                    if let Some(code) = v.get("code").and_then(Value::as_str) {
                        scan_code(code, false);
                    } else if let Some(r) = v.get("ref").and_then(Value::as_str) {
                        scan_code(r, false);
                    }
                }
            }
        }
    }
    if let Some(children) = comp.get("children").and_then(Value::as_array) {
        for child in children {
            walk_tree_nodes(child, &mut |node| {
                if let Some(b) = bindings(node) {
                    for (key, val) in b {
                        if let Some(code) = val.get("code").and_then(Value::as_str) {
                            scan_code(code, key == "_text");
                        }
                    }
                }
            });
        }
    }
    (exact, needs)
}

fn split_top_level_commas(inner: &str) -> Vec<String> {
    let chars: Vec<char> = inner.chars().collect();
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut depth = 0i32;
    let mut quote: Option<char> = None;
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if let Some(q) = quote {
            cur.push(c);
            if c == '\\' && i + 1 < chars.len() {
                i += 1;
                cur.push(chars[i]);
            } else if c == q {
                quote = None;
            }
            i += 1;
            continue;
        }
        match c {
            '\'' | '"' | '`' => {
                quote = Some(c);
                cur.push(c);
            }
            '(' | '[' | '{' => {
                depth += 1;
                cur.push(c);
            }
            ')' | ']' | '}' => {
                depth -= 1;
                cur.push(c);
            }
            ',' if depth == 0 => {
                out.push(cur.trim().to_string());
                cur.clear();
            }
            _ => cur.push(c),
        }
        i += 1;
    }
    if !cur.trim().is_empty() {
        out.push(cur.trim().to_string());
    }
    out
}

fn is_number_literal(s: &str) -> bool {
    let t = s.trim();
    if t.is_empty() {
        return false;
    }
    let rest = t.strip_prefix('-').unwrap_or(t);
    if let Some(hex) = rest.strip_prefix("0x").or_else(|| rest.strip_prefix("0X")) {
        return !hex.is_empty() && hex.chars().all(|c| c.is_ascii_hexdigit());
    }
    let mut has_digit = false;
    for c in rest.chars() {
        if c.is_ascii_digit() {
            has_digit = true;
        } else if !matches!(c, '.' | 'e' | 'E' | '+' | '-') {
            return false;
        }
    }
    has_digit
}

fn infer_literal_type(code: &str) -> String {
    let t = code.trim();
    if t.is_empty() {
        return "any".to_string();
    }
    let first = t.chars().next().unwrap_or('\0');
    let last = t.chars().last().unwrap_or('\0');
    if ((first == '\'' && last == '\'')
        || (first == '"' && last == '"')
        || (first == '`' && last == '`'))
        && t.len() >= 2
    {
        return "string".to_string();
    }
    if t == "true" || t == "false" {
        return "boolean".to_string();
    }
    if is_number_literal(t) {
        return "number".to_string();
    }
    if t.starts_with('[') && t.ends_with(']') && t.len() >= 2 {
        let inner = t[1..t.len() - 1].trim();
        if inner.is_empty() {
            return "any[]".to_string();
        }
        let parts = split_top_level_commas(inner);
        if parts.is_empty() {
            return "any[]".to_string();
        }
        let mut elem_type: Option<String> = None;
        for part in parts {
            let pt = infer_literal_type(&part);
            if pt == "any" || pt.ends_with("[]") && pt != "any[]" {
                return "any[]".to_string();
            }
            if pt == "any" {
                return "any[]".to_string();
            }
            match &elem_type {
                Some(prev) if prev != &pt => return "any[]".to_string(),
                None => elem_type = Some(pt),
                _ => {}
            }
        }
        return format!("{}[]", elem_type.unwrap_or_else(|| "any".to_string()));
    }
    "any".to_string()
}

fn collect_modern_props(
    comp: &Value,
    exact_children: bool,
    needs_children: bool,
) -> Vec<ModernProp> {
    let mut props: Vec<ModernProp> = Vec::new();
    if let Some(defaults) = comp.get("defaultProps").and_then(Value::as_object) {
        for (key, val) in defaults {
            if key == "children" && exact_children && !needs_children {
                continue;
            }
            let raw = val
                .get("code")
                .and_then(Value::as_str)
                .unwrap_or("undefined")
                .to_string();
            let type_name = infer_literal_type(&raw);
            props.push(ModernProp {
                name: key.clone(),
                type_name,
                default_raw: Some(raw),
            });
        }
    }
    for name in collect_props(comp) {
        if name == "children" && !needs_children {
            continue;
        }
        if props.iter().any(|p| p.name == name) {
            continue;
        }
        props.push(ModernProp {
            name,
            type_name: "any".to_string(),
            default_raw: None,
        });
    }
    props
}

fn collect_modern_state(comp: &Value) -> (Vec<ModernStateField>, Vec<String>) {
    let mut fields = Vec::new();
    let mut members = Vec::new();
    if let Some(state) = comp.get("state").and_then(Value::as_object) {
        for (key, val) in state {
            let kind = val.get("type").and_then(Value::as_str).unwrap_or("property");
            let code = val
                .get("code")
                .and_then(Value::as_str)
                .unwrap_or("undefined")
                .to_string();
            if matches!(kind, "property" | "normal" | "function") {
                fields.push(ModernStateField {
                    name: key.clone(),
                    raw_code: code,
                });
            } else {
                members.push(code);
            }
        }
    }
    (fields, members)
}

fn ref_name_from_code(code: &str) -> String {
    let t = code.trim();
    if let Some(rest) = t.strip_prefix("this.")
        && is_simple_ident(rest)
    {
        return rest.to_string();
    }
    if is_simple_ident(t) {
        return t.to_string();
    }
    let idents = code_identifiers(t);
    idents.last().cloned().unwrap_or_else(|| t.to_string())
}

fn collect_refs(comp: &Value) -> Vec<String> {
    let mut refs: Vec<String> = Vec::new();
    let mut push = |name: String| {
        if !name.is_empty() && !refs.contains(&name) {
            refs.push(name);
        }
    };
    if let Some(map) = comp.get("refs").and_then(Value::as_object) {
        for key in map.keys() {
            push(key.clone());
        }
    }
    if let Some(children) = comp.get("children").and_then(Value::as_array) {
        for child in children {
            walk_tree_nodes(child, &mut |node| {
                if let Some(code) = binding_code(node, "ref") {
                    push(ref_name_from_code(code));
                }
            });
        }
    }
    refs
}

fn context_entry_init(entry: &Value) -> ContextInit {
    if let Some(value) = entry.get("value") {
        if let Some(obj) = value.as_object() {
            if obj.is_empty() {
                return ContextInit::Empty;
            }
            if let Some(code) = obj.get("code").and_then(Value::as_str) {
                return ContextInit::Expr(code.to_string());
            }
            if let Some(r) = obj.get("ref").and_then(Value::as_str)
                && obj.len() == 1
            {
                return ContextInit::Expr(r.to_string());
            }
            let mut parts = Vec::new();
            for (k, v) in obj {
                if let Some(code) = v.get("code").and_then(Value::as_str) {
                    parts.push((k.clone(), code.to_string()));
                } else if let Some(r) = v.get("ref").and_then(Value::as_str) {
                    parts.push((k.clone(), r.to_string()));
                }
            }
            if parts.is_empty() {
                return ContextInit::Empty;
            }
            return ContextInit::Object(parts);
        } else if let Some(s) = value.as_str() {
            return ContextInit::Expr(s.to_string());
        }
    }
    if let Some(r) = entry.get("ref").and_then(Value::as_str) {
        return ContextInit::Expr(r.to_string());
    }
    ContextInit::Empty
}

fn find_context_set<'a>(
    set: Option<&'a Map<String, Value>>,
    get_path: &str,
    get_name: &str,
) -> Option<&'a Value> {
    let set = set?;
    if !get_path.is_empty()
        && let Some(v) = set.get(get_path)
    {
        return Some(v);
    }
    let target = strip_quotes(get_name);
    for (key, val) in set {
        let entry_name = val.get("name").and_then(Value::as_str).unwrap_or("");
        if entry_name == get_name
            || strip_quotes(entry_name) == target
            || key == get_name
            || strip_quotes(key) == target
            || key == target.as_str()
        {
            return Some(val);
        }
    }
    None
}

fn collect_context_vars(comp: &Value) -> Vec<String> {
    comp.get("context")
        .and_then(|c| c.get("get"))
        .and_then(Value::as_object)
        .map(|m| m.keys().cloned().collect())
        .unwrap_or_default()
}

fn collect_contexts(comp: &Value) -> Vec<ModernContextField> {
    let Some(get) = comp
        .get("context")
        .and_then(|c| c.get("get"))
        .and_then(Value::as_object)
    else {
        return Vec::new();
    };
    let set = comp
        .get("context")
        .and_then(|c| c.get("set"))
        .and_then(Value::as_object);
    let mut out = Vec::new();
    for (var, entry) in get {
        let name = entry.get("name").and_then(Value::as_str).unwrap_or("");
        let path = entry.get("path").and_then(Value::as_str).unwrap_or("");
        let init = match find_context_set(set, path, name) {
            Some(set_entry) => context_entry_init(set_entry),
            None => ContextInit::Missing,
        };
        out.push(ModernContextField {
            name: var.clone(),
            init,
        });
    }
    out
}

fn node_scope_names(node: &Value) -> Vec<String> {
    let mut names = Vec::new();
    if let Some(scope) = node.get("scope").and_then(Value::as_object) {
        for key in ["forName", "indexName", "collectionName"] {
            if let Some(name) = scope.get(key).and_then(Value::as_str)
                && !name.is_empty()
            {
                names.push(name.to_string());
            }
        }
    }
    names
}

fn has_for_node(comp: &Value) -> bool {
    let mut found = false;
    if let Some(children) = comp.get("children").and_then(Value::as_array) {
        for child in children {
            walk_tree_nodes(child, &mut |node| {
                if node_name(node) == "For" {
                    found = true;
                }
            });
        }
    }
    found
}

fn has_spread_binding(comp: &Value) -> bool {
    let mut found = false;
    if let Some(children) = comp.get("children").and_then(Value::as_array) {
        for child in children {
            walk_tree_nodes(child, &mut |node| {
                if let Some(b) = bindings(node) {
                    for val in b.values() {
                        if val.get("type").and_then(Value::as_str) == Some("spread") {
                            found = true;
                        }
                    }
                }
            });
        }
    }
    found
}

fn has_show_else_binding(comp: &Value) -> bool {
    let mut found = false;
    if let Some(children) = comp.get("children").and_then(Value::as_array) {
        for child in children {
            walk_tree_nodes(child, &mut |node| {
                if node_name(node) == "Show"
                    && show_else_nodes(node).is_empty()
                    && binding_code(node, "else").is_some()
                {
                    found = true;
                }
            });
        }
    }
    found
}

fn collect_tag_names(comp: &Value) -> HashSet<String> {
    let mut tags = HashSet::new();
    if let Some(children) = comp.get("children").and_then(Value::as_array) {
        for child in children {
            walk_tree_nodes(child, &mut |node| {
                let name = node_name(node);
                if !name.is_empty() {
                    tags.insert(name.to_string());
                }
            });
        }
    }
    tags
}

fn identifier_refs(code: &str) -> Vec<String> {
    let tokens = tokenize_js(code);
    let mut out = Vec::new();
    for (idx, tok) in tokens.iter().enumerate() {
        if tok.kind != JsTokKind::Ident {
            continue;
        }
        let prev = prev_sig(&tokens, idx).map(|t| t.text.as_str()).unwrap_or("");
        let next = next_sig(&tokens, idx).map(|t| t.text.as_str()).unwrap_or("");
        if prev == "." || prev.ends_with('.') {
            continue;
        }
        if next == ":" && prev != "?" {
            continue;
        }
        if !out.contains(&tok.text) {
            out.push(tok.text.clone());
        }
    }
    out
}

fn collect_code_uses(comp: &Value, info: &ModernInfo) -> Vec<CodeUse> {
    let mut uses = Vec::new();
    let empty: Vec<String> = Vec::new();
    for prop in &info.props {
        if let Some(raw) = &prop.default_raw {
            push_code_use(&mut uses, raw, &empty, &empty);
        }
    }
    for field in &info.state_fields {
        push_code_use(&mut uses, &field.raw_code, &empty, &empty);
    }
    for code in &info.state_members {
        push_code_use(&mut uses, code, &empty, &empty);
    }
    for ctx in &info.contexts {
        match &ctx.init {
            ContextInit::Object(parts) => {
                for (_, code) in parts {
                    push_code_use(&mut uses, code, &empty, &empty);
                }
            }
            ContextInit::Expr(code) => push_code_use(&mut uses, code, &empty, &empty),
            _ => {}
        }
    }
    if let Some(hooks) = comp.get("hooks").and_then(Value::as_object) {
        for key in ["onMount", "onUpdate"] {
            if let Some(arr) = hooks.get(key).and_then(Value::as_array) {
                for hook in arr {
                    if let Some(code) = hook.get("code").and_then(Value::as_str) {
                        push_code_use(&mut uses, code, &empty, &empty);
                    }
                }
            }
        }
        if let Some(unmount) = hooks.get("onUnMount") {
            let entries: Vec<&Value> = if let Some(arr) = unmount.as_array() {
                arr.iter().collect()
            } else if unmount.is_object() {
                vec![unmount]
            } else {
                Vec::new()
            };
            for hook in entries {
                if let Some(code) = hook.get("code").and_then(Value::as_str) {
                    push_code_use(&mut uses, code, &empty, &empty);
                }
            }
        }
    }
    fn collect_node(node: &Value, scope: &[String], uses: &mut Vec<CodeUse>) {
        if let Some(b) = bindings(node) {
            for (key, val) in b {
                if matches!(key.as_str(), "css" | "key" | "ref") {
                    continue;
                }
                if key == "else" && node_name(node) == "Show" {
                    continue;
                }
                let code = val.get("code").and_then(Value::as_str).unwrap_or("");
                if code.trim().is_empty() {
                    continue;
                }
                let btype = val.get("type").and_then(Value::as_str).unwrap_or("");
                if btype == "spread" {
                    push_code_use(uses, code, scope, &[]);
                } else if is_event_key(key) {
                    let args: Vec<String> = val
                        .get("arguments")
                        .and_then(Value::as_array)
                        .map(|a| {
                            a.iter()
                                .filter_map(Value::as_str)
                                .map(str::to_string)
                                .collect()
                        })
                        .unwrap_or_default();
                    push_code_use(uses, code, scope, &args);
                } else {
                    push_code_use(uses, code, scope, &[]);
                }
            }
        }
        let mut child_scope = scope.to_vec();
        if node_name(node) == "For" {
            child_scope.extend(node_scope_names(node));
        }
        for child in node_children(node) {
            collect_node(child, &child_scope, uses);
        }
        if let Some(else_val) = node.get("meta").and_then(|m| m.get("else")) {
            if let Some(arr) = else_val.as_array() {
                for v in arr {
                    if v.is_object() {
                        collect_node(v, &child_scope, uses);
                    }
                }
            } else if else_val.is_object() {
                collect_node(else_val, &child_scope, uses);
            }
        }
    }
    if let Some(children) = comp.get("children").and_then(Value::as_array) {
        for child in children {
            collect_node(child, &empty, &mut uses);
        }
    }
    uses
}

fn build_import_lines(path: &str, kept: &[(String, Option<String>)]) -> Vec<String> {
    let mut defaults = Vec::new();
    let mut named = Vec::new();
    let mut namespaces = Vec::new();
    for (local, imported) in kept {
        match imported.as_deref() {
            Some("default") => defaults.push(local.clone()),
            Some("*") => namespaces.push(local.clone()),
            Some(name) => {
                if name == local {
                    named.push(local.clone());
                } else {
                    named.push(format!("{name} as {local}"));
                }
            }
            None => {}
        }
    }
    if let Some(ns) = namespaces.first() {
        if named.is_empty() {
            if let Some(def) = defaults.first() {
                return vec![format!("import {def}, * as {ns} from \"{path}\";")];
            }
            return vec![format!("import * as {ns} from \"{path}\";")];
        }
        let mut out = Vec::new();
        if let Some(def) = defaults.first() {
            out.push(format!("import {def} from \"{path}\";"));
        }
        out.push(format!("import * as {ns} from \"{path}\";"));
        out.push(format!(
            "import {{ {} }} from \"{path}\";",
            named.join(", ")
        ));
        return out;
    }
    if let Some(def) = defaults.first() {
        if named.is_empty() {
            vec![format!("import {def} from \"{path}\";")]
        } else {
            vec![format!(
                "import {def}, {{ {} }} from \"{path}\";",
                named.join(", ")
            )]
        }
    } else if !named.is_empty() {
        vec![format!(
            "import {{ {} }} from \"{path}\";",
            named.join(", ")
        )]
    } else {
        Vec::new()
    }
}

fn render_modern_imports(comp: &Value, uses: &[CodeUse]) -> Vec<String> {
    let mut code_refs: HashSet<String> = HashSet::new();
    for u in uses {
        for id in identifier_refs(&u.code) {
            code_refs.insert(id);
        }
    }
    let tags = collect_tag_names(comp);
    let mut lines = Vec::new();
    let Some(imports) = comp.get("imports").and_then(Value::as_array) else {
        return lines;
    };
    for imp in imports {
        let raw_path = imp.get("path").and_then(Value::as_str).unwrap_or("");
        if raw_path.starts_with("@builder.io/mitosis") {
            continue;
        }
        if let Some(line) = super::render_extra_import(imp, "lit", true) {
            lines.push(line);
            continue;
        }
        let Some(map) = imp.get("imports").and_then(Value::as_object) else {
            continue;
        };
        let path = super::rewrite_import_path(raw_path, "lit", true);
        let mut kept: Vec<(String, Option<String>)> = Vec::new();
        let mut tag_only = false;
        for (local, val) in map {
            let imported = val.as_str().map(str::to_string);
            if code_refs.contains(local) {
                kept.push((local.clone(), imported));
            } else if tags.contains(local) {
                tag_only = true;
            }
        }
        if !kept.is_empty() {
            lines.extend(build_import_lines(&path, &kept));
        } else if tag_only {
            lines.push(format!("import \"{path}\";"));
        }
    }
    lines
}

fn is_text_leaf(node: &Value) -> bool {
    prop_string(node, "_text").is_some()
}

fn is_text_like(node: &Value) -> bool {
    is_text_leaf(node) || is_binding_text_node(node)
}

fn children_is_prop(info: &ModernInfo) -> bool {
    info.props.iter().any(|p| p.name == "children")
}

fn is_children_slot(node: &Value, info: &ModernInfo) -> bool {
    !children_is_prop(info)
        && binding_code(node, "_text")
            .is_some_and(|code| code.trim() == "props.children")
}

fn show_else_nodes(node: &Value) -> Vec<&Value> {
    let Some(else_val) = node.get("meta").and_then(|m| m.get("else")) else {
        return Vec::new();
    };
    if else_val.is_null() {
        return Vec::new();
    }
    let mut out = Vec::new();
    if let Some(arr) = else_val.as_array() {
        for v in arr {
            if v.is_object() && !is_empty_text_node(v) {
                out.push(v);
            }
        }
    } else if else_val.is_object() && !is_empty_text_node(else_val) {
        out.push(else_val);
    }
    out
}

fn for_inner_scope(node: &Value, scope: &[String]) -> Vec<String> {
    let mut inner = scope.to_vec();
    inner.extend(node_scope_names(node));
    inner
}

fn for_params(node: &Value) -> String {
    let scope = node.get("scope");
    let get = |key: &str| {
        scope
            .and_then(|s| s.get(key))
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
    };
    let item = get("forName").unwrap_or("item");
    match get("indexName") {
        Some(index) => format!("{item}, {index}"),
        None => item.to_string(),
    }
}

fn render_static_text(node: &Value) -> String {
    let raw = prop_string(node, "_text").unwrap_or_default();
    escape_template_text(&normalize_static_text(&raw))
}

fn render_text_binding_inline(node: &Value, info: &ModernInfo, scope: &[String]) -> String {
    if is_children_slot(node, info) {
        return "<slot></slot>".to_string();
    }
    let code = binding_code(node, "_text").unwrap_or("");
    format!("${{{}}}", info.expr(code, scope))
}

fn render_show_inline(node: &Value, info: &ModernInfo, scope: &[String]) -> String {
    let cond = info.expr(binding_code(node, "when").unwrap_or("false"), scope);
    let true_nodes = filter_empty_children(node);
    let true_inner = render_fragment_inline(&true_nodes, info, scope);
    let else_nodes = show_else_nodes(node);
    let else_part = if else_nodes.is_empty() {
        "null".to_string()
    } else {
        format!(
            "html`{}`",
            render_fragment_inline(&else_nodes, info, scope)
        )
    };
    format!("${{{cond} ? html`{true_inner}` : {else_part}}}")
}

fn render_for_inline(node: &Value, info: &ModernInfo, scope: &[String]) -> String {
    let each = info.expr(binding_code(node, "each").unwrap_or("[]"), scope);
    let inner_scope = for_inner_scope(node, scope);
    let params = for_params(node);
    let children = filter_empty_children(node);
    let body = render_fragment_inline(&children, info, &inner_scope);
    format!("${{{each}?.map(({params}) => html`{body}`)}}")
}

fn render_slot_inline(node: &Value, info: &ModernInfo, scope: &[String]) -> String {
    let attrs = collect_modern_attrs(node, info, scope, "slot");
    let attr_part = if attrs.is_empty() {
        String::new()
    } else {
        format!(" {}", attrs.join(" "))
    };
    let children = filter_empty_children(node);
    let inner = render_fragment_inline(&children, info, scope);
    format!("<slot{attr_part}>{inner}</slot>")
}

fn render_inline(node: &Value, info: &ModernInfo, scope: &[String]) -> String {
    if is_text_leaf(node) {
        return render_static_text(node);
    }
    if is_binding_text_node(node) {
        return render_text_binding_inline(node, info, scope);
    }
    let name = node_name(node);
    if name == "Fragment" {
        let children = filter_empty_children(node);
        return render_fragment_inline(&children, info, scope);
    }
    if name == "Show" {
        return render_show_inline(node, info, scope);
    }
    if name == "For" {
        return render_for_inline(node, info, scope);
    }
    if name == "Slot" {
        return render_slot_inline(node, info, scope);
    }
    let tag = get_custom_tag_name(name);
    let attrs = collect_modern_attrs(node, info, scope, &tag);
    let attr_part = if attrs.is_empty() {
        String::new()
    } else {
        format!(" {}", attrs.join(" "))
    };
    if is_self_closing_tag(name) {
        return format!("<{tag}{attr_part} />");
    }
    let children = filter_empty_children(node);
    let inner = render_fragment_inline(&children, info, scope);
    format!("<{tag}{attr_part}>{inner}</{tag}>")
}

fn render_fragment_inline(nodes: &[&Value], info: &ModernInfo, scope: &[String]) -> String {
    let mut out = String::new();
    let mut prev_binding = false;
    for child in nodes {
        if is_empty_text_node(child) {
            continue;
        }
        let binding = is_binding_text_node(child);
        if prev_binding && binding {
            out.push(' ');
        }
        out.push_str(&render_inline(child, info, scope));
        prev_binding = binding;
    }
    out
}

fn node_should_block(node: &Value, info: &ModernInfo, scope: &[String]) -> bool {
    if is_text_like(node) {
        return false;
    }
    let name = node_name(node);
    if name == "Slot" {
        return false;
    }
    if name == "Fragment" {
        return filter_empty_children(node)
            .iter()
            .any(|child| node_should_block(child, info, scope));
    }
    if name == "For" {
        return render_for_inline(node, info, scope).chars().count() > 100;
    }
    if name == "Show" {
        return render_show_inline(node, info, scope).chars().count() > 120;
    }
    let children = filter_empty_children(node);
    if children.is_empty() || is_self_closing_tag(name) {
        return false;
    }
    if children.iter().any(|c| is_text_like(c)) {
        return false;
    }
    if children
        .iter()
        .any(|c| node_should_block(c, info, scope))
    {
        return true;
    }
    let inline_len = render_inline(node, info, scope).chars().count();
    (children.len() >= 2 && inline_len > 80) || inline_len > 160
}

fn fragment_should_inline(
    nodes: &[&Value],
    info: &ModernInfo,
    scope: &[String],
    limit: usize,
) -> bool {
    if nodes
        .iter()
        .any(|n| node_should_block(n, info, scope))
    {
        return false;
    }
    if nodes.iter().any(|n| is_text_like(n)) {
        return true;
    }
    render_fragment_inline(nodes, info, scope).chars().count() <= limit
}

fn render_html_expr_lines(
    nodes: &[&Value],
    info: &ModernInfo,
    scope: &[String],
    indent: usize,
    prefix: &str,
    suffix: &str,
) -> Vec<String> {
    let sp = " ".repeat(indent);
    if nodes.is_empty() {
        return vec![format!("{sp}{prefix}null{suffix}")];
    }
    if fragment_should_inline(nodes, info, scope, 120) {
        let body = render_fragment_inline(nodes, info, scope);
        return vec![format!("{sp}{prefix}html`{body}`{suffix}")];
    }
    let rel = render_fragment_lines(nodes, info, scope, 0);
    if rel.is_empty() {
        return vec![format!("{sp}{prefix}null{suffix}")];
    }
    if rel.len() == 1 {
        return vec![format!(
            "{sp}{prefix}html`{}`{suffix}",
            rel[0].trim_start()
        )];
    }
    let mut lines = Vec::new();
    lines.push(format!("{sp}{prefix}html`{}", rel[0]));
    for (idx, line) in rel.iter().enumerate().skip(1) {
        if idx + 1 == rel.len() {
            lines.push(format!("{sp}{line}`{suffix}"));
        } else {
            lines.push(format!("{sp}{line}"));
        }
    }
    lines
}

fn render_show_block_lines(
    node: &Value,
    info: &ModernInfo,
    scope: &[String],
    indent: usize,
) -> Vec<String> {
    let sp = " ".repeat(indent);
    let cond = info.expr(binding_code(node, "when").unwrap_or("false"), scope);
    let mut lines = vec![format!("{sp}${{{cond}")];
    let true_nodes = filter_empty_children(node);
    lines.extend(render_html_expr_lines(
        &true_nodes,
        info,
        scope,
        indent + 2,
        "? ",
        "",
    ));
    let else_nodes = show_else_nodes(node);
    if else_nodes.is_empty() {
        lines.push(format!("{}{}{}", " ".repeat(indent + 2), ": ", "null}"));
    } else {
        lines.extend(render_html_expr_lines(
            &else_nodes,
            info,
            scope,
            indent + 2,
            ": ",
            "}",
        ));
    }
    lines
}

fn render_for_block_lines(
    node: &Value,
    info: &ModernInfo,
    scope: &[String],
    indent: usize,
) -> Vec<String> {
    let sp = " ".repeat(indent);
    let each = info.expr(binding_code(node, "each").unwrap_or("[]"), scope);
    let inner_scope = for_inner_scope(node, scope);
    let params = for_params(node);
    let children = filter_empty_children(node);
    let mut lines = Vec::new();
    let mut open = format!("{sp}${{");
    open.push_str(&each);
    open.push_str("?.map(");
    lines.push(open);
    lines.extend(render_html_expr_lines(
        &children,
        info,
        &inner_scope,
        indent + 2,
        &format!("({params}) => "),
        "",
    ));
    lines.push(format!("{sp})}}"));
    lines
}

fn render_fragment_lines(
    nodes: &[&Value],
    info: &ModernInfo,
    scope: &[String],
    indent: usize,
) -> Vec<String> {
    let mut lines = Vec::new();
    for node in nodes {
        if is_empty_text_node(node) {
            continue;
        }
        lines.extend(render_node_lines(node, info, scope, indent));
    }
    lines
}

fn render_node_lines(
    node: &Value,
    info: &ModernInfo,
    scope: &[String],
    indent: usize,
) -> Vec<String> {
    let sp = " ".repeat(indent);
    if !node_should_block(node, info, scope) {
        return vec![format!("{}{}", sp, render_inline(node, info, scope))];
    }
    let name = node_name(node);
    if name == "Fragment" {
        let children = filter_empty_children(node);
        let mut lines = Vec::new();
        for child in children {
            lines.extend(render_node_lines(child, info, scope, indent));
        }
        return lines;
    }
    if name == "Show" {
        return render_show_block_lines(node, info, scope, indent);
    }
    if name == "For" {
        return render_for_block_lines(node, info, scope, indent);
    }
    let tag = get_custom_tag_name(name);
    let attrs = collect_modern_attrs(node, info, scope, &tag);
    let attr_part = if attrs.is_empty() {
        String::new()
    } else {
        format!(" {}", attrs.join(" "))
    };
    let mut lines = vec![format!("{sp}<{tag}{attr_part}>")];
    let children = filter_empty_children(node);
    for child in children {
        lines.extend(render_node_lines(child, info, scope, indent + 2));
    }
    lines.push(format!("{sp}</{tag}>"));
    lines
}

fn render_modern_event_attr(
    key: &str,
    binding: &Value,
    info: &ModernInfo,
    scope: &[String],
) -> String {
    let args: Vec<String> = binding
        .get("arguments")
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(Value::as_str)
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default();
    let raw_code = binding.get("code").and_then(Value::as_str).unwrap_or("");
    let normalized = normalize_js_block(
        raw_code,
        &info.context_vars,
        &info.refs,
        &info.free_names,
        scope,
        &args,
    );
    let joined = normalized
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    let tokens = tokenize_js(raw_code);
    let has_await = tokens.iter().enumerate().any(|(idx, tok)| {
        tok.kind == JsTokKind::Ident
            && tok.text == "await"
            && prev_sig(&tokens, idx).map(|t| t.text.as_str()) != Some(".")
    });
    let async_kw = if binding.get("async").and_then(Value::as_bool) == Some(true) || has_await {
        "async "
    } else {
        ""
    };
    let params = args.join(", ");
    let event = key[2..].to_ascii_lowercase();
    let block = if joined.is_empty() {
        "{}".to_string()
    } else {
        format!("{{ {joined} }}")
    };
    format!("@{event}=${{{async_kw}({params}) => {block}}}")
}

fn collect_modern_attrs(
    node: &Value,
    info: &ModernInfo,
    scope: &[String],
    _tag: &str,
) -> Vec<String> {
    let static_class = properties(node)
        .and_then(|p| p.get("class").or_else(|| p.get("className")))
        .and_then(static_value_string)
        .filter(|s| !s.is_empty());
    let dynamic_class_code = bindings(node)
        .and_then(|b| b.get("class").or_else(|| b.get("className")))
        .and_then(|v| v.get("code"))
        .and_then(Value::as_str)
        .filter(|s| !s.trim().is_empty());
    let class_attr = match (&static_class, dynamic_class_code) {
        (Some(base), Some(code)) => {
            let expr = info.expr(code, scope);
            Some(format!(
                "class=\"{} ${{{}}}\"",
                escape_attr_static(base),
                expr
            ))
        }
        (None, Some(code)) => Some(format!("class=${{{}}}", info.expr(code, scope))),
        (Some(base), None) => Some(format!("class=\"{}\"", escape_attr_static(base))),
        (None, None) => None,
    };
    let mut attrs = Vec::new();
    let mut class_emitted = false;
    if let Some(props) = properties(node) {
        for (key, value) in props {
            if key == "_text" || key == "css" || key == "key" || key.starts_with('$') {
                continue;
            }
            if key == "class" || key == "className" {
                if !class_emitted
                    && let Some(attr) = &class_attr
                {
                    attrs.push(attr.clone());
                    class_emitted = true;
                }
                continue;
            }
            match value {
                Value::Bool(true) => attrs.push(key.clone()),
                Value::Bool(false) | Value::Null => {}
                Value::String(s) => attrs.push(format!("{key}=\"{}\"", escape_attr_static(s))),
                other => attrs.push(format!(
                    "{key}=\"{}\"",
                    escape_attr_static(&other.to_string())
                )),
            }
        }
    }
    for (key, binding) in binding_order(node) {
        if key == "_text" || key == "css" || key == "key" || key.starts_with('$') {
            continue;
        }
        if key == "class" || key == "className" {
            if !class_emitted
                && let Some(attr) = &class_attr
            {
                attrs.push(attr.clone());
                class_emitted = true;
            }
            continue;
        }
        let btype = binding.get("type").and_then(Value::as_str).unwrap_or("");
        let raw_code = binding.get("code").and_then(Value::as_str).unwrap_or("");
        if btype == "spread" {
            let expr = info.expr(raw_code, scope);
            attrs.push(format!("${{spread({expr})}}"));
            continue;
        }
        if key == "ref" {
            let name = ref_name_from_code(raw_code);
            if !name.is_empty() {
                attrs.push(format!("ref=\"{}\"", escape_attr_static(&name)));
            }
            continue;
        }
        if is_event_key(key) {
            attrs.push(render_modern_event_attr(key, binding, info, scope));
            continue;
        }
        if raw_code.trim().is_empty() {
            continue;
        }
        if key == "style"
            && let Some(entries) = super::css::style_object_entries(raw_code)
        {
            let parts: Vec<String> = entries
                .into_iter()
                .map(|(k, v)| {
                    let prop = if k.starts_with("--") {
                        k
                    } else {
                        css_property_name(&k)
                    };
                    format!("{prop}: ${{{}}};", info.expr(&v, scope))
                })
                .collect();
            attrs.push(format!("style=\"{}\"", parts.join(" ")));
            continue;
        }
        let expr = info.expr(raw_code, scope);
        if key.contains('-') {
            attrs.push(format!("{key}=${{{expr}}}"));
        } else {
            attrs.push(format!(".{key}=${{{expr}}}"));
        }
    }
    attrs
}

fn render_modern_css(styles: &[CssDecl], component_css: Option<&str>, indent: usize) -> Vec<String> {
    let sp = " ".repeat(indent);
    let inner = " ".repeat(indent + 2);
    let mut lines = vec![format!("{sp}static styles = css`")];
    for style in styles {
        for line in super::css::css_rule_lines(
            &format!(".{}", style.class),
            &style.decls,
            &|key| css_property_name(key),
        ) {
            lines.push(format!("{inner}{line}"));
        }
    }
    if let Some(raw) = component_css {
        for line in raw.lines() {
            if line.trim().is_empty() {
                lines.push(String::new());
            } else {
                lines.push(format!("{inner}{line}"));
            }
        }
    }
    lines.push(format!("{sp}`;"));
    lines
}

fn value_entries(value: Option<&Value>) -> Vec<&Value> {
    match value {
        Some(Value::Array(arr)) => arr.iter().collect(),
        Some(v) if v.is_object() => vec![v],
        _ => Vec::new(),
    }
}

fn render_js_block_lines(
    code: &str,
    info: &ModernInfo,
    scope: &[String],
    extra: &[String],
    indent: usize,
) -> Vec<String> {
    let normalized = normalize_js_block(
        code,
        &info.context_vars,
        &info.refs,
        &info.free_names,
        scope,
        extra,
    );
    if normalized.trim().is_empty() {
        return Vec::new();
    }
    reindent_js_lines(&normalized, indent)
}

fn render_spread_helper() -> Vec<String> {
    [
        "class SpreadDirective extends Directive {",
        "  previous: Record<string, unknown> = {};",
        "",
        "  render() {",
        "    return noChange;",
        "  }",
        "",
        "  update(part: { element: Element }, [value]: [Record<string, unknown>]) {",
        "    const element = part.element;",
        "    for (const key of Object.keys(this.previous)) {",
        "      if (!(key in value)) {",
        "        element.removeAttribute(key);",
        "        delete (element as any)[key];",
        "      }",
        "    }",
        "    for (const [key, val] of Object.entries(value)) {",
        "      if (val === undefined || val === null || val === false) {",
        "        element.removeAttribute(key);",
        "      } else if (val === true) {",
        "        element.setAttribute(key, \"\");",
        "      } else if (key in element) {",
        "        (element as any)[key] = val;",
        "      } else {",
        "        element.setAttribute(key, String(val));",
        "      }",
        "    }",
        "    this.previous = value;",
        "  }",
        "}",
        "",
        "const spread = directive(SpreadDirective);",
    ]
    .into_iter()
    .map(str::to_string)
    .collect()
}

fn quote_property_key(key: &str) -> String {
    if is_simple_ident(key) {
        key.to_string()
    } else {
        format!(
            "\"{}\"",
            key.replace('\\', "\\\\").replace('"', "\\\"")
        )
    }
}

type HookSection = Option<Vec<String>>;

fn render_modern_hooks(
    comp: &Value,
    info: &ModernInfo,
) -> (HookSection, HookSection, HookSection) {
    let hooks = comp.get("hooks").and_then(Value::as_object);
    let mut mount_lines = Vec::new();
    for hook in value_entries(hooks.and_then(|h| h.get("onMount"))) {
        if let Some(code) = hook.get("code").and_then(Value::as_str) {
            let lines = render_js_block_lines(code, info, &[], &[], 4);
            mount_lines.extend(lines);
        }
    }
    let connected = if mount_lines.is_empty() {
        None
    } else {
        let mut section = vec![
            "  connectedCallback() {".to_string(),
            "    super.connectedCallback();".to_string(),
        ];
        section.extend(mount_lines);
        section.push("  }".to_string());
        Some(section)
    };

    let mut unmount_lines = Vec::new();
    for hook in value_entries(hooks.and_then(|h| h.get("onUnMount"))) {
        if let Some(code) = hook.get("code").and_then(Value::as_str) {
            let lines = render_js_block_lines(code, info, &[], &[], 4);
            unmount_lines.extend(lines);
        }
    }
    let disconnected = if unmount_lines.is_empty() {
        None
    } else {
        let mut section = vec![
            "  disconnectedCallback() {".to_string(),
            "    super.disconnectedCallback();".to_string(),
        ];
        section.extend(unmount_lines);
        section.push("  }".to_string());
        Some(section)
    };

    let mut update_lines = Vec::new();
    for hook in value_entries(hooks.and_then(|h| h.get("onUpdate"))) {
        let Some(code) = hook.get("code").and_then(Value::as_str) else {
            continue;
        };
        if code.trim().is_empty() {
            continue;
        }
        let deps: Vec<String> = hook
            .get("depsArray")
            .and_then(Value::as_array)
            .map(|arr| {
                arr.iter()
                    .filter_map(Value::as_str)
                    .map(str::to_string)
                    .collect()
            })
            .unwrap_or_default();
        let body_indent = if deps.is_empty() { 4 } else { 6 };
        let body_lines = render_js_block_lines(code, info, &[], &[], body_indent);
        if body_lines.is_empty() {
            continue;
        }
        if deps.is_empty() {
            update_lines.extend(body_lines);
        } else {
            let parts: Vec<String> = deps
                .iter()
                .map(|dep| {
                    let rewritten = info.expr(dep, &[]);
                    let name = rewritten.strip_prefix("this.").unwrap_or(&rewritten);
                    format!(
                        "changedProperties.has(\"{}\")",
                        name.replace('\\', "\\\\").replace('"', "\\\"")
                    )
                })
                .collect();
            update_lines.push(format!("    if ({}) {{", parts.join(" || ")));
            update_lines.extend(body_lines);
            update_lines.push("    }".to_string());
        }
    }
    let updated = if update_lines.is_empty() {
        None
    } else {
        let mut section = vec![
            "  updated(changedProperties: PropertyValues) {".to_string(),
            "    super.updated(changedProperties);".to_string(),
        ];
        section.extend(update_lines);
        section.push("  }".to_string());
        Some(section)
    };
    (connected, disconnected, updated)
}

fn render_modern_context_fields(info: &ModernInfo) -> Vec<String> {
    let mut lines = Vec::new();
    for ctx in &info.contexts {
        match &ctx.init {
            ContextInit::Missing => {
                lines.push(format!(
                    "  // IR gap: no matching context.set entry in the IR; `{}` starts empty.",
                    ctx.name
                ));
                lines.push(format!("  @state() {}: any = {{}};", ctx.name));
            }
            ContextInit::Empty => {
                lines.push(format!("  @state() {}: any = {{}};", ctx.name));
            }
            ContextInit::Expr(code) => {
                let value = info.expr(code, &[]);
                lines.push(format!("  @state() {}: any = {};", ctx.name, value));
            }
            ContextInit::Object(parts) => {
                if parts.is_empty() {
                    lines.push(format!("  @state() {}: any = {{}};", ctx.name));
                } else if parts.len() == 1 {
                    let (key, code) = &parts[0];
                    let value = info.expr(code, &[]);
                    lines.push(format!(
                        "  @state() {}: any = {{ {}: {} }};",
                        ctx.name,
                        quote_property_key(key),
                        value
                    ));
                } else {
                    lines.push(format!("  @state() {}: any = {{", ctx.name));
                    for (key, code) in parts {
                        let value = info.expr(code, &[]);
                        lines.push(format!(
                            "    {}: {},",
                            quote_property_key(key),
                            value
                        ));
                    }
                    lines.push("  };".to_string());
                }
            }
        }
    }
    lines
}

fn generate_modern(component: &Value, _path: &str) -> String {
    let mut comp = component.clone();
    let (exact_children, needs_children) = scan_children_usage(&comp);
    let mut styles = Vec::new();
    collect_css_compat(&mut comp, &mut styles);
    let component_css = super::css::component_style(&comp);

    let props = collect_modern_props(&comp, exact_children, needs_children);
    let (state_fields, state_members) = collect_modern_state(&comp);
    let refs = collect_refs(&comp);
    let context_vars = collect_context_vars(&comp);
    let contexts = collect_contexts(&comp);
    let mut info = ModernInfo {
        props,
        state_fields,
        state_members,
        refs,
        context_vars,
        contexts,
        free_names: Vec::new(),
    };
    let uses = collect_code_uses(&comp, &info);
    let mut known: HashSet<String> = HashSet::new();
    for prop in &info.props {
        known.insert(prop.name.clone());
    }
    if let Some(state) = comp.get("state").and_then(Value::as_object) {
        for key in state.keys() {
            known.insert(key.clone());
        }
    }
    for name in &info.context_vars {
        known.insert(name.clone());
    }
    for name in &info.refs {
        known.insert(name.clone());
    }
    if let Some(imports) = comp.get("imports").and_then(Value::as_array) {
        for imp in imports {
            if let Some(map) = imp.get("imports").and_then(Value::as_object) {
                for local in map.keys() {
                    known.insert(local.clone());
                }
            }
        }
    }
    for u in &uses {
        let mut scope = u.scope.clone();
        scope.extend(u.locals.iter().cloned());
        for id in free_idents_in_code(&u.code, &known, &scope) {
            if !info.free_names.contains(&id) {
                info.free_names.push(id);
            }
        }
    }

    let (connected, disconnected, updated) = render_modern_hooks(&comp, &info);
    let needs_spread = has_spread_binding(&comp);
    let has_context = comp
        .get("context")
        .map(|c| {
            c.get("get")
                .and_then(Value::as_object)
                .is_some_and(|m| !m.is_empty())
                || c.get("set")
                    .and_then(Value::as_object)
                    .is_some_and(|m| !m.is_empty())
        })
        .unwrap_or(false);

    let has_state_fields =
        !info.state_fields.is_empty() || !info.contexts.is_empty() || !info.free_names.is_empty();

    let mut imports = Vec::new();
    let mut lit_names = vec!["LitElement", "html"];
    if !styles.is_empty() || component_css.is_some() {
        lit_names.push("css");
    }
    if needs_spread {
        lit_names.push("noChange");
    }
    imports.push(format!("import {{ {} }} from \"lit\";", lit_names.join(", ")));
    if updated.is_some() {
        imports.push("import type { PropertyValues } from \"lit\";".to_string());
    }
    let mut decorators = vec!["customElement"];
    if !info.props.is_empty() {
        decorators.push("property");
    }
    if has_state_fields {
        decorators.push("state");
    }
    if !info.refs.is_empty() {
        decorators.push("query");
    }
    imports.push(format!(
        "import {{ {} }} from \"lit/decorators.js\";",
        decorators.join(", ")
    ));
    if needs_spread {
        imports.push("import { Directive, directive } from \"lit/directive.js\";".to_string());
    }
    imports.extend(render_modern_imports(&comp, &uses));

    let name = comp
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or("Component");
    let tag = comp
        .get("meta")
        .and_then(|m| m.get("useMetadata"))
        .and_then(|m| m.get("tagName"))
        .and_then(Value::as_str)
        .map(str::to_string)
        .unwrap_or_else(|| get_custom_tag_name(name));

    let mut out_lines: Vec<String> = imports;
    out_lines.push(String::new());
    if needs_spread {
        out_lines.extend(render_spread_helper());
        out_lines.push(String::new());
    }
    if has_for_node(&comp) {
        out_lines.push(
            "// IR gap: the For key is not represented in the IR; lists are rendered without a key attribute."
                .to_string(),
        );
    }
    if has_context {
        out_lines.push(
            "// IR gap: Lit context (Provide/Consume) is not represented in the IR; context values are initialized locally as @state."
                .to_string(),
        );
    }
    if has_show_else_binding(&comp) {
        out_lines.push(
            "// IR gap: Show-else only exists in the IR as an unstructured binding and is not rendered."
                .to_string(),
        );
    }
    out_lines.push(format!("@customElement(\"{}\")", escape_attr_static(&tag)));
    out_lines.push(format!(
        "export default class {} extends LitElement {{",
        name
    ));

    let mut sections: Vec<Vec<String>> = Vec::new();
    if !styles.is_empty() || component_css.is_some() {
        sections.push(render_modern_css(&styles, component_css.as_deref(), 2));
    }
    if !info.props.is_empty() {
        let mut section = Vec::new();
        for prop in &info.props {
            match &prop.default_raw {
                Some(raw) => {
                    let value = info.expr(raw, &[]);
                    section.push(format!(
                        "  @property() {}: {} = {};",
                        prop.name, prop.type_name, value
                    ));
                }
                None => {
                    section.push(format!("  @property() {}!: any;", prop.name));
                }
            }
        }
        sections.push(section);
    }
    if !info.state_fields.is_empty() {
        let mut section = Vec::new();
        for field in &info.state_fields {
            let value = info.expr(&field.raw_code, &[]);
            if field.raw_code.trim() == "undefined" {
                section.push(format!("  @state() {}: any = undefined;", field.name));
            } else {
                section.push(format!("  @state() {} = {};", field.name, value));
            }
        }
        sections.push(section);
    }
    let context_fields = render_modern_context_fields(&info);
    if !context_fields.is_empty() {
        sections.push(context_fields);
    }
    if !info.free_names.is_empty() {
        let mut section = Vec::new();
        for name in &info.free_names {
            section.push(format!(
                "  // IR gap: free variable `{name}` is not tracked as a prop/state in the IR; local @state placeholder."
            ));
            section.push(format!("  @state() {name}: any = undefined;"));
        }
        sections.push(section);
    }
    if !info.refs.is_empty() {
        let mut section = Vec::new();
        for name in &info.refs {
            section.push(format!(
                "  @query('[ref=\"{}\"]') {}!: HTMLElement;",
                name, name
            ));
        }
        sections.push(section);
    }
    if !info.state_members.is_empty() {
        let mut member_lines = Vec::new();
        for code in &info.state_members {
            let lines = render_js_block_lines(code, &info, &[], &[], 2);
            if lines.is_empty() {
                continue;
            }
            if !member_lines.is_empty() {
                member_lines.push(String::new());
            }
            member_lines.extend(lines);
        }
        if !member_lines.is_empty() {
            sections.push(member_lines);
        }
    }
    if let Some(section) = connected {
        sections.push(section);
    }
    if let Some(section) = disconnected {
        sections.push(section);
    }
    if let Some(section) = updated {
        sections.push(section);
    }

    let root_children: Vec<&Value> = comp
        .get("children")
        .and_then(Value::as_array)
        .map(|arr| arr.iter().filter(|c| !is_empty_text_node(c)).collect())
        .unwrap_or_default();
    let scope: Vec<String> = Vec::new();
    let template_lines = render_fragment_lines(&root_children, &info, &scope, 6);
    let mut render_section = Vec::new();
    if template_lines.is_empty() {
        render_section.push("  render() {".to_string());
        render_section.push("    return html``;".to_string());
        render_section.push("  }".to_string());
    } else {
        render_section.push("  render() {".to_string());
        render_section.push("    return html`".to_string());
        render_section.extend(template_lines);
        render_section.push("    `;".to_string());
        render_section.push("  }".to_string());
    }
    sections.push(render_section);

    for (idx, section) in sections.iter().enumerate() {
        if idx > 0 {
            out_lines.push(String::new());
        }
        out_lines.extend(section.iter().cloned());
    }
    out_lines.push("}".to_string());
    let mut result = out_lines.join("\n");
    result.push('\n');
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn use_style_emits_raw_css_in_modern_and_compat() {
        const USE_STYLE: &str =
            include_str!("../../../../testdata/challenges/use-style-combined.lite.tsx");
        let component = crate::build(USE_STYLE).expect("styled fixture");
        for options in [
            super::super::Options::MODERN,
            super::super::Options::COMPAT,
        ] {
            let out = generate(&component, "use-style-combined.lite.tsx", options).unwrap();
            assert!(out.contains("border: 1px solid black;"), "{out}");
            assert!(out.contains("padding: 4px;"), "{out}");
        }
        let modern = generate(
            &component,
            "use-style-combined.lite.tsx",
            super::super::Options::MODERN,
        )
        .unwrap();
        assert!(modern.contains("static styles = css`"), "{modern}");
        assert!(modern.contains("import { LitElement, html, css }"), "{modern}");
        let compat = generate(
            &component,
            "use-style-combined.lite.tsx",
            super::super::Options::COMPAT,
        )
        .unwrap();
        assert!(compat.contains("<style>"), "{compat}");
    }

    #[test]
    fn use_metadata_tag_name_sets_custom_element() {
        let component = crate::build(
            r#"import { useMetadata } from '@builder.io/mitosis';
useMetadata({ tagName: 'x-meta-card' });
export default function MetaCard(props) {
  return <div>{props.title}</div>;
}"#,
        )
        .unwrap();
        let out = generate(
            &component,
            "meta-card.lite.tsx",
            crate::codegen::Options::MODERN,
        )
        .unwrap();
        assert!(out.contains("@customElement(\"x-meta-card\")"), "{out}");
    }

    const FRAGMENT_KEYED_FIXTURE: &str =
        include_str!("../../../../testdata/challenges/fragment-keyed.lite.tsx");

    #[test]
    fn keyed_fragment_renders_child_without_fragment_or_custom_wrapper() {
        let ir = crate::build(FRAGMENT_KEYED_FIXTURE).expect("valid component");
        for options in [
            crate::codegen::Options::COMPAT,
            crate::codegen::Options::MODERN,
        ] {
            let out = generate(&ir, "testdata/challenges/fragment-keyed.lite.tsx", options).unwrap();
            assert!(!out.contains("<Fragment"), "{out}");
            assert!(!out.contains("<my-fragment"), "{out}");
            assert!(out.contains("<span>${option}</span>"), "{out}");
        }
    }

    #[test]
    fn all_targets_translate_keyed_fragment_without_fragment_tag() {
        let ir = crate::build(FRAGMENT_KEYED_FIXTURE).expect("valid component");
        for target in crate::codegen::TARGETS {
            for options in [
                crate::codegen::Options::COMPAT,
                crate::codegen::Options::MODERN,
            ] {
                let out = crate::codegen::generate(
                    target,
                    &ir,
                    "testdata/challenges/fragment-keyed.lite.tsx",
                    options,
                )
                .unwrap_or_else(|err| panic!("{target}: {err}"));
                assert!(!out.contains("<Fragment"), "{target}: {out}");
                assert!(!out.contains("<my-fragment"), "{target}: {out}");
            }
        }
    }
}
