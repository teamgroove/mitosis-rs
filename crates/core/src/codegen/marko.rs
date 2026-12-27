//! IR → Marko.
use serde_json::{Map, Value};
use std::collections::HashSet;

const WIDTH: usize = 75;

pub fn generate(
    component: &Value,
    _path: &str,
    options: super::Options,
) -> Result<String, String> {
    let hash = hash_sum(component);

    let mut json = component.clone();
    let mut styles: Vec<(String, super::css::CssObject)> = Vec::new();
    if let Some(children) = json.get_mut("children").and_then(Value::as_array_mut) {
        for child in children {
            collect_css(child, &hash, &mut styles);
        }
    }

    let state = StateInfo::from_component(component);
    let has_props = component_has_props(component);
    let ref_names: HashSet<String> = ref_stubs(component)
        .into_iter()
        .map(|(name, _)| name)
        .collect();
    let ctx = TemplateCtx {
        state_props: &state.props,
        state_methods: &state.methods,
        refs: &ref_names,
    };

    let imports = render_imports(component, options);
    let class_block = render_class(component, &state, has_props);
    let component_css = super::css::component_style(component);
    let style_block = render_style_block(&styles, component_css.as_deref());
    let template = render_template(&json, &ctx);

    let mut out = String::new();
    if !imports.is_empty() {
        out.push_str(&imports.join("\n"));
        out.push_str("\n\n");
    }
    out.push_str(&class_block);
    if !style_block.is_empty() {
        out.push_str("\n\n");
        out.push_str(&style_block);
        out.push('\n');
        out.push_str(&template);
    } else {
        out.push_str("\n\n");
        out.push_str(&template);
    }
    if !out.ends_with('\n') {
        out.push('\n');
    }
    Ok(out)
}

// ---------------------------------------------------------------------------
// hash-sum (npm `hash-sum`), used for CSS class names in Marko output.
// ---------------------------------------------------------------------------

fn fold(h: i64, text: &str) -> i64 {
    if text.is_empty() {
        return h;
    }
    let mut h = h as i32;
    for unit in text.encode_utf16() {
        h = h.wrapping_mul(31).wrapping_add(unit as i32);
    }
    let h = h as i64;
    if h < 0 { -2 * h } else { h }
}

fn obj_to_string(value: &Value) -> &'static str {
    match value {
        Value::Null => "[object Null]",
        Value::Bool(_) => "[object Boolean]",
        Value::Number(_) => "[object Number]",
        Value::String(_) => "[object String]",
        Value::Array(_) => "[object Array]",
        Value::Object(_) => "[object Object]",
    }
}

fn js_typeof(value: &Value) -> &'static str {
    match value {
        Value::Null => "object",
        Value::Bool(_) => "boolean",
        Value::Number(_) => "number",
        Value::String(_) => "string",
        Value::Array(_) | Value::Object(_) => "object",
    }
}

fn js_number_string(n: &serde_json::Number) -> String {
    if let Some(i) = n.as_i64() {
        return i.to_string();
    }
    if let Some(u) = n.as_u64() {
        return u.to_string();
    }
    if let Some(f) = n.as_f64() {
        if f.fract() == 0.0 && f.is_finite() && f.abs() < 1e21 {
            return format!("{}", f as i64);
        }
        return f.to_string();
    }
    n.to_string()
}

