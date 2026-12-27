//! Shared parser/renderer for the `css` prop object.
//!
//! The Mitosis IR stores the `css` prop as the source object expression. Flat
//! declarations become regular rules, while nested object values (for example a
//! quoted `"@media (max-width: 500px)"` key) must be kept as real blocks
//! instead of being split on the colon inside the quoted key.

use serde_json::Value;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CssObject {
    pub decls: Vec<(String, String)>,
    pub blocks: Vec<CssBlock>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CssBlock {
    pub prelude: String,
    pub decls: Vec<(String, String)>,
    pub blocks: Vec<CssBlock>,
}

impl CssObject {
    pub fn is_empty(&self) -> bool {
        self.decls.is_empty() && self.blocks.is_empty()
    }

    pub fn has_blocks(&self) -> bool {
        !self.blocks.is_empty()
    }
}

fn is_wrapped_braces(s: &str) -> bool {
    let chars: Vec<char> = s.chars().collect();
    if chars.first() != Some(&'{') || chars.last() != Some(&'}') {
        return false;
    }
    let mut depth = 0i32;
    let mut quote: Option<char> = None;
    let mut escape = false;
    for (idx, c) in chars.iter().enumerate() {
        if let Some(q) = quote {
            if escape {
                escape = false;
            } else if *c == '\\' {
                escape = true;
            } else if *c == q {
                quote = None;
            }
            continue;
        }
        match c {
            '\'' | '"' | '`' => quote = Some(*c),
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 && idx + 1 < chars.len() {
                    return false;
                }
            }
            _ => {}
        }
    }
    depth == 0
}

fn split_top_level_commas(s: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut start = 0usize;
    let mut depth = 0i32;
    let mut quote: Option<char> = None;
    let mut escape = false;
    for (idx, c) in s.char_indices() {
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
            '{' | '[' | '(' => depth += 1,
            '}' | ']' | ')' => depth -= 1,
            ',' if depth == 0 => {
                parts.push(&s[start..idx]);
                start = idx + 1;
            }
            _ => {}
        }
    }
    if start <= s.len() {
        parts.push(&s[start..]);
    }
    parts
}

fn find_top_level_colon(s: &str) -> Option<usize> {
    let mut depth = 0i32;
    let mut quote: Option<char> = None;
    let mut escape = false;
    for (idx, c) in s.char_indices() {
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
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth -= 1,
            ':' if depth == 0 => return Some(idx),
            _ => {}
        }
    }
    None
}

fn unquote(value: &str) -> String {
    let trimmed = value.trim();
    if trimmed.len() >= 2 {
        let first = trimmed.chars().next().unwrap();
        let last = trimmed.chars().last().unwrap();
        if (first == '\'' && last == '\'') || (first == '"' && last == '"') {
            return trimmed[1..trimmed.len() - 1].to_string();
        }
    }
    trimmed.to_string()
}

fn unquote_key(key: &str) -> String {
    key.trim().trim_matches(|c| c == '\'' || c == '"').to_string()
}

fn css_object_entries(code: &str) -> Vec<(String, &str)> {
    let trimmed = code.trim();
    let inner = if is_wrapped_braces(trimmed) {
        &trimmed[1..trimmed.len() - 1]
    } else {
        trimmed
    };
    let mut entries = Vec::new();
    for raw_part in split_top_level_commas(inner) {
        let part = raw_part.trim();
        if part.is_empty() {
            continue;
        }
        let Some(colon) = find_top_level_colon(part) else {
            continue;
        };
        let key = unquote_key(&part[..colon]);
        if key.is_empty() {
            continue;
        }
        entries.push((key, part[colon + 1..].trim()));
    }
    entries
}

pub fn parse_css_object(code: &str) -> CssObject {
    let mut decls = Vec::new();
    let mut blocks = Vec::new();
    for (key, raw_value) in css_object_entries(code) {
        if is_wrapped_braces(raw_value) {
            let nested = parse_css_object(raw_value);
            blocks.push(CssBlock {
                prelude: key,
                decls: nested.decls,
                blocks: nested.blocks,
            });
        } else if raw_value.starts_with('[') {
            continue;
        } else {
            decls.push((key, unquote(raw_value)));
        }
    }
    CssObject { decls, blocks }
}

fn quoted_static_value(raw: &str) -> Option<String> {
    let chars: Vec<char> = raw.chars().collect();
    if chars.len() < 2 {
        return None;
    }
    let quote = chars[0];
    if quote != '\'' && quote != '"' && quote != '`' {
        return None;
    }
    let mut escape = false;
    let mut has_interpolation = false;
    let mut end = None;
    let mut i = 1usize;
    while i < chars.len() {
        let c = chars[i];
        if escape {
            escape = false;
            i += 1;
            continue;
        }
        if c == '\\' {
            escape = true;
            i += 1;
            continue;
        }
        if quote == '`' && c == '$' && i + 1 < chars.len() && chars[i + 1] == '{' {
            has_interpolation = true;
        }
        if c == quote {
            end = Some(i);
            break;
        }
        i += 1;
    }
    if end == Some(chars.len() - 1) && !has_interpolation {
        Some(chars[1..chars.len() - 1].iter().collect())
    } else {
        None
    }
}

