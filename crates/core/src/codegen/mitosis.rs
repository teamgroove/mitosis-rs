//! IR → Mitosis. Compatibility reproduces the original generator.
use serde_json::{Map, Value};

pub fn generate(
    component: &Value,
    _path: &str,
    options: super::Options,
) -> Result<String, String> {
    Ok(generate_impl(component, options))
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

fn properties(node: &Value) -> Option<&Map<String, Value>> {
    node.get("properties").and_then(Value::as_object)
}

fn bindings(node: &Value) -> Option<&Map<String, Value>> {
    node.get("bindings").and_then(Value::as_object)
}

fn binding_code<'a>(node: &'a Value, key: &str) -> Option<&'a str> {
    bindings(node)?.get(key)?.get("code")?.as_str()
}

fn prop_string(node: &Value, key: &str) -> Option<String> {
    let value = properties(node)?.get(key)?;
    match value {
        Value::String(s) => Some(s.clone()),
        other => Some(other.to_string()),
    }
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

fn is_event_key(key: &str) -> bool {
    key.starts_with("on") && key.chars().nth(2).is_some_and(|c| c.is_ascii_uppercase())
}

fn has_assignment(code: &str) -> bool {
    let chars: Vec<char> = code.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '=' {
            let prev = if i > 0 { chars[i - 1] } else { ' ' };
            let next = chars.get(i + 1).copied().unwrap_or(' ');
            if !matches!(prev, '=' | '!' | '<' | '>') && next != '=' && next != '>' {
                return true;
            }
        }
        i += 1;
    }
    false
}

fn is_text_node(node: &Value) -> bool {
    properties(node).is_some_and(|p| p.contains_key("_text"))
        || bindings(node).is_some_and(|b| b.contains_key("_text"))
}

fn render_text_node(node: &Value) -> String {
    if let Some(text) = prop_string(node, "_text") {
        return text.trim().to_string();
    }
    if let Some(code) = binding_code(node, "_text") {
        return format!("{{{}}}", convert_quotes(code.trim()));
    }
    String::new()
}

fn is_static_text_node(node: &Value) -> bool {
    properties(node).is_some_and(|p| p.contains_key("_text"))
}

fn walk_uses(node: &Value, core: &mut Vec<String>, custom: &mut Vec<String>) {
    let name = node_name(node);
    match name {
        "Show" | "For" => {
            if !core.iter().any(|x| x == name) {
                core.push(name.to_string());
            }
        }
        _ => {
            // A member tag (`Context.Provider`) is not a component import: it
            // stays a member expression in the emitted JSX.
            if !name.contains('.')
                && name
                    .chars()
                    .next()
                    .is_some_and(|c| c.is_ascii_uppercase())
                && !custom.iter().any(|x| x == name)
            {
                custom.push(name.to_string());
            }
        }
    }
    for child in node_children(node) {
        walk_uses(child, core, custom);
    }
    if let Some(else_node) = node.get("meta").and_then(|m| m.get("else"))
        && else_node.is_object()
    {
        walk_uses(else_node, core, custom);
    }
}

fn render_user_imports(component: &Value, modern: bool) -> Vec<String> {
    let mut lines = Vec::new();
    let Some(imports) = component.get("imports").and_then(Value::as_array) else {
        return lines;
    };
    for import in imports {
        if let Some(line) = super::render_extra_import(import, "mitosis", modern) {
            lines.push(line);
            continue;
        }
        let raw_path = import.get("path").and_then(Value::as_str).unwrap_or("");
        let path = super::rewrite_import_path(raw_path, "mitosis", modern);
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

fn render_state(state: &Map<String, Value>) -> String {
    let mut entries: Vec<(u8, String, String)> = Vec::new();
    for (key, val) in state {
        let code = val
            .get("code")
            .and_then(Value::as_str)
            .unwrap_or("undefined")
            .trim();
        let converted = convert_quotes(code);
        let kind = val.get("type").and_then(Value::as_str).unwrap_or("property");
        let (rank, piece) = match kind {
            "getter" => (1, normalize_function_piece(&converted)),
            "method" | "setter" => (2, normalize_function_piece(&converted)),
            "function" => (3, format!("{key}: {converted}")),
            _ => (0, format!("{key}: {converted}")),
        };
        entries.push((rank, key.clone(), piece));
    }
    if entries.is_empty() {
        return "{}".to_string();
    }
    entries.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.cmp(&b.1)));
    let multiline = entries.iter().any(|(r, _, _)| *r > 0);
    if !multiline {
        let joined = entries
            .into_iter()
            .map(|(_, _, p)| p)
            .collect::<Vec<_>>()
            .join(", ");
        return format!("{{ {joined} }}");
    }
    let mut out = String::from("{\n");
    for (_, _, piece) in entries {
        for (idx, line) in piece.lines().enumerate() {
            if idx == 0 {
                out.push_str("    ");
                out.push_str(line);
            } else {
                out.push('\n');
                out.push_str("    ");
                out.push_str(line);
            }
        }
        out.push_str(",\n");
    }
    out.push_str("  }");
    out
}