fn js_string(value: &Value) -> String {
    match value {
        Value::Null => "null".to_string(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => js_number_string(n),
        Value::String(s) => s.clone(),
        Value::Array(items) => items
            .iter()
            .map(|item| match item {
                Value::Null => String::new(),
                other => js_string(other),
            })
            .collect::<Vec<_>>()
            .join(","),
        Value::Object(_) => "[object Object]".to_string(),
    }
}

fn fold_value(h: i64, value: &Value, key: &str) -> i64 {
    let mut h = fold(fold(fold(h, key), obj_to_string(value)), js_typeof(value));
    match value {
        Value::Null => fold(h, "null"),
        Value::Object(map) => {
            let mut keys: Vec<&String> = map.keys().collect();
            keys.sort();
            for k in keys {
                h = fold_value(h, &map[k], k);
            }
            fold(h, "[object Object]")
        }
        Value::Array(items) => {
            for (i, item) in items.iter().enumerate() {
                h = fold_value(h, item, &i.to_string());
            }
            fold(h, &js_string(value))
        }
        Value::String(s) => fold(h, s),
        Value::Bool(b) => fold(h, if *b { "true" } else { "false" }),
        Value::Number(n) => fold(h, &js_number_string(n)),
    }
}

fn hash_sum(value: &Value) -> String {
    let h = fold_value(0, value, "");
    format!("{:08x}", h as u64)
}

// ---------------------------------------------------------------------------
// State / props analysis
// ---------------------------------------------------------------------------

struct StateInfo {
    props: HashSet<String>,
    methods: HashSet<String>,
    property_entries: Vec<(String, String)>,
    method_entries: Vec<(String, String)>,
}

impl StateInfo {
    fn from_component(component: &Value) -> Self {
        let mut info = StateInfo {
            props: HashSet::new(),
            methods: HashSet::new(),
            property_entries: Vec::new(),
            method_entries: Vec::new(),
        };
        let Some(state) = component.get("state").and_then(Value::as_object) else {
            return info;
        };
        for (key, entry) in state {
            let code = entry
                .get("code")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            let is_property = entry
                .get("type")
                .and_then(Value::as_str)
                .map(|t| t == "property")
                .unwrap_or(false)
                || entry
                    .get("propertyType")
                    .and_then(Value::as_str)
                    .map(|t| t == "normal")
                    .unwrap_or(false);
            if is_property {
                info.props.insert(key.clone());
                info.property_entries.push((key.clone(), code));
            } else {
                info.methods.insert(key.clone());
                info.method_entries.push((key.clone(), code));
            }
        }
        info
    }
}

fn component_has_props(component: &Value) -> bool {
    if let Some(defaults) = component.get("defaultProps").and_then(Value::as_object)
        && !defaults.is_empty()
    {
        return true;
    }
    if let Some(inputs) = component.get("inputs").and_then(Value::as_array)
        && !inputs.is_empty()
    {
        return true;
    }
    fn scan(value: &Value) -> bool {
        match value {
            Value::String(s) => {
                s.contains("props.") || s.contains("props[") || s.contains("props?.")
            }
            Value::Array(items) => items.iter().any(scan),
            Value::Object(map) => map.values().any(scan),
            _ => false,
        }
    }
    scan(component)
}

// ---------------------------------------------------------------------------
// CSS collection and rendering
// ---------------------------------------------------------------------------

fn collect_css(
    node: &mut Value,
    hash: &str,
    styles: &mut Vec<(String, super::css::CssObject)>,
) {
    let Some(obj) = node.as_object_mut() else {
        return;
    };
    let mut css_code: Option<String> = None;
    if let Some(bindings) = obj.get_mut("bindings").and_then(Value::as_object_mut)
        && let Some(css) = bindings.remove("css")
    {
        css_code = css
            .get("code")
            .and_then(Value::as_str)
            .map(ToString::to_string);
    }
    if let Some(code) = css_code {
        let node_name = obj
            .get("name")
            .and_then(Value::as_str)
            .unwrap_or("div")
            .to_string();
        let class_name = format!("{node_name}-{hash}");
        let (decls, dynamic) = super::css::parse_css_for_target(&code, &class_name);
        if !decls.is_empty() {
            super::css::merge_generated_class(obj, &class_name);
            styles.push((class_name, decls));
        }
        if !dynamic.is_empty() {
            super::css::merge_dynamic_style(obj, &dynamic);
        }
    }
    if let Some(children) = obj.get_mut("children").and_then(Value::as_array_mut) {
        for child in children {
            collect_css(child, hash, styles);
        }
    }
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

fn render_style_block(
    styles: &[(String, super::css::CssObject)],
    component_css: Option<&str>,
) -> String {
    if styles.is_empty() && component_css.is_none() {
        return String::new();
    }
    let mut lines = vec!["style {".to_string()];
    for (class_name, style) in styles {
        if style.is_empty() {
            continue;
        }
        for line in super::css::css_rule_lines(
            &format!(".{class_name}"),
            style,
            &|key| dash_case(key),
        ) {
            lines.push(format!("  {line}"));
        }
    }
    if let Some(raw) = component_css {
        for line in raw.lines() {
            if line.trim().is_empty() {
                lines.push(String::new());
            } else {
                lines.push(format!("  {line}"));
            }
        }
    }
    lines.push("}".to_string());
    lines.join("\n")
}

// ---------------------------------------------------------------------------
// Imports
// ---------------------------------------------------------------------------

fn render_imports(component: &Value, options: super::Options) -> Vec<String> {
    let mut lines = Vec::new();
    let Some(imports) = component.get("imports").and_then(Value::as_array) else {
        return lines;
    };
    for import in imports {
        if let Some(line) = super::render_extra_import(import, "marko", options.modern) {
            lines.push(line);
            continue;
        }
        let raw_path = import.get("path").and_then(Value::as_str).unwrap_or("");
        let path = super::rewrite_import_path(raw_path, "marko", options.modern);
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

// ---------------------------------------------------------------------------
// Scope rewriting / quote normalization
// ---------------------------------------------------------------------------

struct TemplateCtx<'a> {
    state_props: &'a HashSet<String>,
    state_methods: &'a HashSet<String>,
    refs: &'a HashSet<String>,
}

fn ref_stubs(component: &Value) -> Vec<(String, String)> {
    let mut refs: Vec<(String, String)> = super::refs_of(component)
        .into_iter()
        .map(|entry| (entry.name, entry.argument))
        .collect();
    if super::is_forward_ref(component) && !refs.iter().any(|(name, _)| name == "ref") {
        refs.push(("ref".to_string(), "null".to_string()));
    }
    refs
}

fn is_ident_start(c: char) -> bool {
    c.is_ascii_alphabetic() || c == '_' || c == '$'
}

fn is_ident_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_' || c == '$'
}

fn rewrite_expr(code: &str, in_class: bool, ctx: &TemplateCtx<'_>) -> String {
    let chars: Vec<char> = code.chars().collect();
    let len = chars.len();
    let mut out = String::new();
    let mut i = 0;
    while i < len {
        let c = chars[i];
        if c == '\'' || c == '"' || c == '`' {
            // Copy string literal verbatim, honoring escapes.
            let quote = c;
            out.push(c);
            i += 1;
            while i < len {
                let ch = chars[i];
                out.push(ch);
                i += 1;
                if ch == '\\' && i < len {
                    out.push(chars[i]);
                    i += 1;
                } else if ch == quote {
                    break;
                }
            }
            continue;
        }
        if is_ident_start(c) && (i == 0 || !is_ident_char(chars[i - 1])) {
            let start = i;
            i += 1;
            while i < len && is_ident_char(chars[i]) {
                i += 1;
            }
            let ident: String = chars[start..i].iter().collect();
            if ident == "props" && i < len && (chars[i] == '.' || chars[i] == '[') {
                out.push_str(if in_class { "this.input" } else { "input" });
                continue;
            }
            if ident == "state" && i < len && chars[i] == '.' {
                let dot = i;
                let mut j = i + 1;
                if j < len && is_ident_start(chars[j]) {
                    j += 1;
                    while j < len && is_ident_char(chars[j]) {
                        j += 1;
                    }
                    let member: String = chars[dot + 1..j].iter().collect();
                    let is_prop = ctx.state_props.contains(&member);
                    let is_method = ctx.state_methods.contains(&member);
                    if in_class {
                        if is_prop {
                            out.push_str("this.state.");
                        } else if is_method {
                            out.push_str("this.");
                        } else {
                            out.push_str("this.state.");
                        }
                    } else if is_method {
                        out.push_str("component.");
                    } else {
                        out.push_str("state.");
                    }
                    out.push_str(&member);
                    i = j;
                    continue;
                }
            }
            let preceded_by_dot = start > 0 && chars[start - 1] == '.';
            if !preceded_by_dot && ctx.refs.contains(&ident) {
                out.push_str(if in_class { "this." } else { "component." });
                out.push_str(&ident);
                continue;
            }
            out.push_str(&ident);
            continue;
        }
        out.push(c);
        i += 1;
    }
    out
}

fn strip_single_arrow_parens(code: &str) -> String {
    let chars: Vec<char> = code.chars().collect();
    let len = chars.len();
    let mut out = String::new();
    let mut i = 0;
    while i < len {
        if chars[i] == '(' {
            // Try to match `(ident) =>`.
            let mut j = i + 1;
            if j < len && is_ident_start(chars[j]) {
                j += 1;
                while j < len && is_ident_char(chars[j]) {
                    j += 1;
                }
                if j < len && chars[j] == ')' {
                    let ident: String = chars[i + 1..j].iter().collect();
                    let mut k = j + 1;
                    while k < len && chars[k].is_whitespace() {
                        k += 1;
                    }
                    if k + 1 < len && chars[k] == '=' && chars[k + 1] == '>' {
                        out.push_str(&ident);
                        out.push_str(" =>");
                        i = k + 2;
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

fn rewrite_template(code: &str, ctx: &TemplateCtx<'_>) -> String {
    let rewritten = rewrite_expr(code, false, ctx);
    strip_single_arrow_parens(&rewritten)
}

fn convert_quotes(code: &str) -> String {
    let chars: Vec<char> = code.chars().collect();
    let len = chars.len();
    let mut out = String::new();
    let mut i = 0;
    while i < len {
        let c = chars[i];
        if c == '\'' {
            i += 1;
            let mut s = String::new();
            while i < len {
                let ch = chars[i];
                if ch == '\\' && i + 1 < len {
                    let next = chars[i + 1];
                    if next == '\'' {
                        s.push('\'');
                        i += 2;
                        continue;
                    } else if next == '"' {
                        s.push_str("\\\"");
                        i += 2;
                        continue;
                    } else {
                        s.push('\\');
                        s.push(next);
                        i += 2;
                        continue;
                    }
                }
                if ch == '\'' {
                    i += 1;
                    break;
                }
                if ch == '"' {
                    s.push_str("\\\"");
                } else {
                    s.push(ch);
                }
                i += 1;
            }
            out.push('"');
            out.push_str(&s);
            out.push('"');
        } else {
            out.push(c);
            i += 1;
        }
    }
    out
}

// ---------------------------------------------------------------------------
// Class block
// ---------------------------------------------------------------------------

fn count_braces(line: &str) -> (usize, usize) {
    let mut opens = 0usize;
    let mut closes = 0usize;
    let mut quote: Option<char> = None;
    let mut escape = false;
    for c in line.chars() {
        if let Some(q) = quote {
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
            '\'' | '"' | '`' => quote = Some(c),
            '{' => opens += 1,
            '}' => closes += 1,
            _ => {}
        }
    }
    (opens, closes)
}

fn needs_semicolon(line: &str) -> bool {
    if line.is_empty() {
        return false;
    }
    if line.starts_with("//") || line.starts_with("/*") || line.starts_with('*') {
        return false;
    }
    let last = line.chars().last().unwrap();
    if matches!(last, ';' | '{' | '}' | ',' | ':' | '(' | '[') {
        return false;
    }
    if line.ends_with("=>") {
        return false;
    }
    true
}

fn format_js_lines(code: &str, base_indent: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut depth: usize = 0;
    for raw in code.lines() {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            continue;
        }
        let leading_close = trimmed.starts_with('}');
        let level = if leading_close {
            depth.saturating_sub(1)
        } else {
            depth
        };
        let indent = base_indent + level * 2;
        let mut line = trimmed.to_string();
        if needs_semicolon(&line) {
            line.push(';');
        }
        lines.push(format!("{}{}", " ".repeat(indent), line));
        let (opens, closes) = count_braces(trimmed);
        depth += opens;
        depth = depth.saturating_sub(closes);
    }
    lines
}

fn transform_class_code(code: &str, ctx: &TemplateCtx<'_>) -> String {
    convert_quotes(&rewrite_expr(code, true, ctx))
}

fn render_hook_section(header: &str, code: &str, ctx: &TemplateCtx<'_>) -> String {
    let transformed = transform_class_code(code, ctx);
    let body = format_js_lines(&transformed, 4);
    let mut lines = vec![format!("  {header} {{")];
    lines.extend(body);
    lines.push("  }".to_string());
    lines.join("\n")
}

fn render_class(component: &Value, state: &StateInfo, has_props: bool) -> String {
    let ref_stubs = ref_stubs(component);
    let ref_names: HashSet<String> = ref_stubs.iter().map(|(name, _)| name.clone()).collect();
    let ref_assignments: Vec<String> = ref_stubs
        .iter()
        .map(|(name, argument)| {
            format!("this.{name} = {{ current: {} }};", convert_quotes(argument))
        })
        .collect();
    let ctx = TemplateCtx {
        state_props: &state.props,
        state_methods: &state.methods,
        refs: &ref_names,
    };
    let mut sections: Vec<String> = Vec::new();

    if !state.method_entries.is_empty() {
        let mut lines = Vec::new();
        for (_key, code) in &state.method_entries {
            let transformed = transform_class_code(code, &ctx);
            lines.extend(format_js_lines(&transformed, 2));
        }
        sections.push(lines.join("\n"));
    }

    if !state.property_entries.is_empty() {
        let entries: Vec<String> = state
            .property_entries
            .iter()
            .map(|(key, code)| {
                let value = transform_class_code(code.trim(), &ctx);
                format!("{key}: {value}")
            })
            .collect();
        let header = if has_props {
            "onCreate(input)"
        } else {
            "onCreate()"
        };
        if ref_assignments.is_empty() {
            sections.push(format!(
                "  {header} {{\n    this.state = {{ {} }};\n  }}",
                entries.join(", ")
            ));
        } else {
            let mut lines = vec![format!("  {header} {{")];
            for assignment in &ref_assignments {
                lines.push(format!("    {assignment}"));
            }
            lines.push(format!("    this.state = {{ {} }};", entries.join(", ")));
            lines.push("  }".to_string());
            sections.push(lines.join("\n"));
        }
    } else if !ref_assignments.is_empty() {
        let header = if has_props {
            "onCreate(input)"
        } else {
            "onCreate()"
        };
        let mut lines = vec![format!("  {header} {{")];
        for assignment in &ref_assignments {
            lines.push(format!("    {assignment}"));
        }
        lines.push("  }".to_string());
        sections.push(lines.join("\n"));
    }

    let hooks = component.get("hooks");
    if let Some(hooks) = hooks {
        if let Some(on_mount) = hooks.get("onMount").and_then(Value::as_array) {
            let codes: Vec<&str> = on_mount
                .iter()
                .filter_map(|h| h.get("code").and_then(Value::as_str))
                .filter(|s| !s.trim().is_empty())
                .collect();
            if !codes.is_empty() {
                let code = codes.join("\n");
                sections.push(render_hook_section("onMount()", &code, &ctx));
            }
        }
        if let Some(code) = hooks
            .get("onUnMount")
            .and_then(|h| h.get("code"))
            .and_then(Value::as_str)
            .filter(|s| !s.trim().is_empty())
        {
            sections.push(render_hook_section("onDestroy()", code, &ctx));
        }
        if let Some(on_update) = hooks.get("onUpdate").and_then(Value::as_array) {
            let codes: Vec<&str> = on_update
                .iter()
                .filter_map(|h| h.get("code").and_then(Value::as_str))
                .filter(|s| !s.trim().is_empty())
                .collect();
            if !codes.is_empty() {
                let code = codes.join("\n");
                sections.push(render_hook_section("onRender()", &code, &ctx));
            }
        }
    }

    if sections.is_empty() {
        "class {}".to_string()
    } else {
        format!("class {{\n{}\n}}", sections.join("\n\n"))
    }
}

// ---------------------------------------------------------------------------
// Template rendering
// ---------------------------------------------------------------------------

struct NodeRender {
    inline: Option<String>,
    lines: Vec<String>,
}

fn node_name(node: &Value) -> &str {
    node.get("name").and_then(Value::as_str).unwrap_or("div")
}

fn node_children(node: &Value) -> &[Value] {
    node.get("children")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or(&[])
}

fn node_properties(node: &Value) -> Option<&Map<String, Value>> {
    node.get("properties").and_then(Value::as_object)
}

fn node_bindings(node: &Value) -> Option<&Map<String, Value>> {
    node.get("bindings").and_then(Value::as_object)
}

fn binding_code<'a>(node: &'a Value, key: &str) -> Option<&'a str> {
    node_bindings(node)?
        .get(key)?
        .get("code")?
        .as_str()
}

fn is_event_key(key: &str) -> bool {
    let mut chars = key.chars();
    matches!(chars.next(), Some('o'))
        && matches!(chars.next(), Some('n'))
        && matches!(chars.next(), Some(c) if c.is_ascii_uppercase())
}

fn event_name(node: &Value, key: &str) -> String {
    let name = node_name(node);
    if name == "input" && (key == "onChange" || key == "onInput") {
        return "on-input".to_string();
    }
    let rest: String = key.chars().skip(2).collect();
    format!("on-{}", rest.to_ascii_lowercase())
}

fn render_attrs(node: &Value, ctx: &TemplateCtx<'_>) -> String {
    let mut out = String::new();
    if let Some(props) = node_properties(node) {
        for (key, value) in props {
            if key == "_text" {
                continue;
            }
            let rendered = match value {
                Value::String(s) => s.clone(),
                other => other.to_string(),
            };
            out.push_str(&format!(" {key}=\"{rendered}\""));
        }
    }
    if let Some(bindings) = node_bindings(node) {
        // Non-event bindings first, then events.
        for (key, binding) in bindings {
            if key == "_text" || key == "css" || key == "ref" || is_event_key(key) {
                continue;
            }
            let code = binding.get("code").and_then(Value::as_str).unwrap_or("");
            let rendered = rewrite_template(code, ctx);
            out.push_str(&format!(" {key}=({rendered})"));
        }
        for (key, binding) in bindings {
            if !is_event_key(key) {
                continue;
            }
            let code = binding.get("code").and_then(Value::as_str).unwrap_or("");
            let rendered = rewrite_template(code, ctx);
            let args = binding
                .get("arguments")
                .and_then(Value::as_array)
                .filter(|a| !a.is_empty())
                .map(|a| {
                    a.iter()
                        .filter_map(Value::as_str)
                        .collect::<Vec<_>>()
                        .join(", ")
                })
                .unwrap_or_else(|| "event".to_string());
            out.push_str(&format!(
                " {}(({args}) => {rendered})",
                event_name(node, key)
            ));
        }
    }
    out
}

fn is_void_tag(name: &str) -> bool {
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

fn render_template(component: &Value, ctx: &TemplateCtx<'_>) -> String {
    let mut lines = Vec::new();
    for child in node_children(component) {
        let rendered = render_node(child, 0, ctx);
        lines.extend(rendered.lines);
    }
    lines.join("\n")
}

fn render_children(
    node: &Value,
    indent: usize,
    ctx: &TemplateCtx<'_>,
) -> Vec<NodeRender> {
    let mut rendered = Vec::new();
    for child in node_children(node) {
        let r = render_node(child, indent, ctx);
        if r.inline.as_deref() == Some("") && r.lines.iter().all(|l| l.trim().is_empty()) {
            continue;
        }
        rendered.push(r);
    }
    rendered
}

fn render_node(node: &Value, indent: usize, ctx: &TemplateCtx<'_>) -> NodeRender {
    // Text / expression nodes are represented as a `div` with `_text`.
    if let Some(text) = node_properties(node)
        .and_then(|p| p.get("_text"))
        .and_then(Value::as_str)
    {
        let text = text.trim().to_string();
        let line = if text.is_empty() {
            String::new()
        } else {
            format!("{}{}", " ".repeat(indent), text)
        };
        return NodeRender {
            inline: Some(text),
            lines: vec![line],
        };
    }
    if let Some(code) = binding_code(node, "_text") {
        let text = format!("${{{}}}", rewrite_template(code, ctx));
        let line = format!("{}{}", " ".repeat(indent), text);
        return NodeRender {
            inline: Some(text),
            lines: vec![line],
        };
    }

    match node_name(node) {
        "Show" => render_show(node, indent, ctx),
        "For" => render_for(node, indent, ctx),
        "Fragment" => render_fragment(node, indent, ctx),
        _ => render_element(node, indent, ctx),
    }
}

fn render_fragment(node: &Value, indent: usize, ctx: &TemplateCtx<'_>) -> NodeRender {
    let children = node_children(node);
    let child_is_text = |c: &Value| {
        node_properties(c)
            .and_then(|p| p.get("_text"))
            .is_some()
            || binding_code(c, "_text").is_some()
    };
    let key_binding = node_bindings(node)
        .and_then(|b| b.get("key"))
        .cloned();
    if let Some(key_binding) = key_binding
        && children.len() == 1
        && !child_is_text(&children[0])
    {
        let mut child = children[0].clone();
        let has_own_key = node_bindings(&child).is_some_and(|b| b.contains_key("key"))
            || node_properties(&child).is_some_and(|p| p.contains_key("key"));
        if !has_own_key
            && let Some(obj) = child.as_object_mut()
        {
            let bindings = obj
                .entry("bindings".to_string())
                .or_insert_with(|| Value::Object(Map::new()));
            if let Some(bindings) = bindings.as_object_mut() {
                bindings.insert("key".to_string(), key_binding);
            }
        }
        return render_node(&child, indent, ctx);
    }
    let rendered = render_children(node, indent, ctx);
    if rendered.len() == 1 {
        return rendered.into_iter().next().unwrap();
    }
    if !rendered.is_empty() && rendered.iter().all(|r| r.inline.is_some()) {
        let inline = rendered
            .iter()
            .filter_map(|r| r.inline.as_deref())
            .collect::<Vec<_>>()
            .join("");
        return NodeRender {
            inline: Some(inline.clone()),
            lines: vec![format!("{}{}", " ".repeat(indent), inline)],
        };
    }
    let mut lines = Vec::new();
    for r in rendered {
        lines.extend(r.lines);
    }
    NodeRender {
        inline: None,
        lines,
    }
}

fn render_show(node: &Value, indent: usize, ctx: &TemplateCtx<'_>) -> NodeRender {
    let when = rewrite_template(binding_code(node, "when").unwrap_or(""), ctx);
    let children = render_children(node, indent + 2, ctx);
    let else_node = node
        .get("meta")
        .and_then(|m| m.get("else"))
        .filter(|v| !v.is_null());
    let else_rendered = else_node.map(|n| render_node(n, indent + 2, ctx));

    let all_inline = children.iter().all(|c| c.inline.is_some())
        && else_rendered
            .as_ref()
            .map(|e| e.inline.is_some())
            .unwrap_or(true);
    if all_inline {
        let then_text = children
            .iter()
            .filter_map(|c| c.inline.as_deref())
            .collect::<Vec<_>>()
            .join(" ");
        let mut candidate = format!("<if({when})> {then_text}</if>");
        if let Some(e) = &else_rendered
            && let Some(inline) = &e.inline
        {
            candidate.push_str(&format!(" <else>{inline}</else>"));
        }
        if indent + candidate.chars().count() <= WIDTH {
            return NodeRender {
                inline: Some(candidate.clone()),
                lines: vec![format!("{}{}", " ".repeat(indent), candidate)],
            };
        }
    }

    let mut lines = vec![format!("{}<if({when})>", " ".repeat(indent))];
    for child in &children {
        lines.extend(child.lines.clone());
    }
    if let Some(e) = &else_rendered {
        if let Some(inline) = &e.inline {
            if let Some(last) = lines.last_mut() {
                last.push_str(&format!(" <else>{inline}</else>"));
            }
        } else {
            lines.extend(e.lines.clone());
        }
    }
    if let Some(last) = lines.last_mut() {
        last.push_str("</if>");
    }
    NodeRender {
        inline: None,
        lines,
    }
}

fn render_for(node: &Value, indent: usize, ctx: &TemplateCtx<'_>) -> NodeRender {
    let scope = node.get("scope").and_then(Value::as_object);
    let for_name = scope
        .and_then(|s| s.get("forName"))
        .and_then(Value::as_str)
        .unwrap_or("item");
    let index_name = scope
        .and_then(|s| s.get("indexName"))
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty());
    let vars = match index_name {
        Some(ix) => format!("{for_name},{ix}"),
        None => for_name.to_string(),
    };
    let each = rewrite_template(binding_code(node, "each").unwrap_or(""), ctx);
    let indent_str = " ".repeat(indent);
    let opening = format!("<for|{vars}| of=({each})>");
    let mut lines = Vec::new();
    if indent + opening.chars().count() > WIDTH {
        lines.push(format!("{indent_str}<for"));
        lines.push(format!("{indent_str}  |{vars}|"));
        lines.push(format!("{indent_str}  of=({each})"));
        lines.push(format!("{indent_str}>"));
    } else {
        lines.push(format!("{indent_str}{opening}"));
    }
    let children = render_children(node, indent + 2, ctx);
    for child in children {
        lines.extend(child.lines);
    }
    lines.push(format!("{indent_str}</for>"));
    NodeRender {
        inline: None,
        lines,
    }
}

fn render_element(node: &Value, indent: usize, ctx: &TemplateCtx<'_>) -> NodeRender {
    let name = match node_name(node) {
        "Slot" => "slot",
        other => other,
    };
    let attrs = render_attrs(node, ctx);
    let indent_str = " ".repeat(indent);

    if is_void_tag(name) {
        let tag = format!("<{name}{attrs} />");
        return NodeRender {
            inline: Some(tag.clone()),
            lines: vec![format!("{indent_str}{tag}")],
        };
    }

    let children = render_children(node, indent + 2, ctx);
    let all_inline = children.iter().all(|c| c.inline.is_some());
    let opening = format!("<{name}{attrs}>");
    if all_inline {
        let joined = children
            .iter()
            .filter_map(|c| c.inline.as_deref())
            .collect::<Vec<_>>()
            .join(" ");
        let candidate = format!("{opening}{joined}</{name}>");
        if indent + candidate.chars().count() <= WIDTH || children.is_empty() {
            return NodeRender {
                inline: Some(candidate.clone()),
                lines: vec![format!("{indent_str}{candidate}")],
            };
        }
    }

    // Marko's formatter produces a peculiar inline-ish layout for long `<label>` tags.
    if name == "label" {
        let label_open = format!("<label{attrs} >");
        let mut lines = Vec::new();
        let mut iter = children.iter();
        if let Some(first) = iter.next() {
            if let Some(inline) = &first.inline {
                lines.push(format!("{indent_str}{label_open}{inline}"));
            } else {
                let mut first_lines = first.lines.clone();
                if let Some(first_line) = first_lines.first() {
                    lines.push(format!(
                        "{indent_str}{label_open}{}",
                        first_line.trim_start()
                    ));
                    first_lines.remove(0);
                    lines.extend(first_lines);
                } else {
                    lines.push(format!("{indent_str}{label_open}"));
                }
            }
            for child in iter {
                lines.extend(child.lines.clone());
            }
        } else {
            lines.push(format!("{indent_str}{label_open}"));
        }
        if let Some(last) = lines.last_mut() {
            last.push_str("</label>");
        }
        return NodeRender {
            inline: None,
            lines,
        };
    }

    let mut lines = vec![format!("{indent_str}{opening}")];
    for child in children {
        lines.extend(child.lines);
    }
    lines.push(format!("{indent_str}</{name}>"));
    NodeRender {
        inline: None,
        lines,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const USE_REF: &str = r#"import { useRef, useStore } from '@builder.io/mitosis';
export default function RefBox(props) {
    const inputRef = useRef<HTMLInputElement>(null);
    const state = useStore({
        focus() {
            inputRef.current?.focus();
        },
    });
    return <input ref={inputRef} onBlur={() => state.focus()} value={props.value} />;
}"#;

    const FORWARD_REF: &str = r#"import { forwardRef } from '@builder.io/mitosis';
export default forwardRef(function ForwardInput(props, ref) {
    return <input ref={ref} value={props.value} />;
});"#;

    #[test]
    fn use_style_emits_raw_css_in_style_block() {
        const USE_STYLE: &str =
            include_str!("../../../../testdata/challenges/use-style-combined.lite.tsx");
        let component = crate::build(USE_STYLE).expect("styled fixture");
        let out = generate(
            &component,
            "use-style-combined.lite.tsx",
            super::super::Options::MODERN,
        )
        .unwrap();
        assert!(out.contains("style {"), "{out}");
        assert!(out.contains("border: 1px solid black;"), "{out}");
        assert!(out.contains("padding: 4px;"), "{out}");
    }

    #[test]
    fn use_ref_and_forward_ref_emit_safe_no_op() {
        let component = crate::build(USE_REF).expect("valid component");
        let out = generate(&component, "ref.lite.tsx", super::super::Options::MODERN).unwrap();
        assert!(out.contains("this.inputRef = { current: null };"), "{out}");
        assert!(out.contains("this.inputRef.current?.focus();"), "{out}");
        assert!(!out.contains("ref=(inputRef)"), "{out}");

        let component = crate::build(FORWARD_REF).expect("valid component");
        let out = generate(&component, "forward.lite.tsx", super::super::Options::MODERN).unwrap();
        assert!(out.contains("this.ref = { current: null };"), "{out}");
        assert!(!out.contains("ref=(ref)"), "{out}");
    }

    const FRAGMENT_KEYED_FIXTURE: &str =
        include_str!("../../../../testdata/challenges/fragment-keyed.lite.tsx");

    #[test]
    fn keyed_fragment_renders_child_without_fragment_tag() {
        let ir = crate::build(FRAGMENT_KEYED_FIXTURE).expect("valid component");
        for options in [
            crate::codegen::Options::COMPAT,
            crate::codegen::Options::MODERN,
        ] {
            let out = generate(&ir, "testdata/challenges/fragment-keyed.lite.tsx", options).unwrap();
            assert!(!out.contains("<Fragment"), "{out}");
            assert!(
                out.contains("<span key=(`key-${option}`)>${option}</span>"),
                "{out}"
            );
        }
    }
}