fn is_number_literal(raw: &str) -> bool {
    let trimmed = raw.trim();
    let mut has_digit = false;
    for c in trimmed.chars() {
        match c {
            '0'..='9' => has_digit = true,
            '.' | '-' | '+' | 'e' | 'E' => {}
            _ => return false,
        }
    }
    has_digit
}

fn static_css_value(raw: &str) -> Option<String> {
    quoted_static_value(raw).or_else(|| is_number_literal(raw).then(|| raw.trim().to_string()))
}

pub(crate) fn style_object_entries(code: &str) -> Option<Vec<(String, String)>> {
    let trimmed = code.trim();
    if !is_wrapped_braces(trimmed) {
        return None;
    }
    let inner = &trimmed[1..trimmed.len() - 1];
    let mut entries = Vec::new();
    for raw_part in split_top_level_commas(inner) {
        let part = raw_part.trim();
        if part.is_empty() {
            continue;
        }
        let colon = find_top_level_colon(part)?;
        let key = unquote_key(&part[..colon]);
        let value = part[colon + 1..].trim();
        if key.is_empty() || value.is_empty() {
            return None;
        }
        entries.push((key, value.to_string()));
    }
    Some(entries)
}

/// Render a flat JS style object expression as CSS template segments with
/// `${expr}` interpolation points. Returns None when the expression is not a
/// plain object literal.
pub(crate) fn style_object_to_css_template(code: &str) -> Option<String> {
    let entries = style_object_entries(code)?;
    let parts: Vec<String> = entries
        .into_iter()
        .map(|(key, value)| {
            let prop = if key.starts_with("--") {
                key
            } else {
                css_property_name(&key)
            };
            format!("{prop}: ${{{value}}};")
        })
        .collect();
    Some(parts.join(" "))
}

struct HoistStyle {
    style: CssObject,
    dynamic: Vec<(String, String)>,
    had_block: bool,
}

fn parse_level_with_dynamic(
    code: &str,
    var_prefix: &str,
    var_counter: &mut usize,
    dynamic: &mut Vec<(String, String)>,
    nested: bool,
) -> (CssObject, bool) {
    let mut decls = Vec::new();
    let mut blocks = Vec::new();
    let mut had_block = false;
    for (key, raw_value) in css_object_entries(code) {
        if is_wrapped_braces(raw_value) {
            had_block = true;
            let (nested_obj, _) = parse_level_with_dynamic(
                raw_value,
                var_prefix,
                var_counter,
                dynamic,
                true,
            );
            if !nested_obj.is_empty() {
                blocks.push(CssBlock {
                    prelude: key,
                    decls: nested_obj.decls,
                    blocks: nested_obj.blocks,
                });
            }
        } else if raw_value.starts_with('[') {
            continue;
        } else if let Some(value) = static_css_value(raw_value) {
            decls.push((key, value));
        } else if nested {
            // A dynamic declaration inside a nested block cannot be written
            // into an inline style object directly, because the block only
            // applies conditionally (for example a media query). Preserve it
            // through a CSS custom property declared inline by the caller and
            // reference that variable from the block.
            let var = format!("--{var_prefix}-dyn-{}", *var_counter);
            *var_counter += 1;
            dynamic.push((var.clone(), raw_value.trim().to_string()));
            decls.push((key, format!("var({var})")));
        } else {
            dynamic.push((key, raw_value.trim().to_string()));
        }
    }
    (CssObject { decls, blocks }, had_block)
}

fn parse_hoist_style(code: &str, var_prefix: &str) -> HoistStyle {
    let mut dynamic = Vec::new();
    let mut var_counter = 0usize;
    let (style, had_block) =
        parse_level_with_dynamic(code, var_prefix, &mut var_counter, &mut dynamic, false);
    HoistStyle {
        style,
        dynamic,
        had_block,
    }
}

/// Raw CSS collected from `useStyle(...)` calls, dedented for stylesheet output.
pub(crate) fn component_style(component: &Value) -> Option<String> {
    let raw = component.get("style").and_then(Value::as_str)?;
    let lines: Vec<&str> = raw.lines().collect();
    let mut start = 0usize;
    while start < lines.len() && lines[start].trim().is_empty() {
        start += 1;
    }
    let mut end = lines.len();
    while end > start && lines[end - 1].trim().is_empty() {
        end -= 1;
    }
    if start >= end {
        return None;
    }
    let min_indent = lines[start..end]
        .iter()
        .filter(|line| !line.trim().is_empty())
        .map(|line| line.chars().take_while(|c| *c == ' ' || *c == '\t').count())
        .min()
        .unwrap_or(0);
    let out = lines[start..end]
        .iter()
        .map(|line| {
            if line.trim().is_empty() {
                String::new()
            } else {
                line.chars().skip(min_indent).collect::<String>()
            }
        })
        .collect::<Vec<_>>()
        .join("\n");
    (!out.trim().is_empty()).then_some(out)
}