fn normalize_function_piece(code: &str) -> String {
    let lines: Vec<&str> = code.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
    if lines.len() <= 1 {
        return lines.first().copied().unwrap_or("").to_string();
    }
    let mut out = String::new();
    for (idx, line) in lines.iter().enumerate() {
        if idx > 0 {
            out.push('\n');
        }
        if idx == 0 || *line == "}" {
            out.push_str(line);
        } else {
            out.push_str("  ");
            out.push_str(line);
        }
    }
    out
}

fn hook_lines(code: &str, indent: usize) -> Vec<String> {
    let prefix = " ".repeat(indent);
    let mut lines = Vec::new();
    for raw in code.lines() {
        let line = raw.trim();
        if line.is_empty() {
            continue;
        }
        let converted = convert_quotes(line);
        let converted = if converted.ends_with(';')
            || converted.ends_with('{')
            || converted.ends_with('}')
        {
            converted
        } else {
            format!("{converted};")
        };
        lines.push(format!("{prefix}{converted}"));
    }
    lines
}

fn render_hooks(component: &Value) -> Option<String> {
    let hooks = component.get("hooks")?;
    let mut blocks: Vec<String> = Vec::new();
    if let Some(on_mount) = hooks.get("onMount").and_then(Value::as_array) {
        for hook in on_mount {
            let Some(code) = hook.get("code").and_then(Value::as_str) else {
                continue;
            };
            if code.trim().is_empty() {
                continue;
            }
            let mut block = String::from("  onMount(() => {\n");
            block.push_str(&hook_lines(code, 4).join("\n"));
            block.push_str("\n  });");
            blocks.push(block);
        }
    }
    if let Some(unmount) = hooks.get("onUnMount").and_then(Value::as_object)
        && let Some(code) = unmount.get("code").and_then(Value::as_str)
        && !code.trim().is_empty()
    {
        let mut block = String::from("  onUnMount(() => {\n");
        block.push_str(&hook_lines(code, 4).join("\n"));
        block.push_str("\n  });");
        blocks.push(block);
    }
    if blocks.is_empty() {
        None
    } else {
        Some(blocks.join("\n\n"))
    }
}

fn is_void_tag(name: &str) -> bool {
    matches!(
        name,
        "area" | "base" | "br" | "col" | "embed" | "hr" | "img" | "input" | "link"
            | "meta" | "param" | "source" | "track" | "wbr"
    )
}

fn render_css_attr(code: &str, attr_indent: usize) -> String {
    let converted = convert_quotes(code.trim());
    let inner = converted
        .strip_prefix('{')
        .and_then(|s| s.strip_suffix('}'))
        .unwrap_or(&converted);
    let mut entries = Vec::new();
    let mut cur = String::new();
    let mut depth = 0i32;
    let mut quote: Option<char> = None;
    let chars: Vec<char> = inner.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if let Some(q) = quote {
            cur.push(c);
            if c == '\\' && i + 1 < chars.len() {
                cur.push(chars[i + 1]);
                i += 2;
                continue;
            }
            if c == q {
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
            ',' | '\n' if depth == 0 => {
                if !cur.trim().is_empty() {
                    entries.push(cur.trim().to_string());
                }
                cur.clear();
            }
            _ => cur.push(c),
        }
        i += 1;
    }
    if !cur.trim().is_empty() {
        entries.push(cur.trim().to_string());
    }
    let mut out = String::from("css={{\n");
    for entry in entries {
        out.push_str(&" ".repeat(attr_indent + 2));
        out.push_str(entry.trim_end_matches(','));
        out.push_str(",\n");
    }
    out.push_str(&" ".repeat(attr_indent));
    out.push_str("}}");
    out
}

