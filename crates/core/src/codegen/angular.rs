//! IR → Angular.
//!
//! `options.modern == false` reproduces the original CLI byte-exactly; `modern`
//! is the cleaned-up variant.
use serde_json::{Map, Value};
use std::cell::RefCell;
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

/// Replaces `state.x` / `props.x` with `<prefix><x>`.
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

fn rewrite_ref_identifiers(code: &str, ref_names: &[String]) -> String {
    if ref_names.is_empty() {
        return code.to_string();
    }
    let chars: Vec<char> = code.chars().collect();
    let mut out = String::with_capacity(code.len() + 16);
    let mut i = 0usize;
    let mut prev_sig: Option<char> = None;
    while i < chars.len() {
        let c = chars[i];
        if c == '\'' || c == '"' || c == '`' {
            let quote = c;
            out.push(c);
            i += 1;
            while i < chars.len() {
                let ch = chars[i];
                out.push(ch);
                i += 1;
                if ch == '\\' && i < chars.len() {
                    out.push(chars[i]);
                    i += 1;
                } else if ch == quote {
                    break;
                }
            }
            prev_sig = Some(quote);
            continue;
        }
        if is_ident_start(c) && (i == 0 || !is_ident_char(chars[i - 1])) {
            let start = i;
            i += 1;
            while i < chars.len() && is_ident_char(chars[i]) {
                i += 1;
            }
            let ident: String = chars[start..i].iter().collect();
            if prev_sig != Some('.') && ref_names.iter().any(|name| name == &ident) {
                out.push_str("this.");
            }
            out.push_str(&ident);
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

fn class_code(code: &str, ref_names: &[String]) -> String {
    let code = replace_namespace_refs(code, "state", "this.");
    let code = replace_namespace_refs(&code, "props", "this.");
    let code = normalize_quotes(&code);
    rewrite_ref_identifiers(&code, ref_names)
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
    // `(item) =>` → `item =>` (Prettier default for one argument).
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
    let ref_names: Vec<String> = ref_stubs(component).into_iter().map(|(name, _)| name).collect();
    let mut properties = Vec::new();
    let mut getters = Vec::new();
    let mut methods = Vec::new();
    for (key, val) in state {
        let kind = val.get("type").and_then(Value::as_str).unwrap_or("property");
        let code = val.get("code").and_then(Value::as_str).unwrap_or("0");
        match kind {
            "getter" => {
                let transformed = class_code(code, &ref_names);
                let mut lines = indent_block(&transformed, 2);
                if lines.is_empty() {
                    lines.push(format!("  get {key}() {{}}"));
                }
                getters.extend(lines);
            }
            "method" | "setter" => {
                let transformed = class_code(code, &ref_names);
                methods.extend(indent_block(&transformed, 2));
            }
            "function" => {
                methods.push(format!("  {key} = {};", class_code(code, &ref_names)));
            }
            _ => {
                properties.push(format!("  {key} = {};", class_code(code, &ref_names)));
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

pub(crate) fn collect_props(component: &Value) -> (Vec<String>, Vec<String>) {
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
    outputs: &'a [String],
    trackby_methods: Vec<String>,
    trackby_map: HashMap<usize, String>,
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
    if let Some(code) = binding_code(node, "key")
        && !code.trim().is_empty()
    {
        return Some(code.to_string());
    }
    for child in node_children(node) {
        if let Some(found) = find_key_code(child, depth + 1) {
            return Some(found);
        }
    }
    None
}

fn collect_trackby(node: &Value, ctx: &mut Ctx) {
    if node_name(node) == "For" {
        let modern = ctx.modern;
        let key = node_children(node)
            .iter()
            .find_map(|c| find_key_code(c, 0))
            .or_else(|| {
                if !modern {
                    return None;
                }
                binding_code(node, "key")
                    .filter(|code| !code.trim().is_empty())
                    .map(str::to_string)
            });
        if let Some(key_code) = key {
            let for_name = node
                .get("scope")
                .and_then(|s| s.get("forName"))
                .and_then(Value::as_str)
                .unwrap_or("item");
            let idx = ctx.trackby_methods.len();
            let method = format!("trackBy{}{}", capitalize(for_name), idx);
            let ret = template_code(&key_code, ctx.outputs);
            ctx.trackby_methods.push(format!(
                "  {method}(index, {for_name}) {{\n    return {ret};\n  }}"
            ));
            ctx.trackby_map.insert(node as *const Value as usize, method);
        }
    }
    for child in node_children(node) {
        collect_trackby(child, ctx);
    }
    if let Some(alt) = node.get("meta").and_then(|m| m.get("else")) {
        collect_trackby(alt, ctx);
    }
}

fn for_spec(node: &Value, ctx: &Ctx) -> String {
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
    if let Some(method) = ctx.trackby_map.get(&(node as *const Value as usize)) {
        spec.push_str(&format!("; trackBy: {method}"));
    }
    spec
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

fn css_property_name(key: &str) -> String {
    key.chars()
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
        })
}

fn collect_css_node(node: &mut Value, blocks: &RefCell<Vec<(String, String)>>) {
    let css_code = node
        .get("bindings")
        .and_then(Value::as_object)
        .and_then(|b| b.get("css"))
        .and_then(|b| b.get("code"))
        .and_then(Value::as_str)
        .map(str::to_string);
    if let Some(code) = css_code {
        let class = css_class_name(node);
        let (style, dynamic) = super::css::parse_css_for_target(&code, &class);
        if !style.is_empty() {
            let block = super::css::css_rule_lines(
                &format!(".{class}"),
                &style,
                &|key| css_property_name(key),
            )
            .join("\n");
            let mut blocks = blocks.borrow_mut();
            if !blocks.iter().any(|(name, _)| name == &class) {
                blocks.push((class.clone(), block));
            }
        }
        if let Some(obj) = node.as_object_mut() {
            if !style.is_empty() {
                let has_static_class = obj
                    .get("properties")
                    .and_then(Value::as_object)
                    .is_some_and(|p| p.get("class").is_some() || p.get("className").is_some());
                let has_dynamic_class = obj
                    .get("bindings")
                    .and_then(Value::as_object)
                    .is_some_and(|b| b.contains_key("class") || b.contains_key("className"));
                if has_static_class && has_dynamic_class {
                    if let Some(props) = obj.get_mut("properties").and_then(Value::as_object_mut) {
                        props.remove("class");
                        props.remove("className");
                    }
                    super::css::merge_generated_class(obj, &class);
                } else if !has_static_class {
                    super::css::merge_generated_class(obj, &class);
                }
            }
            if !dynamic.is_empty() {
                super::css::merge_dynamic_style(obj, &dynamic);
            }
            if let Some(b) = obj.get_mut("bindings").and_then(Value::as_object_mut) {
                b.remove("css");
            }
        }
    }
    if let Some(children) = node.get_mut("children").and_then(Value::as_array_mut) {
        for child in children {
            collect_css_node(child, blocks);
        }
    }
}

fn register_css(node: &Value, ctx: &Ctx) -> Option<String> {
    let code = binding_code(node, "css")?;
    let class = css_class_name(node);
    let style = super::css::parse_css_object(code);
    let block = super::css::css_rule_lines(
        &format!(".{class}"),
        &style,
        &|key| css_property_name(key),
    )
    .join("\n");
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
    let mut normal: Vec<String> = Vec::new();
    let mut events: Vec<String> = Vec::new();
    if let Some(b) = bindings(node) {
        for (key, val) in b {
            if matches!(key.as_str(), "_text" | "css" | "when" | "each" | "key" | "ref") {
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
                events.push(format!("({event_name})=\"{transformed}\""));
            } else if key == "style" {
                let transformed =
                    template_code(code, ctx.outputs).replace('"', "&quot;");
                normal.push(format!("[ngStyle]=\"{transformed}\""));
            } else {
                let transformed =
                    template_code(code, ctx.outputs).replace('"', "&quot;");
                normal.push(format!("[attr.{key}]=\"{transformed}\""));
            }
        }
    }
    attrs.extend(normal);
    attrs.extend(events);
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


fn is_inline_tag(tag: &str) -> bool {
    matches!(
        tag,
        "a" | "span" | "label" | "button" | "input" | "img" | "ng-content" | "ng-container"
            | "em" | "strong" | "small" | "b" | "i"
    )
}

fn is_void_tag(tag: &str) -> bool {
    matches!(
        tag,
        "area" | "base" | "br" | "col" | "embed" | "hr" | "img" | "input" | "link"
            | "meta" | "param" | "source" | "track" | "wbr"
    )
}

enum InlineChild<'a> {
    Node(&'a Value),
    If {
        cond: String,
        children: Vec<&'a Value>,
    },
}

struct InlineItem<'a> {
    child: InlineChild<'a>,
    space_before: bool,
}

fn children_as_item_children(alt: &Value) -> Vec<&Value> {
    if properties(alt).and_then(|p| p.get("_text")).is_some()
        || binding_code(alt, "_text").is_some()
    {
        vec![alt]
    } else {
        node_children(alt).iter().collect()
    }
}

fn inline_items_from_children<'a>(children: &'a [Value], ctx: &Ctx) -> Vec<InlineItem<'a>> {
    let refs: Vec<&'a Value> = children.iter().collect();
    inline_items_from_refs(&refs, ctx)
}

fn inline_items_from_refs<'a>(children: &[&'a Value], ctx: &Ctx) -> Vec<InlineItem<'a>> {
    let mut items = Vec::new();
    for &child in children {
        let space_before = !items.is_empty();
        if node_name(child) == "Show" {
            let when = template_code(binding_code(child, "when").unwrap_or(""), ctx.outputs);
            let show_children: Vec<&'a Value> = node_children(child).iter().collect();
            items.push(InlineItem {
                child: InlineChild::If {
                    cond: when.clone(),
                    children: show_children,
                },
                space_before,
            });
            if let Some(alt) = child.get("meta").and_then(|m| m.get("else")) {
                items.push(InlineItem {
                    child: InlineChild::If {
                        cond: format!("!({when})"),
                        children: children_as_item_children(alt),
                    },
                    space_before: false,
                });
            }
        } else {
            items.push(InlineItem {
                child: InlineChild::Node(child),
                space_before,
            });
        }
    }
    items
}

fn text_content(children: &[Value], ctx: &Ctx) -> Option<String> {
    let refs: Vec<&Value> = children.iter().collect();
    text_content_refs(&refs, ctx)
}

fn text_content_refs(children: &[&Value], ctx: &Ctx) -> Option<String> {
    if children.is_empty() {
        return None;
    }
    let mut parts = Vec::new();
    for child in children {
        if let Some(text) = render_text_node(child) {
            parts.push(text);
        } else {
            let code = binding_code(child, "_text")?;
            let trimmed = code.trim();
            if trimmed.is_empty() {
                return None;
            }
            if trimmed == "props.children" {
                parts.push("<ng-content></ng-content>".to_string());
            } else {
                parts.push(format!("{{{{{}}}}}", template_code(trimmed, ctx.outputs)));
            }
        }
    }
    Some(parts.join(" "))
}

fn flat_ng_wrapper(attr: &str, content: &str) -> String {
    format!("<ng-container {attr}>{content}</ng-container>")
}

fn flat_node(node: &Value, ctx: &Ctx) -> String {
    if let Some(text) = render_text_node(node) {
        return text;
    }
    if let Some(code) = binding_code(node, "_text") {
        let trimmed = code.trim();
        if trimmed == "props.children" {
            return "<ng-content></ng-content>".to_string();
        }
        return format!("{{{{{}}}}}", template_code(trimmed, ctx.outputs));
    }
    let name = node_name(node);
    if name == "Fragment" {
        return node_children(node)
            .iter()
            .map(|c| flat_node(c, ctx))
            .collect::<Vec<_>>()
            .join("");
    }
    if name == "Show" {
        let when = template_code(binding_code(node, "when").unwrap_or(""), ctx.outputs);
        let content = text_content(node_children(node), ctx)
            .unwrap_or_else(|| node_children(node).iter().map(|c| flat_node(c, ctx)).collect::<Vec<_>>().join(""));
        let mut out = flat_ng_wrapper(&format!("*ngIf=\"{when}\""), &content);
        if let Some(alt) = node.get("meta").and_then(|m| m.get("else")) {
            let alt_children = children_as_item_children(alt);
            let alt_content = text_content_refs(&alt_children, ctx)
                .unwrap_or_else(|| alt_children.iter().map(|c| flat_node(c, ctx)).collect::<Vec<_>>().join(""));
            out.push_str(&flat_ng_wrapper(&format!("*ngIf=\"!({when})\""), &alt_content));
        }
        return out;
    }
    if name == "For" {
        let spec = for_spec(node, ctx);
        let content = text_content(node_children(node), ctx)
            .unwrap_or_else(|| node_children(node).iter().map(|c| flat_node(c, ctx)).collect::<Vec<_>>().join(""));
        return flat_ng_wrapper(&format!("*ngFor=\"{spec}\""), &content);
    }
    if name == "Slot" {
        let slot_name = properties(node)
            .and_then(|p| p.get("name"))
            .and_then(Value::as_str);
        let select = slot_name.map(|n| format!(" select=\"[{n}]\"")).unwrap_or_default();
        let children = node_children(node);
        let body = children.iter().map(|c| flat_node(c, ctx)).collect::<Vec<_>>().join("");
        return format!("<ng-content{select}>{body}</ng-content>");
    }
    let attrs = render_attrs(node, ctx);
    let attr_join = if attrs.is_empty() {
        String::new()
    } else {
        format!(" {}", attrs.join(" "))
    };
    let children = node_children(node);
    if children.is_empty() {
        if is_void_tag(name) {
            return format!("<{name}{attr_join} />");
        }
        return format!("<{name}{attr_join}></{name}>");
    }
    if let Some(content) = text_content(children, ctx) {
        return format!("<{name}{attr_join}>{content}</{name}>");
    }
    let inner = children.iter().map(|c| flat_node(c, ctx)).collect::<Vec<_>>().join("");
    format!("<{name}{attr_join}>{inner}</{name}>")
}

fn render_inline_child(item: &InlineItem, ctx: &Ctx, indent: usize) -> Vec<String> {
    match &item.child {
        InlineChild::Node(node) => render_node(node, ctx, indent),
        InlineChild::If { cond, children } => {
            let attr = format!("*ngIf=\"{cond}\"");
            if let Some(content) = text_content_refs(children, ctx) {
                return vec![format!("{}{}", " ".repeat(indent), flat_ng_wrapper(&attr, &content))];
            }
            let inner_items = inline_items_from_refs(children, ctx);
            render_broken_parts("ng-container", &attr, &inner_items, ctx, indent)
        }
    }
}

fn render_broken_parts(
    tag: &str,
    attr: &str,
    items: &[InlineItem],
    ctx: &Ctx,
    indent: usize,
) -> Vec<String> {
    let attrs = if attr.is_empty() {
        Vec::new()
    } else {
        vec![attr.to_string()]
    };
    render_broken_parts_attrs(tag, &attrs, items, ctx, indent)
}

fn render_broken_parts_attrs(
    tag: &str,
    attrs: &[String],
    items: &[InlineItem],
    ctx: &Ctx,
    indent: usize,
) -> Vec<String> {
    let prec = " ".repeat(indent);
    let open_tag = format!("<{tag}");
    let mut lines: Vec<String> = Vec::new();
    if is_void_tag(tag) {
        if attrs.is_empty() {
            lines.push(format!("{prec}{open_tag} />"));
        } else {
            let cand = format!("{open_tag} {}", attrs.join(" "));
            if indent + cand.len() + 3 <= 80 {
                lines.push(format!("{prec}{cand} />"));
            } else if indent + cand.len() <= 80 && attrs.len() == 1 {
                lines.push(format!("{prec}{cand}"));
                lines.push(format!("{prec}/>"));
            } else {
                lines.push(format!("{prec}{open_tag}"));
                for attr in attrs {
                    lines.push(format!("{}{}", " ".repeat(indent + 2), attr));
                }
                lines.push(format!("{prec}/>"));
            }
        }
        return lines;
    }
    if attrs.is_empty() {
        lines.push(format!("{prec}{open_tag}"));
    } else {
        let cand = format!("{open_tag} {}", attrs.join(" "));
        if indent + cand.len() <= 80 {
            lines.push(format!("{prec}{cand}"));
        } else {
            lines.push(format!("{prec}{open_tag}"));
            for attr in attrs {
                lines.push(format!("{}{}", " ".repeat(indent + 2), attr));
            }
        }
    }
    let child_indent = indent + 2;
    let child_prec = " ".repeat(child_indent);
    let mut first = true;
    for item in items {
        let child_lines = render_inline_child(item, ctx, child_indent);
        if child_lines.is_empty() {
            continue;
        }
        if first {
            let content = child_lines[0].trim_start();
            lines.push(format!("{child_prec}>{content}"));
            for line in child_lines.into_iter().skip(1) {
                lines.push(line);
            }
            first = false;
        } else if item.space_before {
            lines.extend(child_lines);
        } else {
            let mut child_iter = child_lines.into_iter();
            let first_line = child_iter.next().unwrap();
            if let Some(last) = lines.last_mut() {
                let trimmed = last.trim();
                if last.ends_with('>') && trimmed != ">" {
                    last.pop();
                    lines.push(format!("{child_prec}>{}", first_line.trim_start()));
                } else {
                    last.push_str(first_line.trim_start());
                }
            } else {
                lines.push(first_line);
            }
            for line in child_iter {
                lines.push(line);
            }
        }
    }
    if lines.is_empty() {
        lines.push(format!("{prec}{open_tag}"));
    }
    if let Some(last) = lines.last_mut() {
        last.push_str(&format!("</{tag}"));
    }
    lines.push(format!("{prec}>"));
    lines
}

fn render_if_wrapper(cond: &str, children: &[Value], ctx: &Ctx, indent: usize) -> Vec<String> {
    let refs: Vec<&Value> = children.iter().collect();
    render_if_wrapper_refs(cond, &refs, ctx, indent)
}

fn render_if_wrapper_refs(cond: &str, children: &[&Value], ctx: &Ctx, indent: usize) -> Vec<String> {
    let attr = format!("*ngIf=\"{cond}\"");
    if let Some(content) = text_content_refs(children, ctx) {
        return vec![format!("{}{}", " ".repeat(indent), flat_ng_wrapper(&attr, &content))];
    }
    let items = inline_items_from_refs(children, ctx);
    render_broken_parts("ng-container", &attr, &items, ctx, indent)
}

fn render_for_wrapper(node: &Value, ctx: &Ctx, indent: usize) -> Vec<String> {
    let attr = format!("*ngFor=\"{}\"", for_spec(node, ctx));
    let children = node_children(node);
    if let Some(content) = text_content(children, ctx) {
        return vec![format!("{}{}", " ".repeat(indent), flat_ng_wrapper(&attr, &content))];
    }
    let items = inline_items_from_children(children, ctx);
    render_broken_parts("ng-container", &attr, &items, ctx, indent)
}

fn inline_piece_flat(node: &Value, ctx: &Ctx) -> Option<String> {
    if let Some(code) = binding_code(node, "_text") {
        let trimmed = code.trim();
        if trimmed == "props.children" {
            return Some("<ng-content></ng-content>".to_string());
        }
        if !trimmed.is_empty() {
            return Some(format!("{{{{{}}}}}", template_code(trimmed, ctx.outputs)));
        }
    }
    let name = node_name(node);
    if name == "Slot" {
        return Some(flat_node(node, ctx));
    }
    if name == "Show" || name == "For" || name == "Fragment" {
        return None;
    }
    if binding_code(node, "css").is_some() || is_inline_tag(name) {
        return Some(flat_node(node, ctx));
    }
    if node_children(node).is_empty() && properties(node).and_then(|p| p.get("_text")).is_none() {
        return Some(flat_node(node, ctx));
    }
    None
}

fn render_broken_inline_node(node: &Value, ctx: &Ctx, indent: usize) -> Vec<String> {
    let attrs = render_attrs(node, ctx);
    let items = inline_items_from_children(node_children(node), ctx);
    render_broken_parts_attrs(node_name(node), &attrs, &items, ctx, indent)
}

fn render_dom_element(node: &Value, ctx: &Ctx, indent: usize) -> Vec<String> {
    let prec = " ".repeat(indent);
    let name = node_name(node);
    let attrs = render_attrs(node, ctx);
    let attr_join = if attrs.is_empty() {
        String::new()
    } else {
        format!(" {}", attrs.join(" "))
    };
    let children = node_children(node);
    if text_content(children, ctx).is_some() {
        return vec![format!("{prec}{}", flat_node(node, ctx))];
    }
    if children.is_empty() {
        if is_void_tag(name) {
            return vec![format!("{prec}<{name}{attr_join} />")];
        }
        return vec![format!("{prec}<{name}{attr_join}></{name}>")];
    }
    let flat = flat_node(node, ctx);
    if is_inline_tag(name) {
        if indent + flat.len() <= 80 {
            return vec![format!("{prec}{flat}")];
        }
        return render_broken_inline_node(node, ctx, indent);
    }
    if children.len() == 1 {
        let child = &children[0];
        let child_name = node_name(child);
        let child_is_text =
            render_text_node(child).is_some() || binding_code(child, "_text").is_some();
        let child_has_interpolation = flat_node(child, ctx).contains("{{");
        if child_name != "Show"
            && child_name != "For"
            && indent + flat.len() < 80
            && (child_is_text || !child_has_interpolation)
        {
            return vec![format!("{prec}{flat}")];
        }
        let mut lines = vec![format!("{prec}<{name}{attr_join}>")];
        lines.extend(render_node(child, ctx, indent + 2));
        lines.push(format!("{prec}</{name}>"));
        return lines;
    }
    let pieces: Vec<Option<String>> = children.iter().map(|c| inline_piece_flat(c, ctx)).collect();
    if pieces.iter().all(Option::is_some) {
        let joined = pieces
            .into_iter()
            .map(Option::unwrap)
            .collect::<Vec<_>>()
            .join(" ");
        if indent + 2 + joined.len() <= 80 {
            return vec![
                format!("{prec}<{name}{attr_join}>"),
                format!("{}{}", " ".repeat(indent + 2), joined),
                format!("{prec}</{name}>"),
            ];
        }
    }
    let mut lines = vec![format!("{prec}<{name}{attr_join}>")];
    for child in children {
        lines.extend(render_node(child, ctx, indent + 2));
    }
    lines.push(format!("{prec}</{name}>"));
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
    if name == "Fragment" {
        let mut lines = Vec::new();
        for child in node_children(node) {
            lines.extend(render_node(child, ctx, indent));
        }
        return lines;
    }
    if name == "Show" {
        let when = template_code(binding_code(node, "when").unwrap_or(""), ctx.outputs);
        let mut lines = render_if_wrapper(&when, node_children(node), ctx, indent);
        if let Some(alt) = node.get("meta").and_then(|m| m.get("else")) {
            let alt_children = children_as_item_children(alt);
            lines.extend(render_if_wrapper_refs(&format!("!({when})"), &alt_children, ctx, indent));
        }
        return lines;
    }
    if name == "For" {
        return render_for_wrapper(node, ctx, indent);
    }
    if name == "Slot" {
        return vec![format!("{prec}{}", flat_node(node, ctx))];
    }
    if is_inline_tag(name) {
        let flat = flat_node(node, ctx);
        if indent + flat.len() <= 80 {
            return vec![format!("{prec}{flat}")];
        }
        return render_broken_inline_node(node, ctx, indent);
    }
    render_dom_element(node, ctx, indent)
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


fn transform_hook_lines(code: &str, base: usize, ref_names: &[String]) -> Vec<String> {
    let normalized = class_code(code, ref_names);
    let mut out = Vec::new();
    let mut depth = 0usize;
    for raw in normalized.lines() {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            continue;
        }
        if trimmed.starts_with('}') && depth > 0 {
            depth -= 1;
        }
        let mut transformed = trimmed.to_string();
        if !transformed.ends_with(';')
            && !transformed.ends_with('{')
            && !transformed.ends_with('}')
        {
            transformed.push(';');
        }
        out.push(format!(
            "{}{}",
            " ".repeat(base + depth * 2),
            transformed
        ));
        if transformed.ends_with('{') {
            depth += 1;
        }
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
    let ref_names: Vec<String> = ref_stubs(component).into_iter().map(|(name, _)| name).collect();
    let mut methods = Vec::new();
    let on_mount = hook_entries(component, "onMount");
    if !on_mount.is_empty() {
        let mut lines = vec!["  ngOnInit() {".to_string()];
        lines.push("    if (typeof window !== \"undefined\") {".to_string());
        for hook in on_mount {
            let code = hook.get("code").and_then(Value::as_str).unwrap_or("");
            lines.extend(transform_hook_lines(code, 6, &ref_names));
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
            lines.extend(transform_hook_lines(code, 4, &ref_names));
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
            lines.extend(transform_hook_lines(code, 6, &ref_names));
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
    let mut comp = component.clone();
    let css_blocks = RefCell::new(Vec::new());
    if let Some(children) = comp.get_mut("children").and_then(Value::as_array_mut) {
        for child in children {
            collect_css_node(child, &css_blocks);
        }
    }
    let component = &comp;
    let typed = options.types && options.modern;
    let (inputs, outputs) = collect_props(component);
    let mut ctx = Ctx {
        outputs: &outputs,
        trackby_methods: Vec::new(),
        trackby_map: HashMap::new(),
        css_blocks,
        modern: options.modern,
    };
    if let Some(children) = component.get("children").and_then(Value::as_array) {
        for child in children {
            collect_trackby(child, &mut ctx);
        }
    }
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
        format!("` {} `", template_body.trim())
    } else {
        format!("`\n{template_body}\n  `")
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
    if options.modern {
        out.push_str("import { CommonModule } from \"@angular/common\";\n\n");
    } else {
        out.push_str("import { NgModule } from \"@angular/core\";\n");
        out.push_str("import { CommonModule } from \"@angular/common\";\n\n");
    }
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
    if options.modern {
        out.push_str("  standalone: true,\n");
        out.push_str("  imports: [CommonModule],\n");
    }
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
    if let Some(style) = super::css::component_style(component) {
        let escaped = super::css::escape_template_literal(&style);
        for line in escaped.lines() {
            out.push_str("      ");
            out.push_str(line);
            out.push('\n');
        }
    }
    out.push_str("    `,\n");
    out.push_str("  ],\n");
    out.push_str("})\n");
    let mut groups: Vec<Vec<String>> = Vec::new();
    let mut fields: Vec<String> = Vec::new();
    if let Some(get) = component
        .get("context")
        .and_then(|c| c.get("get"))
        .and_then(Value::as_object)
        && !get.is_empty()
    {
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
        fields.push(format!("  constructor({params}) {{}}"));
    }
    for input in &inputs {
        let declared = super::types::declared_prop_type(component, input);
        if default_map.contains_key(input) {
            let annotation = if typed {
                match &declared {
                    Some((ty, _)) => format!(": {ty}"),
                    None => ": any".to_string(),
                }
            } else {
                String::new()
            };
            fields.push(format!(
                "  @Input() {input}{annotation} = defaultProps[\"{input}\"];"
            ));
        } else if typed {
            match declared {
                Some((ty, true)) => fields.push(format!("  @Input() {input}?: {ty};")),
                Some((ty, false)) => fields.push(format!("  @Input() {input}!: {ty};")),
                None => fields.push(format!("  @Input() {input}!: any;")),
            }
        } else {
            fields.push(format!("  @Input() {input};"));
        }
    }
    for output in &outputs {
        fields.push(format!("  @Output() {output} = new EventEmitter<any>();"));
    }
    for (name, argument) in ref_stubs(component) {
        fields.push(format!(
            "  {name}: any = {{ current: {} }};",
            normalize_quotes(&argument)
        ));
    }
    if !fields.is_empty() {
        groups.push(fields);
    }
    let state = state_lines(component);
    if !state.is_empty() {
        groups.push(state);
    }
    if !ctx.trackby_methods.is_empty() {
        groups.push(ctx.trackby_methods.clone());
    }
    for method in hook_methods(component) {
        groups.push(method);
    }
    if groups.is_empty() {
        out.push_str(&format!("export default class {name} {{}}\n\n"));
    } else {
        out.push_str(&format!("export default class {name} {{\n"));
        for (idx, group) in groups.into_iter().enumerate() {
            if idx > 0 {
                out.push('\n');
            }
            for member in group {
                out.push_str(&member);
                out.push('\n');
            }
        }
        out.push_str("}\n\n");
    }
    if !options.modern {
        out.push_str("@NgModule({\n");
        out.push_str(&format!("  declarations: [{name}],\n"));
        out.push_str("  imports: [CommonModule],\n");
        out.push_str(&format!("  exports: [{name}],\n"));
        out.push_str("})\n");
        out.push_str(&format!("export class {name}Module {{}}\n"));
    }
    Ok(out)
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
    fn use_ref_and_forward_ref_emit_safe_no_op() {
        let component = crate::build(USE_REF).expect("valid component");
        let out = generate(&component, "ref.lite.tsx", super::super::Options::MODERN).unwrap();
        assert!(out.contains("inputRef: any = { current: null };"), "{out}");
        assert!(out.contains("this.inputRef.current?.focus();"), "{out}");
        assert!(!out.contains("[attr.ref]"), "{out}");
        assert!(!out.contains("data-ref"), "{out}");

        let component = crate::build(FORWARD_REF).expect("valid component");
        let out = generate(&component, "forward.lite.tsx", super::super::Options::MODERN).unwrap();
        assert!(out.contains("ref: any = { current: null };"), "{out}");
        assert!(!out.contains("[attr.ref]"), "{out}");
        assert!(!out.contains("data-ref"), "{out}");
    }

    #[test]
    fn use_style_escapes_template_literal_specials() {
        let component = crate::build(
            r#"import { useStyle } from '@builder.io/mitosis';
export default function EscapedBox() {
    useStyle('button { content: "`${x}`"; }');
    return <button type="button">Button</button>;
}"#,
        )
        .expect("valid component");
        let out = generate(&component, "escaped.lite.tsx", super::super::Options::MODERN).unwrap();
        assert!(out.contains("content: \"\\`\\${x}\\`\";"), "{out}");
    }

    #[test]
    fn use_style_escapes_backslash_alongside_template_specials() {
        let component = crate::build(
            r#"import { useStyle } from '@builder.io/mitosis';
export default function EscapedBox() {
    useStyle('button { content: "`${x}`\\2192"; }');
    return <button type="button">Button</button>;
}"#,
        )
        .expect("valid component");
        let out = generate(&component, "escaped.lite.tsx", super::super::Options::MODERN).unwrap();
        assert!(out.contains("content: \"\\`\\${x}\\`\\\\2192\";"), "{out}");
    }

    const FRAGMENT_KEYED_FIXTURE: &str =
        include_str!("../../../../testdata/challenges/fragment-keyed.lite.tsx");

    #[test]
    fn fragment_keyed_fixture_renders_children_without_fragment_tag() {
        let component = crate::build(FRAGMENT_KEYED_FIXTURE).expect("valid component");
        for options in [super::super::Options::COMPAT, super::super::Options::MODERN] {
            let out = generate(&component, "testdata/challenges/fragment-keyed.lite.tsx", options)
                .unwrap();
            assert!(!out.contains("<Fragment"), "literal Fragment tag emitted:\n{out}");
            assert!(out.contains("<span>{{option}}</span>"), "{out}");
            assert!(out.contains("return `key-${option}`;"), "fragment key lost:\n{out}");
        }
    }

    #[test]
    fn inline_fragment_children_render_in_place() {
        let component = crate::build(
            r#"import { Fragment } from '@builder.io/mitosis';
export default function InlineFrag(props) {
    return <p><Fragment><span>{props.a}</span><b>{props.b}</b></Fragment></p>;
}"#,
        )
        .expect("valid component");
        let out = generate(&component, "inline-frag.lite.tsx", super::super::Options::MODERN).unwrap();
        assert!(!out.contains("<Fragment"), "{out}");
        assert!(out.contains("<span>{{a}}</span>"), "{out}");
        assert!(out.contains("<b>{{b}}</b>"), "{out}");
    }
}