/// Append raw `useStyle` CSS after stylesheet rules collected from `css` props.
pub(crate) fn merge_component_style(css: String, component: &Value) -> String {
    let Some(custom) = component_style(component) else {
        return css;
    };
    if css.trim().is_empty() {
        custom
    } else {
        format!("{css}\n{custom}")
    }
}

/// Parse a css object for a target that emits a stylesheet itself. Static
/// declarations become rules, while dynamic expression values are returned
/// separately so the caller can move them to an inline style binding. Dynamic
/// values inside nested blocks are preserved as CSS custom properties.
pub(crate) fn parse_css_for_target(
    code: &str,
    class_name: &str,
) -> (CssObject, Vec<(String, String)>) {
    let mut dynamic = Vec::new();
    let mut var_counter = 0usize;
    let (style, _) =
        parse_level_with_dynamic(code, class_name, &mut var_counter, &mut dynamic, false);
    (style, dynamic)
}

fn js_string_literal(value: &str) -> String {
    let escaped = value
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n");
    format!("\"{escaped}\"")
}

fn js_property_key(key: &str) -> String {
    let mut chars = key.chars();
    let starts_ident = matches!(chars.next(), Some(c) if c.is_ascii_alphabetic() || c == '_' || c == '$');
    if starts_ident && chars.all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '$') {
        key.to_string()
    } else {
        js_string_literal(key)
    }
}

fn dynamic_style_object(dynamic: &[(String, String)]) -> String {
    let entries: Vec<String> = dynamic
        .iter()
        .map(|(key, value)| format!("{}: {value}", js_property_key(key)))
        .collect();
    format!("{{ {} }}", entries.join(", "))
}

fn merge_style_object_code(existing: Option<&str>, dynamic: &[(String, String)]) -> String {
    let new_object = dynamic_style_object(dynamic);
    let Some(old) = existing.map(str::trim).filter(|s| !s.is_empty()) else {
        return new_object;
    };
    if is_wrapped_braces(old) {
        let inner = old[1..old.len() - 1].trim();
        if inner.is_empty() {
            new_object
        } else {
            let new_inner = new_object[1..new_object.len() - 1].trim();
            format!("{{ {inner}, {new_inner} }}")
        }
    } else {
        let new_inner = new_object[1..new_object.len() - 1].trim();
        format!("{{ ...({old}), {new_inner} }}")
    }
}

pub(crate) fn merge_generated_class(
    map: &mut serde_json::Map<String, Value>,
    class_name: &str,
) {
    let dynamic_key = ["class", "className"]
        .into_iter()
        .find(|key| {
            map.get("bindings")
                .and_then(Value::as_object)
                .is_some_and(|bindings| bindings.contains_key(*key))
        });
    let existing_static = map
        .get("properties")
        .and_then(Value::as_object)
        .and_then(|props| props.get("class").or_else(|| props.get("className")))
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let combined_static = format!("{existing_static} {class_name}")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    if let Some(key) = dynamic_key {
        if let Some(props) = map.get_mut("properties").and_then(Value::as_object_mut) {
            props.remove("class");
            props.remove("className");
        }
        if let Some(bindings) = map.get_mut("bindings").and_then(Value::as_object_mut)
            && let Some(binding) = bindings.get_mut(key).and_then(Value::as_object_mut)
        {
            let old_code = binding
                .get("code")
                .and_then(Value::as_str)
                .unwrap_or("")
                .trim()
                .to_string();
            let new_code = if old_code.is_empty() {
                js_string_literal(&combined_static)
            } else {
                // Guard optional class values: null/undefined must not turn
                // into literal class tokens in the rendered attribute.
                format!(
                    "{} + (({}) ?? \"\")",
                    js_string_literal(&format!("{combined_static} ")),
                    old_code
                )
            };
            binding.insert("code".to_string(), Value::String(new_code));
        }
    } else {
        let props_value = map
            .entry("properties".to_string())
            .or_insert_with(|| Value::Object(serde_json::Map::new()));
        if let Some(props) = props_value.as_object_mut() {
            props.remove("className");
            props.insert("class".to_string(), Value::String(combined_static));
        }
    }
}

pub(crate) fn merge_dynamic_style(
    map: &mut serde_json::Map<String, Value>,
    dynamic: &[(String, String)],
) {
    let existing = map
        .get("bindings")
        .and_then(Value::as_object)
        .and_then(|bindings| bindings.get("style"))
        .and_then(|binding| binding.get("code"))
        .and_then(Value::as_str)
        .map(str::to_string);
    let new_code = merge_style_object_code(existing.as_deref(), dynamic);
    if let Some(props) = map.get_mut("properties").and_then(Value::as_object_mut) {
        props.remove("style");
    }
    let bindings_value = map
        .entry("bindings".to_string())
        .or_insert_with(|| Value::Object(serde_json::Map::new()));
    if let Some(bindings) = bindings_value.as_object_mut() {
        if let Some(binding) = bindings.get_mut("style").and_then(Value::as_object_mut) {
            binding.insert("code".to_string(), Value::String(new_code));
        } else {
            bindings.insert(
                "style".to_string(),
                serde_json::json!({
                    "bindingType": "expression",
                    "code": new_code,
                    "type": "single"
                }),
            );
        }
    }
}