fn event_attr(key: &str, binding: &Value) -> Option<String> {
    let code = binding.get("code")?.as_str()?.trim();
    if code.is_empty() {
        return None;
    }
    let code = convert_quotes(code);
    let body = if has_assignment(&code) {
        format!("({code})")
    } else {
        code
    };
    let arg = binding
        .get("arguments")
        .and_then(Value::as_array)
        .and_then(|a| a.first())
        .and_then(Value::as_str)
        .unwrap_or("event");
    Some(format!("{key}={{({arg}) => {body}}}"))
}

enum Attr {
    Line(String),
    Css(String),
}

fn render_element(node: &Value, indent: usize, allow_self_close: bool) -> String {
    let name = node_name(node);
    let children = node_children(node);
    if name == "Fragment" {
        return render_fragment(node, indent, allow_self_close);
    }
    let custom_empty = name
        .chars()
        .next()
        .is_some_and(|c| c.is_ascii_uppercase());
    let self_close = children.is_empty() && (allow_self_close || is_void_tag(name) || custom_empty);
    let mut attrs: Vec<Attr> = Vec::new();
    if let Some(props) = properties(node) {
        for (key, value) in props {
            if key == "_text" {
                continue;
            }
            let value = match value {
                Value::String(s) => s.clone(),
                other => other.to_string(),
            };
            attrs.push(Attr::Line(format!("{key}=\"{value}\"")));
        }
    }
    if let Some(binds) = bindings(node) {
        let mut events: Vec<String> = Vec::new();
        for (key, binding) in binds {
            if key == "_text" {
                continue;
            }
            if key == "css" {
                if let Some(code) = binding.get("code").and_then(Value::as_str) {
                    attrs.push(Attr::Css(render_css_attr(code, indent + 2)));
                }
                continue;
            }
            if is_event_key(key) {
                if let Some(attr) = event_attr(key, binding) {
                    events.push(attr);
                }
                continue;
            }
            let Some(code) = binding.get("code").and_then(Value::as_str) else {
                continue;
            };
            if code.trim().is_empty() {
                continue;
            }
            attrs.push(Attr::Line(format!(
                "{key}={{{}}}",
                convert_quotes(code.trim())
            )));
        }
        for attr in events {
            attrs.push(Attr::Line(attr));
        }
    }
    let has_css = attrs.iter().any(|a| matches!(a, Attr::Css(_)));
    let attrs_inline: Vec<String> = attrs
        .iter()
        .filter_map(|a| match a {
            Attr::Line(s) => Some(s.clone()),
            Attr::Css(_) => None,
        })
        .collect();
    let closing = if self_close { " />" } else { ">" };
    let open_single = if attrs_inline.is_empty() {
        format!("<{name}{closing}")
    } else {
        format!("<{name} {}{closing}", attrs_inline.join(" "))
    };
    let fits_open = !has_css && indent + open_single.chars().count() <= 80;

    if self_close {
        if fits_open {
            return format!("{}{}", " ".repeat(indent), open_single);
        }
        let mut lines = vec![format!("{}<{name}", " ".repeat(indent))];
        for attr in &attrs {
            match attr {
                Attr::Line(s) => lines.push(format!("{}{}", " ".repeat(indent + 2), s)),
                Attr::Css(s) => lines.push(format!("{}{}", " ".repeat(indent + 2), s)),
            }
        }
        lines.push(format!("{}/>", " ".repeat(indent)));
        return lines.join("\n");
    }

    if children.len() == 1 && is_text_node(&children[0]) && fits_open {
        let child = render_text_node(&children[0]);
        let inline = format!(
            "{}{}{}{}</{}>",
            " ".repeat(indent),
            open_single,
            child,
            "",
            name
        );
        if indent + open_single.chars().count() + child.chars().count() + name.len() + 3 <= 80 {
            return inline;
        }
    }

    let open_block = if fits_open {
        format!("{}{}", " ".repeat(indent), open_single)
    } else {
        let mut lines = vec![format!("{}<{name}", " ".repeat(indent))];
        for attr in &attrs {
            match attr {
                Attr::Line(s) => lines.push(format!("{}{}", " ".repeat(indent + 2), s)),
                Attr::Css(s) => lines.push(format!("{}{}", " ".repeat(indent + 2), s)),
            }
        }
        lines.push(format!("{}>", " ".repeat(indent)));
        lines.join("\n")
    };
    let child_block = render_multiline_children(children, indent + 2);
    let close_line = format!("{}</{}>", " ".repeat(indent), name);
    if child_block.is_empty() {
        format!("{open_block}\n{close_line}")
    } else {
        format!("{open_block}\n{child_block}\n{close_line}")
    }
}