fn render_object(
    selector: &str,
    obj: &CssObject,
    format_key: &dyn Fn(&str) -> String,
    indent: usize,
    lines: &mut Vec<String>,
) {
    let pad = "  ".repeat(indent);
    if !obj.decls.is_empty() {
        lines.push(format!("{pad}{selector} {{"));
        for (key, value) in &obj.decls {
            lines.push(format!("{pad}  {}: {value};", format_key(key)));
        }
        lines.push(format!("{pad}}}"));
    }
    for block in &obj.blocks {
        let prelude = block.prelude.trim();
        if prelude.is_empty() {
            continue;
        }
        let child = CssObject {
            decls: block.decls.clone(),
            blocks: block.blocks.clone(),
        };
        if prelude.starts_with('@') {
            lines.push(format!("{pad}{prelude} {{"));
            render_object(selector, &child, format_key, indent + 1, lines);
            lines.push(format!("{pad}}}"));
        } else {
            let nested = if prelude.contains('&') {
                prelude.replace('&', selector)
            } else {
                format!("{selector} {prelude}")
            };
            render_object(&nested, &child, format_key, indent, lines);
        }
    }
}

/// Render one class selector plus its nested blocks (for example `@media`).
/// Lines use two-space indentation without a leading indent.
pub fn css_rule_lines(
    selector: &str,
    style: &CssObject,
    format_key: &dyn Fn(&str) -> String,
) -> Vec<String> {
    let mut lines = Vec::new();
    render_object(selector, style, format_key, 0, &mut lines);
    lines
}

/// Render a list of class styles joined by newlines.
fn render_style_sheet(
    styles: &[(String, CssObject)],
    format_key: &dyn Fn(&str) -> String,
) -> String {
    let mut lines = Vec::new();
    for (class, style) in styles {
        if style.is_empty() {
            continue;
        }
        lines.extend(css_rule_lines(&format!(".{class}"), style, format_key));
    }
    lines.join("\n")
}

pub fn css_property_name(prop: &str) -> String {
    if prop.starts_with("--") {
        return prop.to_string();
    }
    let mut out = String::new();
    for (i, ch) in prop.char_indices() {
        if ch.is_uppercase() {
            if i > 0 {
                out.push('-');
            }
            if i == 0 && prop.len() > 1 && prop.chars().nth(1).is_some_and(char::is_uppercase) {
                out.push('-');
            }
            out.extend(ch.to_lowercase());
        } else {
            out.push(ch);
        }
    }
    out
}

/// Remove nested block entries from a JS css object expression, keeping the
/// flat declarations as raw source. Used by targets that cannot express media
/// queries in their inline style object.
pub fn strip_css_blocks(code: &str) -> Option<String> {
    let trimmed = code.trim();
    let inner = if is_wrapped_braces(trimmed) {
        &trimmed[1..trimmed.len() - 1]
    } else {
        trimmed
    };
    let mut kept = Vec::new();
    for raw_part in split_top_level_commas(inner) {
        let part = raw_part.trim();
        if part.is_empty() {
            continue;
        }
        let Some(colon) = find_top_level_colon(part) else {
            continue;
        };
        let raw_value = part[colon + 1..].trim();
        if is_wrapped_braces(raw_value) {
            continue;
        }
        kept.push(part.to_string());
    }
    if kept.is_empty() {
        None
    } else {
        Some(format!("{{ {} }}", kept.join(", ")))
    }
}

pub fn escape_template_literal(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let chars: Vec<char> = s.chars().collect();
    let mut i = 0usize;
    while i < chars.len() {
        match chars[i] {
            '\\' => out.push_str("\\\\"),
            '`' => out.push_str("\\`"),
            '$' if i + 1 < chars.len() && chars[i + 1] == '{' => {
                out.push_str("\\$");
            }
            c => out.push(c),
        }
        i += 1;
    }
    out
}

fn class_slug(name: &str) -> String {
    let mut out = String::new();
    let mut prev_dash = false;
    for c in name.chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
            prev_dash = false;
        } else if !out.is_empty() && !prev_dash {
            out.push('-');
            prev_dash = true;
        }
    }
    let trimmed = out.trim_matches('-').to_string();
    if trimmed.is_empty() {
        "component".to_string()
    } else {
        trimmed
    }
}

fn hoist_walk(
    value: &mut Value,
    component_slug: &str,
    styles: &mut Vec<(String, CssObject)>,
    counter: &mut usize,
) {
    if let Value::Object(map) = value {
        let css_code = map
            .get("bindings")
            .and_then(Value::as_object)
            .and_then(|b| b.get("css"))
            .and_then(|b| b.get("code"))
            .and_then(Value::as_str)
            .map(str::to_string);
        if let Some(code) = css_code {
            let var_prefix = format!("{component_slug}-{}", *counter + 1);
            let parsed = parse_hoist_style(&code, &var_prefix);
            if parsed.had_block {
                if !parsed.style.is_empty() {
                    *counter += 1;
                    let class_name = format!("mitosis-{component_slug}-{}", *counter);
                    merge_generated_class(map, &class_name);
                    styles.push((class_name, parsed.style));
                }
                if !parsed.dynamic.is_empty() {
                    merge_dynamic_style(map, &parsed.dynamic);
                }
                if let Some(bindings) = map.get_mut("bindings").and_then(Value::as_object_mut) {
                    bindings.remove("css");
                }
            }
        }
        for child in map.values_mut() {
            hoist_walk(child, component_slug, styles, counter);
        }
    } else if let Value::Array(items) = value {
        for item in items {
            hoist_walk(item, component_slug, styles, counter);
        }
    }
}