fn render_fragment(node: &Value, indent: usize, allow_self_close: bool) -> String {
    let children = node_children(node);
    if children.len() == 1 && !is_text_node(&children[0]) {
        let mut child = children[0].clone();
        let has_own_key = bindings(&child).is_some_and(|b| b.contains_key("key"))
            || properties(&child).is_some_and(|p| p.contains_key("key"));
        if !has_own_key
            && let Some(key_binding) = bindings(node).and_then(|b| b.get("key")).cloned()
            && let Some(obj) = child.as_object_mut()
        {
            let binds = obj
                .entry("bindings".to_string())
                .or_insert_with(|| Value::Object(serde_json::Map::new()));
            if let Some(binds) = binds.as_object_mut() {
                binds.insert("key".to_string(), key_binding);
            }
        }
        return render_element(&child, indent, allow_self_close);
    }
    render_multiline_children(children, indent)
}

fn render_multiline_children(children: &[Value], child_indent: usize) -> String {
    let mut lines: Vec<String> = Vec::new();
    let mut segment = String::new();
    let mut last_expr = false;
    let flush = |lines: &mut Vec<String>, segment: &mut String| {
        if !segment.is_empty() {
            lines.push(format!("{}{}", " ".repeat(child_indent), segment));
            segment.clear();
        }
    };
    for child in children {
        let name = node_name(child);
        if is_text_node(child) {
            let text = render_text_node(child);
            if is_static_text_node(child) {
                segment.push_str(&text);
                last_expr = false;
            } else {
                if !segment.is_empty() && last_expr {
                    flush(&mut lines, &mut segment);
                }
                segment.push_str(&text);
                last_expr = true;
            }
            continue;
        }
        flush(&mut lines, &mut segment);
        let rendered = match name {
            "Show" => render_show(child, child_indent),
            "For" => render_for(child, child_indent),
            _ => render_element(child, child_indent, false),
        };
        for line in rendered.split('\n') {
            lines.push(line.to_string());
        }
        last_expr = false;
    }
    flush(&mut lines, &mut segment);
    lines.join("\n")
}

fn render_show(node: &Value, indent: usize) -> String {
    let when = binding_code(node, "when").unwrap_or("").trim();
    let when = convert_quotes(when);
    let else_node = node.get("meta").and_then(|m| m.get("else"));
    let else_attr = if let Some(else_node) = else_node.filter(|n| n.is_object()) {
        let inner = if is_text_node(else_node) {
            render_text_node(else_node)
        } else {
            render_element(else_node, 0, false).trim().to_string()
        };
        format!(" else={{<>{inner}</>}}")
    } else {
        String::new()
    };
    let mut lines = Vec::new();
    lines.push(format!(
        "{}<Show when={{{when}}}{else_attr}>",
        " ".repeat(indent)
    ));
    let child_block = render_multiline_children(node_children(node), indent + 2);
    if !child_block.is_empty() {
        lines.push(child_block);
    }
    lines.push(format!("{}</Show>", " ".repeat(indent)));
    lines.join("\n")
}