/// Hoist css props containing nested blocks (media queries) to generated
/// classes plus a stylesheet string, leaving flat css props untouched for
/// targets whose existing inline-style output is part of the golden output.
pub fn hoist_media_css(component: &mut Value) -> String {
    let name = component
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or("Component");
    let slug = class_slug(name);
    let mut styles = Vec::new();
    let mut counter = 0usize;
    hoist_walk(component, &slug, &mut styles, &mut counter);
    render_style_sheet(&styles, &css_property_name)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const MEDIA_CSS: &str = "{ color: 'red', padding: '8px', '@media (max-width: 500px)': { color: 'blue', padding: '4px' } }";

    fn media_component() -> Value {
        json!({
            "name": "MediaBox",
            "children": [{
                "name": "div",
                "properties": {},
                "bindings": {
                    "css": {
                        "bindingType": "expression",
                        "code": MEDIA_CSS,
                        "type": "single"
                    }
                },
                "children": []
            }]
        })
    }

    fn media_dynamic_class_component() -> Value {
        json!({
            "name": "MediaBox",
            "children": [{
                "name": "div",
                "properties": {},
                "bindings": {
                    "css": {
                        "bindingType": "expression",
                        "code": MEDIA_CSS,
                        "type": "single"
                    },
                    "class": {
                        "bindingType": "expression",
                        "code": "props.cls",
                        "type": "single"
                    }
                },
                "children": []
            }]
        })
    }

    fn media_dynamic_value_component() -> Value {
        json!({
            "name": "MediaBox",
            "children": [{
                "name": "div",
                "properties": {},
                "bindings": {
                    "css": {
                        "bindingType": "expression",
                        "code": "{ color: props.color, padding: '8px', '@media (max-width: 500px)': { color: 'blue', padding: '4px' } }",
                        "type": "single"
                    }
                },
                "children": []
            }]
        })
    }

    fn flat_dynamic_component() -> Value {
        json!({
            "name": "MediaBox",
            "children": [{
                "name": "div",
                "properties": {},
                "bindings": {
                    "css": {
                        "bindingType": "expression",
                        "code": "{ color: props.color }",
                        "type": "single"
                    }
                },
                "children": []
            }]
        })
    }

    #[test]
    fn parses_flat_declarations_and_media_blocks() {
        let style = parse_css_object("{ color: 'red', padding: '8px' }");
        assert_eq!(
            style.decls,
            vec![
                ("color".to_string(), "red".to_string()),
                ("padding".to_string(), "8px".to_string())
            ]
        );
        assert!(style.blocks.is_empty());

        let style = parse_css_object(MEDIA_CSS);
        assert_eq!(style.decls.len(), 2);
        assert_eq!(style.blocks.len(), 1);
        let block = &style.blocks[0];
        assert_eq!(block.prelude, "@media (max-width: 500px)");
        assert_eq!(
            block.decls,
            vec![
                ("color".to_string(), "blue".to_string()),
                ("padding".to_string(), "4px".to_string())
            ]
        );
    }

    #[test]
    fn renders_nested_media_rule_after_base_rule() {
        let style = parse_css_object(MEDIA_CSS);
        let rules = css_rule_lines(".div", &style, &|key| css_property_name(key)).join("\n");
        assert_eq!(
            rules,
            ".div {\n  color: red;\n  padding: 8px;\n}\n@media (max-width: 500px) {\n  .div {\n    color: blue;\n    padding: 4px;\n  }\n}"
        );
    }

    #[test]
    fn strips_media_blocks_for_react_native() {
        assert_eq!(
            strip_css_blocks(MEDIA_CSS).as_deref(),
            Some("{ color: 'red', padding: '8px' }")
        );
        assert_eq!(
            strip_css_blocks("{ '@media (max-width: 500px)': { color: 'blue' } }"),
            None
        );
    }

    #[test]
    fn hoists_media_css_to_class_and_stylesheet() {
        let mut component = media_component();
        let css = hoist_media_css(&mut component);
        assert!(css.contains(".mitosis-mediabox-1 {"));
        assert!(css.contains("@media (max-width: 500px) {"));
        let node = &component["children"][0];
        assert!(node["bindings"].get("css").is_none());
        assert_eq!(node["properties"]["class"], "mitosis-mediabox-1");
    }

    #[test]
    fn dynamic_class_binding_merges_into_one_attribute() {
        let mut component = media_dynamic_class_component();
        let css = hoist_media_css(&mut component);
        assert!(css.contains("@media (max-width: 500px)"));
        let node = &component["children"][0];
        assert!(node["properties"].get("class").is_none());
        assert_eq!(
            node["bindings"]["class"]["code"],
            "\"mitosis-mediabox-1 \" + ((props.cls) ?? \"\")"
        );

        for options in [super::super::Options::MODERN, super::super::Options::COMPAT] {
            let react = super::super::generate(
                "react",
                &media_dynamic_class_component(),
                "media.lite.tsx",
                options,
            )
            .expect("react");
            assert_eq!(react.matches("className=").count(), 1, "{react}");
            assert!(
                react.contains(
                    "className={\"mitosis-mediabox-1 \" + ((props.cls) ?? \"\")}"
                ),
                "{react}"
            );

            let solid = super::super::generate(
                "solid",
                &media_dynamic_class_component(),
                "media.lite.tsx",
                options,
            )
            .expect("solid");
            assert_eq!(solid.matches("class=").count(), 1, "{solid}");
            assert!(
                solid.contains(
                    "class={\"mitosis-mediabox-1 \" + ((props.cls) ?? \"\")}"
                ),
                "{solid}"
            );
        }
    }

    #[test]
    fn static_class_merges_with_generated_class() {
        let mut component = media_component();
        component["children"][0]["properties"]["class"] = json!("existing");
        hoist_media_css(&mut component);
        assert_eq!(
            component["children"][0]["properties"]["class"],
            "existing mitosis-mediabox-1"
        );
    }

    #[test]
    fn media_query_keeps_dynamic_css_as_inline_style() {
        let mut component = media_dynamic_value_component();
        let css = hoist_media_css(&mut component);
        assert!(css.contains("padding: 8px;"), "{css}");
        assert!(css.contains("@media (max-width: 500px)"), "{css}");
        assert!(css.contains("color: blue;"), "{css}");
        assert!(!css.contains("props.color"), "{css}");
        let node = &component["children"][0];
        assert!(node["bindings"].get("css").is_none());
        assert_eq!(
            node["bindings"]["style"]["code"],
            "{ color: props.color }"
        );

        for target in ["react", "solid"] {
            for options in [super::super::Options::MODERN, super::super::Options::COMPAT] {
                let out = super::super::generate(
                    target,
                    &media_dynamic_value_component(),
                    "media.lite.tsx",
                    options,
                )
                .expect("generate");
                assert!(out.contains("@media (max-width: 500px)"), "{out}");
                assert!(out.contains("style={{ color: props.color }}"), "{out}");
                assert!(!out.contains("color: props.color;"), "{out}");
                assert!(out.contains("color: blue;"), "{out}");
            }
        }
    }

    #[test]
    fn flat_dynamic_css_stays_inline_expression() {
        let mut hoisted = flat_dynamic_component();
        assert!(hoist_media_css(&mut hoisted).is_empty());
        assert!(
            hoisted["children"][0]["bindings"]
                .get("css")
                .is_some()
        );

        for target in ["react", "solid"] {
            let out = super::super::generate(
                target,
                &flat_dynamic_component(),
                "media.lite.tsx",
                super::super::Options::MODERN,
            )
            .expect("generate");
            assert!(!out.contains("<style>"), "{out}");
            assert!(!out.contains("mitosis-"), "{out}");
            assert!(out.contains("color: props.color"), "{out}");
        }
        let react_compat = super::super::generate(
            "react",
            &flat_dynamic_component(),
            "media.lite.tsx",
            super::super::Options::COMPAT,
        )
        .expect("react compat");
        assert!(!react_compat.contains("<style>"));
        assert!(react_compat.contains("props.color"));
    }

    #[test]
    fn media_query_compiles_in_all_css_targets() {
        let targets = [
            "react",
            "svelte",
            "vue",
            "html",
            "solid",
            "angular",
            "qwik",
            "stencil",
            "lit",
            "preact",
            "rsc",
            "webcomponent",
            "customElement",
            "alpine",
            "liquid",
            "marko",
            "taro",
            "mitosis",
            "template",
        ];
        let component = media_component();
        for target in targets {
            for options in [super::super::Options::MODERN, super::super::Options::COMPAT] {
                let out = super::super::generate(target, &component, "media.lite.tsx", options)
                    .unwrap_or_else(|err| panic!("{target} failed: {err}"));
                assert!(
                    !out.contains("media-max-width"),
                    "{target} left a mangled media key:\n{out}"
                );
                assert!(
                    out.contains("@media (max-width: 500px)"),
                    "{target} did not emit a media block:\n{out}"
                );
            }
        }

        for options in [super::super::Options::MODERN, super::super::Options::COMPAT] {
            let react = super::super::generate("react", &component, "media.lite.tsx", options)
                .expect("react");
            assert!(react.contains("<style>{"));
            assert!(react.contains("className=\"mitosis-mediabox-1\""));

            let native = super::super::generate("reactNative", &component, "media.lite.tsx", options)
                .expect("reactNative");
            assert!(!native.contains("@media"));
            assert!(!native.contains("media-max-width"));
        }
    }

    #[test]
    fn nested_dynamic_media_value_is_preserved_via_custom_property() {
        let raw = json!({
            "name": "MediaBox",
            "children": [{
                "name": "div",
                "properties": {},
                "bindings": {
                    "css": {
                        "bindingType": "expression",
                        "code": "{ padding: '8px', '@media (max-width: 500px)': { color: props.color, padding: '4px' } }",
                        "type": "single"
                    }
                },
                "children": []
            }]
        });
        let mut component = raw.clone();
        let css = hoist_media_css(&mut component);
        assert!(
            css.contains("color: var(--mediabox-1-dyn-0);"),
            "{css}"
        );
        assert!(!css.contains("props.color;"), "{css}");
        let node = &component["children"][0];
        let style_code = node["bindings"]["style"]["code"].as_str().unwrap();
        assert!(
            style_code.contains("\"--mediabox-1-dyn-0\": props.color"),
            "{style_code}"
        );

        let react = super::super::generate(
            "react",
            &raw,
            "media.lite.tsx",
            super::super::Options::MODERN,
        )
        .expect("react");
        assert!(react.contains("color: var(--mediabox-1-dyn-0);"), "{react}");
        assert!(react.contains("\"--mediabox-1-dyn-0\": props.color"), "{react}");
        assert!(!react.contains("props.color;"), "{react}");

        let solid = super::super::generate(
            "solid",
            &raw,
            "media.lite.tsx",
            super::super::Options::MODERN,
        )
        .expect("solid");
        assert!(solid.contains("color: var(--mediabox-1-dyn-0);"), "{solid}");
        assert!(solid.contains("\"--mediabox-1-dyn-0\": props.color"), "{solid}");
        assert!(!solid.contains("props.color;"), "{solid}");
    }

    const MEDIA_QUERY_FIXTURE: &str =
        include_str!("../../../../testdata/challenges/media-query.lite.tsx");
    const MEDIA_DYNAMIC_FIXTURE: &str =
        include_str!("../../../../testdata/challenges/media-query-dynamic.lite.tsx");
    const MEDIA_NESTED_FIXTURE: &str =
        include_str!("../../../../testdata/challenges/media-query-nested.lite.tsx");

    #[test]
    fn media_query_fixtures_cover_all_targets_including_swift() {
        let component = crate::build(MEDIA_QUERY_FIXTURE).expect("media-query fixture");
        for target in super::super::TARGETS {
            for options in [super::super::Options::MODERN, super::super::Options::COMPAT] {
                let out = super::super::generate(
                    target,
                    &component,
                    "media-query.lite.tsx",
                    options,
                )
                .unwrap_or_else(|err| panic!("{target} failed: {err}"));
                assert!(
                    !out.contains("media-max-width"),
                    "{target} left a mangled media key:\n{out}"
                );
                if matches!(*target, "reactNative" | "swift") {
                    assert!(!out.contains("@media"), "{target}:\n{out}");
                } else {
                    assert!(
                        out.contains("@media (max-width: 500px)"),
                        "{target} did not emit a media block:\n{out}"
                    );
                }
            }
        }

        let swift = super::super::generate(
            "swift",
            &component,
            "media-query.lite.tsx",
            super::super::Options::MODERN,
        )
        .expect("swift");
        assert!(swift.contains("struct MediaBox: View"), "{swift}");
        assert!(swift.contains("let label: Any"), "{swift}");
        assert!(!swift.contains("@media"), "{swift}");
        assert!(!swift.contains("color: red"), "{swift}");

        let dynamic = crate::build(MEDIA_DYNAMIC_FIXTURE).expect("media-query-dynamic fixture");
        for target in super::super::TARGETS {
            for options in [super::super::Options::MODERN, super::super::Options::COMPAT] {
                let out = super::super::generate(
                    target,
                    &dynamic,
                    "media-query-dynamic.lite.tsx",
                    options,
                )
                .unwrap_or_else(|err| panic!("{target} failed: {err}"));
                assert!(
                    !out.contains("color: props.color;"),
                    "{target} emitted a dynamic CSS literal:\n{out}"
                );
                assert!(
                    out.matches("class=").count() <= 1,
                    "{target} duplicated the class attribute:\n{out}"
                );

                // Both the root div and the child span carry a dynamic css
                // value, so every target that expresses inline styles must
                // preserve two dynamic style bindings (not only the root).
                let markers: &[&str] = match *target {
                    "react" | "preact" | "rsc" | "qwik" | "taro" | "reactNative"
                    | "solid" => &["props.color"],
                    "svelte" => &["style={`"],
                    "vue" => &[":style=\""],
                    "html" => &["Object.assign(el.style,"],
                    "webcomponent" | "customElement" => &["Object.assign(el.style,"],
                    "angular" => &["[ngStyle]=\""],
                    "stencil" => &["style={{"],
                    "lit" => &["style=\"color: ${"],
                    "alpine" => &["x-bind:style=\""],
                    "marko" => &["style=({ color: "],
                    "template" => &["style=\"color: ${"],
                    "mitosis" => &["css={{"],
                    "liquid" | "swift" => &[],
                    other => panic!("unexpected target {other}"),
                };
                // Compat solid leaves flat dynamic css on the original css
                // prop instead of converting the child to an inline style.
                let expected = if *target == "solid" && !options.modern {
                    1
                } else {
                    2
                };
                for marker in markers {
                    assert!(
                        out.matches(marker).count() >= expected,
                        "{target} lost a dynamic style binding ({marker}):\n{out}"
                    );
                }
                if *target == "angular" {
                    assert!(out.contains("@Input() cls;"), "{out}");
                    assert!(out.contains("@Input() color;"), "{out}");
                }
                if *target == "liquid" {
                    assert!(
                        !out.contains("style="),
                        "liquid cannot express dynamic style bindings:\n{out}"
                    );
                }
            }
        }

        let svelte = super::super::generate(
            "svelte",
            &dynamic,
            "media-query-dynamic.lite.tsx",
            super::super::Options::MODERN,
        )
        .expect("svelte");
        assert!(svelte.contains("style={`color: ${color};`}"), "{svelte}");
        assert!(svelte.contains("((cls) ?? \"\")"), "{svelte}");

        let vue = super::super::generate(
            "vue",
            &dynamic,
            "media-query-dynamic.lite.tsx",
            super::super::Options::MODERN,
        )
        .expect("vue");
        assert!(vue.contains(":style=\"{ color: color }\""), "{vue}");
        assert!(vue.contains("((cls) ?? &quot;&quot;)"), "{vue}");

        let angular = super::super::generate(
            "angular",
            &dynamic,
            "media-query-dynamic.lite.tsx",
            super::super::Options::MODERN,
        )
        .expect("angular");
        assert!(
            angular.contains("[ngStyle]=\"{ color: color }\""),
            "{angular}"
        );
        assert_eq!(angular.matches("[attr.class]").count(), 1, "{angular}");

        let lit = super::super::generate(
            "lit",
            &dynamic,
            "media-query-dynamic.lite.tsx",
            super::super::Options::MODERN,
        )
        .expect("lit");
        assert!(lit.contains("style=\"color: ${this.color};\""), "{lit}");

        let template = super::super::generate(
            "template",
            &dynamic,
            "media-query-dynamic.lite.tsx",
            super::super::Options::MODERN,
        )
        .expect("template");
        assert!(template.contains("style=\"color: ${"), "{template}");

        let liquid = super::super::generate(
            "liquid",
            &dynamic,
            "media-query-dynamic.lite.tsx",
            super::super::Options::MODERN,
        )
        .expect("liquid");
        assert!(liquid.contains("class=\"div {{cls}}\""), "{liquid}");

        let swift = super::super::generate(
            "swift",
            &dynamic,
            "media-query-dynamic.lite.tsx",
            super::super::Options::MODERN,
        )
        .expect("swift");
        assert!(swift.contains("struct MediaDynamic: View"), "{swift}");
        assert!(swift.contains("let cls: Any"), "{swift}");
        assert!(swift.contains("let color: Any"), "{swift}");
        assert!(!swift.contains("@media"), "{swift}");
        assert!(!swift.contains("props.color"), "{swift}");
    }

    #[test]
    fn child_css_survives_recursive_collection_in_alpine_and_liquid() {
        let nested = crate::build(MEDIA_NESTED_FIXTURE).expect("media-query-nested fixture");

        let alpine = super::super::generate(
            "alpine",
            &nested,
            "media-query-nested.lite.tsx",
            super::super::Options::MODERN,
        )
        .expect("alpine");
        assert!(
            alpine.contains("x-bind:style=\"{ color: color }\""),
            "{alpine}"
        );
        assert!(alpine.contains("@media (max-width: 500px)"), "{alpine}");

        let liquid = super::super::generate(
            "liquid",
            &nested,
            "media-query-nested.lite.tsx",
            super::super::Options::MODERN,
        )
        .expect("liquid");
        assert!(liquid.contains(".span {"), "{liquid}");
        assert!(liquid.contains("font-weight: bold;"), "{liquid}");
        assert!(liquid.contains("@media (max-width: 500px)"), "{liquid}");
        assert!(!liquid.contains("color: props.color"), "{liquid}");
    }
}