fn render_for(node: &Value, indent: usize) -> String {
    let each = binding_code(node, "each").unwrap_or("").trim();
    let each = convert_quotes(each);
    let scope = node.get("scope");
    let for_name = scope
        .and_then(|s| s.get("forName"))
        .and_then(Value::as_str)
        .unwrap_or("_");
    let index_name = scope
        .and_then(|s| s.get("indexName"))
        .and_then(Value::as_str)
        .unwrap_or("index");
    let open_single = format!("<For each={{{each}}}>");
    let mut lines: Vec<String> = Vec::new();
    if indent + open_single.chars().count() <= 80 {
        lines.push(format!("{}{}", " ".repeat(indent), open_single));
    } else {
        lines.push(format!("{}<For", " ".repeat(indent)));
        lines.push(format!("{}each={{{each}}}", " ".repeat(indent + 2)));
        lines.push(format!("{}>", " ".repeat(indent)));
    }
    let callback_indent = indent + 2;
    let children = node_children(node);
    if children.len() == 1 {
        let child = &children[0];
        let name = node_name(child);
        let body = if is_text_node(child) {
            format!("{}{}", " ".repeat(indent + 4), render_text_node(child))
        } else {
            match name {
                "Show" => render_show(child, indent + 4),
                "For" => render_for(child, indent + 4),
                _ => render_element(child, indent + 4, false),
            }
        };
        if body.contains('\n') {
            lines.push(format!(
                "{}{{({for_name}, {index_name}) => (",
                " ".repeat(callback_indent)
            ));
            for line in body.split('\n') {
                lines.push(line.to_string());
            }
            lines.push(format!("{})}}", " ".repeat(callback_indent)));
        } else {
            let inline_body = body.trim_start();
            lines.push(format!(
                "{}{{({for_name}, {index_name}) => {inline_body}}}",
                " ".repeat(callback_indent)
            ));
        }
    } else {
        let child_block = render_multiline_children(children, indent + 4);
        lines.push(format!(
            "{}{{({for_name}, {index_name}) => (",
            " ".repeat(callback_indent)
        ));
        if !child_block.is_empty() {
            for line in child_block.split('\n') {
                lines.push(line.to_string());
            }
        }
        lines.push(format!("{})}}", " ".repeat(callback_indent)));
    }
    lines.push(format!("{}</For>", " ".repeat(indent)));
    lines.join("\n")
}

fn render_root(node: &Value, indent: usize) -> String {
    let name = node_name(node);
    if is_text_node(node) {
        return format!("{}{}", " ".repeat(indent), render_text_node(node));
    }
    match name {
        "Show" => render_show(node, indent),
        "For" => render_for(node, indent),
        _ => render_element(node, indent, false),
    }
}

fn generate_impl(component: &Value, options: super::Options) -> String {
    let name = component
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or("MyComponent");
    let children = component
        .get("children")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or(&[]);

    let has_state = component
        .get("state")
        .and_then(Value::as_object)
        .is_some_and(|s| !s.is_empty());
    let mut core_uses = Vec::new();
    let mut custom_uses = Vec::new();
    for child in children {
        walk_uses(child, &mut core_uses, &mut custom_uses);
    }
    let component_style = super::css::component_style(component);
    let context_get = component
        .get("context")
        .and_then(|c| c.get("get"))
        .and_then(Value::as_object);
    // Standard mode is where the missing consumer is fixed; compatibility mode
    // keeps the original's output except for a provider component, whose
    // consumer cannot be dropped without leaving the emitted tag meaningless.
    let from_provider = component.get("fromProvider").and_then(Value::as_bool) == Some(true);
    let has_context_get =
        context_get.is_some_and(|m| !m.is_empty()) && (options.modern || from_provider);
    let mut core_names = Vec::new();
    if has_state {
        core_names.push("useStore".to_string());
    }
    if has_context_get {
        core_names.push("useContext".to_string());
    }
    let refs = super::refs_of(component);
    let forward_ref = super::is_forward_ref(component);
    if !refs.is_empty() {
        core_names.push("useRef".to_string());
    }
    if forward_ref {
        core_names.push("forwardRef".to_string());
    }
    if component_style.is_some() {
        core_names.push("useStyle".to_string());
    }
    core_names.extend(core_uses);

    let mut out = String::new();
    let mut extra_imports: Vec<String> = Vec::new();
    if !custom_uses.is_empty() {
        extra_imports.push(format!(
            "import {{ {} }} from \"@components\";",
            custom_uses.join(", ")
        ));
    }
    extra_imports.extend(render_user_imports(component, options.modern));

    if !core_names.is_empty() {
        out.push_str(&format!(
            "import {{ {} }} from \"../..\";\n",
            core_names.join(", ")
        ));
        if !extra_imports.is_empty() {
            out.push('\n');
        }
    }
    for line in &extra_imports {
        out.push_str(line);
        out.push('\n');
    }
    if !core_names.is_empty() || !extra_imports.is_empty() {
        out.push('\n');
    }

    if forward_ref {
        out.push_str(&format!(
            "export default forwardRef(function {name}(props, ref) {{\n"
        ));
    } else {
        out.push_str(&format!("export default function {name}(props) {{\n"));
    }

    let mut sections: Vec<String> = Vec::new();
    if let Some(css) = &component_style {
        sections.push(format!(
            "  useStyle(`{}`);",
            super::css::escape_template_literal(css)
        ));
    }
    for r in &refs {
        let argument = r.argument.trim();
        let argument = if argument.is_empty() { "null" } else { argument };
        let type_arg = r
            .type_parameter
            .as_deref()
            .map(|t| format!("<{t}>"))
            .unwrap_or_default();
        sections.push(format!(
            "  const {} = useRef{type_arg}({argument});",
            r.name
        ));
    }
    if let Some(state) = component.get("state").and_then(Value::as_object)
        && !state.is_empty()
    {
        sections.push(format!("  const state = useStore({});", render_state(state)));
    }
    if let Some(get) = context_get
        && has_context_get
    {
        // A consumer must survive the passthrough: without this line the
        // emitted Mitosis source uses a variable that is never declared.
        let mut lines = Vec::new();
        for (var, info) in get {
            let name = info
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or("Context");
            lines.push(format!("  const {var} = useContext({});", convert_quotes(name)));
        }
        sections.push(lines.join("\n"));
    }
    if let Some(hooks) = render_hooks(component) {
        sections.push(hooks);
    }
    let return_block = if children.len() == 1 {
        let root = render_root(&children[0], 4);
        if !root.contains('\n') {
            let trimmed = root.trim_start();
            let line_len = 2 + "return ".len() + trimmed.chars().count() + 1;
            if line_len <= 80 {
                format!("  return {trimmed};")
            } else {
                format!("  return (\n    {trimmed}\n  );")
            }
        } else {
            format!("  return (\n{root}\n  );")
        }
    } else if children.is_empty() {
        "  return null;".to_string()
    } else {
        let body = render_multiline_children(children, 4);
        format!("  return (\n    <>\n{body}\n    </>\n  );")
    };
    sections.push(return_block);
    out.push_str(&sections.join("\n\n"));
    if forward_ref {
        out.push_str("\n});\n");
    } else {
        out.push_str("\n}\n");
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn use_style_emits_call_and_import() {
        const USE_STYLE: &str =
            include_str!("../../../../testdata/challenges/use-style-combined.lite.tsx");
        let component = crate::build(USE_STYLE).expect("styled fixture");
        let out = generate(
            &component,
            "use-style-combined.lite.tsx",
            super::super::Options::MODERN,
        )
        .unwrap();
        assert!(out.contains("useStyle"), "{out}");
        assert!(out.contains("useStyle(`"), "{out}");
        assert!(out.contains("border: 1px solid black;"), "{out}");
        assert!(out.contains("padding: \"4px\""), "{out}");
        if let Err(err) = crate::build(&out) {
            panic!("generated mitosis output does not parse: {err}\n{out}");
        }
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
                out.contains("<span key={`key-${option}`}>{option}</span>"),
                "{out}"
            );
            if let Err(err) = crate::build(&out) {
                panic!("generated mitosis output does not parse: {err}\n{out}");
            }
        }
    }
}
