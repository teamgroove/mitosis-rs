//! Generator for Stencil.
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

fn dash_case(name: &str) -> String {
    let mut out = String::new();
    for (i, c) in name.chars().enumerate() {
        if c.is_uppercase() {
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

fn is_event_prop(name: &str) -> bool {
    name.starts_with("on")
        && name.chars().nth(2).is_some_and(|c| c.is_ascii_uppercase())
}

fn event_name(prop: &str) -> String {
    let mut chars = prop.strip_prefix("on").unwrap_or(prop).chars();
    match chars.next() {
        Some(c) => c.to_ascii_lowercase().to_string() + chars.as_str(),
        None => String::new(),
    }
}

fn scan_props(code: &str, out: &mut Vec<String>) {
    let bytes = code.as_bytes();
    let mut i = 0;
    while i + 6 <= bytes.len() {
        if &code[i..i + 6] == "props." {
            let start = i + 6;
            let mut end = start;
            while end < bytes.len() {
                let c = bytes[end] as char;
                if c.is_ascii_alphanumeric() || c == '_' || c == '$' {
                    end += 1;
                } else {
                    break;
                }
            }
            if end > start {
                let name = &code[start..end];
                if !out.iter().any(|p| p == name) {
                    out.push(name.to_string());
                }
                i = end;
                continue;
            }
        }
        i += 1;
    }
}

fn scan_node_props(node: &Value, out: &mut Vec<String>) {
    if let Some(b) = bindings(node) {
        for val in b.values() {
            if let Some(code) = val.get("code").and_then(Value::as_str) {
                scan_props(code, out);
            }
        }
    }
    for child in node_children(node) {
        scan_node_props(child, out);
    }
}

fn collect_props(component: &Value) -> Vec<String> {
    let mut out = Vec::new();
    if let Some(children) = component.get("children").and_then(Value::as_array) {
        for child in children {
            scan_node_props(child, &mut out);
        }
    }
    if let Some(state) = component.get("state").and_then(Value::as_object) {
        for val in state.values() {
            if let Some(code) = val.get("code").and_then(Value::as_str) {
                scan_props(code, &mut out);
            }
        }
    }
    if let Some(hooks) = component.get("hooks").and_then(Value::as_object) {
        for val in hooks.values() {
            if let Some(arr) = val.as_array() {
                for hook in arr {
                    if let Some(code) = hook.get("code").and_then(Value::as_str) {
                        scan_props(code, &mut out);
                    }
                }
            } else if let Some(code) = val.get("code").and_then(Value::as_str) {
                scan_props(code, &mut out);
            }
        }
    }
    out.retain(|p| p != "children");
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

fn state_map(component: &Value) -> Option<&Map<String, Value>> {
    component.get("state").and_then(Value::as_object)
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

fn transform_code(code: &str, event_props: &[String], contexts: &[String]) -> String {
    let mut out = normalize_quotes(code);
    for prop in event_props {
        let called = format!("props.{prop}(");
        let emit = format!("this.{}.emit(", event_name(prop));
        out = out.replace(&called, &emit);
        let from = format!("props.{prop}");
        let to = format!("this.{}", event_name(prop));
        out = out.replace(&from, &to);
    }
    out = out.replace("state.", "this.");
    out = out.replace("props.", "this.");
    for key in contexts {
        let from = format!("{key}.");
        let to = format!("this.{key}.");
        out = out.replace(&from, &to);
    }
    out
}

fn format_block(code: &str, base: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut depth: usize = 0;
    for (i, raw) in code.lines().enumerate() {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            continue;
        }
        if i == 0 {
            lines.push(format!("{}{}", " ".repeat(base), trimmed));
        } else {
            if trimmed.starts_with('}') {
                depth = depth.saturating_sub(1);
            }
            lines.push(format!("{}{}", " ".repeat(base + depth * 2), trimmed));
        }
        let opens = trimmed.chars().filter(|c| *c == '{').count();
        let closes = trimmed.chars().filter(|c| *c == '}').count();
        if i == 0 {
            depth = depth.saturating_add(opens).saturating_sub(closes);
        } else {
            let net_closes = closes.min(if trimmed.starts_with('}') { 1 } else { 0 });
            let extra_closes = closes.saturating_sub(net_closes);
            depth = depth.saturating_add(opens).saturating_sub(extra_closes);
        }
    }
    lines
}

fn is_void(name: &str) -> bool {
    matches!(
        name,
        "area" | "base" | "br" | "col" | "embed" | "hr" | "img" | "input" | "link" | "meta"
            | "param" | "source" | "track" | "wbr"
    )
}

fn text_like(node: &Value) -> bool {
    binding_code(node, "_text").is_some()
        || properties(node)
            .and_then(|p| p.get("_text"))
            .and_then(Value::as_str)
            .is_some()
}

fn render_attrs(node: &Value, event_props: &[String], contexts: &[String]) -> Vec<String> {
    let mut normal: Vec<String> = Vec::new();
    let mut events: Vec<String> = Vec::new();
    if let Some(props) = properties(node) {
        for (key, value) in props {
            if key == "_text" || key == "css" || key.starts_with('$') {
                continue;
            }
            let key = if key == "className" { "class" } else { key };
            let s = match value {
                Value::String(s) => s.clone(),
                other => other.to_string(),
            };
            normal.push(format!("{key}=\"{s}\""));
        }
    }
    if let Some(b) = bindings(node) {
        for (key, val) in b {
            if key == "_text"
                || key == "when"
                || key == "each"
                || key == "is"
                || key == "css"
                || key == "ref"
            {
                continue;
            }
            if val.get("type").and_then(Value::as_str) == Some("spread") {
                continue;
            }
            let code = val.get("code").and_then(Value::as_str).unwrap_or("");
            if code.is_empty() {
                continue;
            }
            let transformed = transform_code(code, event_props, contexts);
            if is_event_prop(key) {
                let args: Vec<String> = val
                    .get("arguments")
                    .and_then(Value::as_array)
                    .map(|a| a.iter().filter_map(Value::as_str).map(str::to_string).collect())
                    .unwrap_or_default();
                let mut body = transformed.clone();
                let trimmed = body.trim();
                if trimmed.starts_with("this.") {
                    if let Some(eq) = trimmed.find(" = ") {
                        if !trimmed[eq + 3..].starts_with('=') {
                            body = format!("({trimmed})");
                        }
                    } else if trimmed.contains(" += ") || trimmed.contains(" -= ") {
                        body = format!("({trimmed})");
                    }
                }
                let use_key = if key == "className" { "class" } else { key };
                let arg_list = if args.is_empty() {
                    "()".to_string()
                } else {
                    format!("({})", args.join(", "))
                };
                events.push(format!("{use_key}={{{arg_list} => {body}}}"));
            } else {
                let key = if key == "className" { "class" } else { key };
                normal.push(format!("{key}={{{transformed}}}"));
            }
        }
    }
    normal.extend(events);
    normal
}

fn render_open_tag(name: &str, attrs: &[String], indent: usize, void: bool) -> Vec<String> {
    let prec = " ".repeat(indent);
    let attr_join = if attrs.is_empty() {
        String::new()
    } else {
        format!(" {}", attrs.join(" "))
    };
    if void {
        let one = format!("{prec}<{name}{attr_join} />");
        if one.len() <= 80 {
            return vec![one];
        }
        let mut lines = vec![format!("{prec}<{name}")];
        for attr in attrs {
            lines.push(format!("{prec}  {attr}"));
        }
        lines.push(format!("{prec}/>"));
        return lines;
    }
    let open = format!("{prec}<{name}{attr_join}>");
    if open.len() <= 80 {
        return vec![open];
    }
    let mut lines = vec![format!("{prec}<{name}")];
    for attr in attrs {
        lines.push(format!("{prec}  {attr}"));
    }
    lines.push(format!("{prec}>"));
    lines
}

fn render_text_token(node: &Value, event_props: &[String], contexts: &[String]) -> Option<(String, bool)> {
    if let Some(code) = binding_code(node, "_text") {
        if code.trim() == "props.children" {
            return None;
        }
        let transformed = transform_code(code, event_props, contexts);
        return Some((format!("{{{transformed}}}"), true));
    }
    if let Some(text) = properties(node)
        .and_then(|p| p.get("_text"))
        .and_then(Value::as_str)
    {
        return Some((text.trim().to_string(), false));
    }
    None
}

fn render_slot(node: &Value, event_props: &[String], contexts: &[String], indent: usize) -> Vec<String> {
    let prec = " ".repeat(indent);
    let name_attr = properties(node)
        .and_then(|p| p.get("name"))
        .and_then(Value::as_str)
        .map(|n| format!(" name=\"{n}\""))
        .unwrap_or_default();
    let children = node_children(node);
    if children.is_empty() {
        return vec![format!("{prec}<slot{name_attr}></slot>")];
    }
    let mut lines = vec![format!("{prec}<slot{name_attr}>")];
    for child in children {
        lines.extend(render_node(child, event_props, contexts, indent + 2));
    }
    lines.push(format!("{prec}</slot>"));
    lines
}

fn render_branch_nodes(nodes: &[Value], event_props: &[String], contexts: &[String]) -> String {
    if nodes.is_empty() {
        return "null".to_string();
    }
    if nodes.len() == 1 {
        let node = &nodes[0];
        if let Some(text) = properties(node)
            .and_then(|p| p.get("_text"))
            .and_then(Value::as_str)
        {
            return text.trim().to_string();
        }
        if let Some(code) = binding_code(node, "_text") {
            if code.trim() == "props.children" {
                return "<slot></slot>".to_string();
            }
            return transform_code(code, event_props, contexts);
        }
        if matches!(node_name(node), "Show" | "For") {
            let lines = render_node(node, event_props, contexts, 0);
            let joined = lines
                .iter()
                .map(|l| l.trim())
                .filter(|l| !l.is_empty())
                .collect::<Vec<_>>()
                .join(" ");
            if joined.starts_with('{') && joined.ends_with('}') {
                return joined[1..joined.len() - 1].to_string();
            }
            return joined;
        }
    }
    let mut parts = Vec::new();
    for node in nodes {
        let lines = render_node(node, event_props, contexts, 0);
        for line in lines {
            let t = line.trim();
            if !t.is_empty() {
                parts.push(t.to_string());
            }
        }
    }
    if parts.is_empty() {
        "null".to_string()
    } else {
        parts.join(" ")
    }
}

fn split_chain(each: &str) -> (String, Vec<String>) {
    let bytes = each.as_bytes();
    let mut depth = 0i32;
    let mut quote: Option<u8> = None;
    let mut i = 0usize;
    let mut splits: Vec<usize> = Vec::new();
    while i < bytes.len() {
        let b = bytes[i];
        if let Some(q) = quote {
            if b == b'\\' {
                i += 2;
                continue;
            }
            if b == q {
                quote = None;
            }
            i += 1;
            continue;
        }
        match b {
            b'"' | b'\'' | b'`' => quote = Some(b),
            b'(' | b'[' | b'{' => depth += 1,
            b')' | b']' | b'}' => depth -= 1,
            b'.' | b'?' if depth == 0 => {
                let dot = if b == b'?' {
                    if i + 1 < bytes.len() && bytes[i + 1] == b'.' {
                        i + 1
                    } else {
                        i += 1;
                        continue;
                    }
                } else {
                    i
                };
                let mut j = dot + 1;
                while j < bytes.len() && (bytes[j].is_ascii_alphanumeric() || bytes[j] == b'_') {
                    j += 1;
                }
                if j < bytes.len() && bytes[j] == b'(' && j > dot + 1 {
                    let start = if b == b'?' { i } else { dot };
                    if start > 0 && !splits.contains(&start) {
                        splits.push(start);
                    }
                }
            }
            _ => {}
        }
        i += 1;
    }
    if splits.is_empty() {
        return (each.to_string(), Vec::new());
    }
    let first = splits[0];
    let mut head = each[..first].to_string();
    if head.is_empty() {
        return (each.to_string(), Vec::new());
    }
    let mut segs = Vec::new();
    for (idx, start) in splits.iter().enumerate() {
        let end = splits.get(idx + 1).copied().unwrap_or(each.len());
        segs.push(each[*start..end].to_string());
    }
    if head.is_empty() {
        head = each.to_string();
        segs.clear();
    }
    (head, segs)
}

fn render_for(node: &Value, event_props: &[String], contexts: &[String], indent: usize) -> Vec<String> {
    let prec = " ".repeat(indent);
    let each = transform_code(
        binding_code(node, "each").unwrap_or(""),
        event_props,
        contexts,
    );
    let for_name = node
        .get("scope")
        .and_then(|s| s.get("forName"))
        .and_then(Value::as_str)
        .unwrap_or("item");
    let index_name = node
        .get("scope")
        .and_then(|s| s.get("indexName"))
        .and_then(Value::as_str);
    let args = match index_name {
        Some(index) => format!("({for_name}, {index})"),
        None => format!("({for_name})"),
    };
    let render_children = |ind: usize| -> Vec<String> {
        let mut lines = Vec::new();
        for child in node_children(node) {
            lines.extend(render_node(child, event_props, contexts, ind));
        }
        lines
    };
    let mut child_lines = render_children(indent + 2);
    if child_lines.len() == 1 {
        let child = child_lines[0].trim();
        let one = format!("{prec}{{{each}?.map({args} => {child})}}");
        if one.len() <= 80 {
            return vec![one];
        }
    }
    let (head, segs) = split_chain(&each);
    let map_part = format!("?.map({args} => (");
    let map_flat_len = prec.len() + 1 + head.len()
        + segs.iter().map(|s| s.len() + 2).sum::<usize>()
        + map_part.len();
    let use_chain = !segs.is_empty() && map_flat_len > 80;
    if use_chain {
        child_lines = render_children(indent + 4);
        let mut lines = vec![format!("{}{}{}", prec, "{", head)];
        for seg in &segs {
            lines.push(format!("{prec}  {seg}"));
        }
        if child_lines.len() == 1 && child_lines[0].trim().len() + map_flat_len < 80 {
            let child = child_lines[0].trim();
            lines.push(format!("{prec}  ?.map({args} => {child})"));
            let last = lines.pop().unwrap();
            lines.push(format!("{last}}}"));
            return lines;
        }
        lines.push(format!("{prec}  {map_part}"));
        lines.extend(child_lines);
        lines.push(format!("{prec}  ))}}"));
        return lines;
    }
    let mut lines = vec![format!("{}{}{}?.map({args} => (", prec, "{", each)];
    lines.extend(child_lines);
    lines.push(format!("{prec}))}}"));
    lines
}

fn render_show(node: &Value, event_props: &[String], contexts: &[String], indent: usize) -> Vec<String> {
    let prec = " ".repeat(indent);
    let when = transform_code(
        binding_code(node, "when").unwrap_or(""),
        event_props,
        contexts,
    );
    let truthy = render_branch_nodes(node_children(node), event_props, contexts);
    let else_value = node
        .get("meta")
        .and_then(|m| m.get("else"))
        .map(|alt| render_branch_nodes(std::slice::from_ref(alt), event_props, contexts))
        .unwrap_or_else(|| "null".to_string());
    let one = format!("{prec}{{{when} ? {truthy} : {else_value}}}");
    if one.len() <= 80 {
        return vec![one];
    }
    let child = node_children(node);
    let single_child = if child.len() == 1 { Some(&child[0]) } else { None };
    let mut lines = vec![format!("{prec}{{{when}")];
    let nested = single_child.filter(|c| node_name(c) == "For").and_then(|c| {
        let rendered = render_node(c, event_props, contexts, prec.len() + 4);
        if rendered.len() > 1 {
            Some(rendered)
        } else {
            None
        }
    });
    if let Some(rendered) = nested {
        let qprec = " ".repeat(indent + 2);
        let first = rendered[0]
            .trim()
            .strip_prefix('{')
            .unwrap_or(rendered[0].trim())
            .to_string();
        lines.push(format!("{qprec}? {first}"));
        for line in &rendered[1..rendered.len() - 1] {
            lines.push(line.clone());
        }
        let last = rendered.last().unwrap().trim();
        let last = last.strip_suffix('}').unwrap_or(last);
        lines.push(format!("{}{}", " ".repeat(indent + 4), last));
    } else {
        lines.push(format!("{}? {}", " ".repeat(indent + 2), truthy));
    }
    lines.push(format!("{}: {}}}", " ".repeat(indent + 2), else_value));
    lines
}

fn render_node(node: &Value, event_props: &[String], contexts: &[String], indent: usize) -> Vec<String> {
    let prec = " ".repeat(indent);
    let name = node_name(node);
    if let Some(code) = binding_code(node, "_text") {
        if code.trim() == "props.children" {
            return vec![format!("{prec}<slot></slot>")];
        }
        if let Some((token, _)) = render_text_token(node, event_props, contexts) {
            return vec![format!("{prec}{token}")];
        }
    }
    let has_text_prop = properties(node)
        .and_then(|p| p.get("_text"))
        .and_then(Value::as_str)
        .is_some();
    if let Some((token, _)) =
        render_text_token(node, event_props, contexts).filter(|_| has_text_prop)
    {
        return vec![format!("{prec}{token}")];
    }
    if name == "Fragment" {
        let children = node_children(node);
        let key_binding = node
            .get("bindings")
            .and_then(Value::as_object)
            .and_then(|b| b.get("key"))
            .cloned();
        if let Some(key_binding) = key_binding
            && children.len() == 1
            && !text_like(&children[0])
            && !is_props_children(&children[0])
        {
            let mut child = children[0].clone();
            let has_own_key = child
                .get("bindings")
                .and_then(Value::as_object)
                .is_some_and(|b| b.contains_key("key"))
                || child
                    .get("properties")
                    .and_then(Value::as_object)
                    .is_some_and(|p| p.contains_key("key"));
            if !has_own_key
                && let Some(obj) = child.as_object_mut()
            {
                let bindings = obj
                    .entry("bindings".to_string())
                    .or_insert_with(|| Value::Object(serde_json::Map::new()));
                if let Some(bindings) = bindings.as_object_mut() {
                    bindings.insert("key".to_string(), key_binding);
                }
            }
            return render_node(&child, event_props, contexts, indent);
        }
        let mut lines = Vec::new();
        for child in children {
            lines.extend(render_node(child, event_props, contexts, indent));
        }
        return lines;
    }
    if name == "Slot" {
        return render_slot(node, event_props, contexts, indent);
    }
    if name == "Show" {
        return render_show(node, event_props, contexts, indent);
    }
    if name == "For" {
        return render_for(node, event_props, contexts, indent);
    }
    let attrs = render_attrs(node, event_props, contexts);
    let children = node_children(node);
    if is_void(name) {
        return render_open_tag(name, &attrs, indent, true);
    }
    if children.is_empty() {
        let mut lines = render_open_tag(name, &attrs, indent, false);
        if lines.len() == 1 {
            lines[0].push_str(&format!("</{name}>"));
            return lines;
        }
        lines.push(format!("{prec}</{name}>"));
        return lines;
    }
    if children.len() == 1 && node_name(&children[0]) == "Show" {
        let rendered = render_node(&children[0], event_props, contexts, 0);
        if rendered.len() == 1 {
            let content = rendered[0].trim();
            let attr_join = if attrs.is_empty() {
                String::new()
            } else {
                format!(" {}", attrs.join(" "))
            };
            let one = format!("{prec}<{name}{attr_join}>{content}</{name}>");
            if one.len() <= 80 {
                return vec![one];
            }
        }
    }
    // Single plain text/expression child may stay inline.
    let non_text = children.iter().filter(|c| !text_like(c) && !is_props_children(c)).count();
    let single_token = (children.len() == 1
        && non_text == 0
        && !is_props_children(&children[0]))
    .then(|| render_text_token(&children[0], event_props, contexts))
    .flatten();
    if let Some((token, _)) = single_token {
        let attr_join = if attrs.is_empty() {
            String::new()
        } else {
            format!(" {}", attrs.join(" "))
        };
        let one = format!("{prec}<{name}{attr_join}>{token}</{name}>");
        if one.len() <= 80 {
            return vec![one];
        }
        let mut lines = render_open_tag(name, &attrs, indent, false);
        lines.push(format!("{prec}  {token}"));
        lines.push(format!("{prec}</{name}>"));
        return lines;
    }
    let mut lines = render_open_tag(name, &attrs, indent, false);
    let mut current = String::new();
    let mut last_expr = false;
    let flush = |current: &mut String, last_expr: &mut bool, lines: &mut Vec<String>| {
        if !current.is_empty() {
            lines.push(format!("{prec}  {}", current.trim()));
            current.clear();
            *last_expr = false;
        }
    };
    for child in children {
        if is_props_children(child) {
            flush(&mut current, &mut last_expr, &mut lines);
            lines.push(format!("{prec}  <slot></slot>"));
            continue;
        }
        if text_like(child) {
            if let Some((token, is_expr)) = render_text_token(child, event_props, contexts) {
                if is_expr && last_expr {
                    flush(&mut current, &mut last_expr, &mut lines);
                }
                current.push_str(&token);
                last_expr = is_expr;
            }
            continue;
        }
        flush(&mut current, &mut last_expr, &mut lines);
        lines.extend(render_node(child, event_props, contexts, indent + 2));
    }
    flush(&mut current, &mut last_expr, &mut lines);
    lines.push(format!("{prec}</{name}>"));
    lines
}

fn is_props_children(node: &Value) -> bool {
    binding_code(node, "_text").is_some_and(|c| c.trim() == "props.children")
}

/// `borderRadius` -> `border-radius`, `WebkitTransform` -> `-webkit-transform`.
fn css_property_name(prop: &str) -> String {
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

fn hook_lines(code: &str, event_props: &[String], contexts: &[String], base: usize) -> Vec<String> {
    let transformed = transform_code(code, event_props, contexts);
    let mut prepared = String::new();
    for raw in transformed.lines() {
        let t = raw.trim();
        if t.is_empty() {
            continue;
        }
        let mut line = t.to_string();
        if !(line.ends_with(';') || line.ends_with('{') || line.ends_with('}') || line.ends_with(',')) {
            line.push(';');
        }
        prepared.push_str(&line);
        prepared.push('\n');
    }
    format_block(&prepared, base)
}

fn dep_name(dep: &str) -> String {
    let trimmed = dep.trim();
    let base = trimmed
        .strip_prefix("state.")
        .or_else(|| trimmed.strip_prefix("props."))
        .unwrap_or(trimmed);
    base.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect()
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

fn collect_css_node(
    node: &mut Value,
    styles: &mut Vec<(String, super::css::CssObject)>,
) {
    let css_code = node
        .get("bindings")
        .and_then(Value::as_object)
        .and_then(|b| b.get("css"))
        .and_then(|b| b.get("code"))
        .and_then(Value::as_str)
        .map(str::to_string);
    if let Some(code) = css_code {
        let selector = node_name(node).to_string();
        let (style, dynamic) = super::css::parse_css_for_target(&code, &selector);
        if let Some(obj) = node.as_object_mut() {
            if !style.is_empty() {
                super::css::merge_generated_class(obj, &selector);
                styles.push((selector, style));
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
            collect_css_node(child, styles);
        }
    }
}

pub fn generate(component: &Value, _path: &str, options: super::Options) -> Result<String, String> {
    let mut comp = component.clone();
    let mut css_rules: Vec<(String, super::css::CssObject)> = Vec::new();
    if let Some(children) = comp.get_mut("children").and_then(Value::as_array_mut) {
        for child in children {
            collect_css_node(child, &mut css_rules);
        }
    }
    let component = &comp;
    let name = component
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or("Component");
    let props = collect_props(component);
    let event_props: Vec<String> = props.iter().filter(|p| is_event_prop(p)).cloned().collect();
    let contexts: Vec<String> = component
        .get("context")
        .and_then(|c| c.get("get"))
        .and_then(Value::as_object)
        .map(|m| m.keys().cloned().collect())
        .unwrap_or_default();
    let default_props = component.get("defaultProps").and_then(Value::as_object);
    let mut prop_lines = Vec::new();
    for prop in &props {
        if is_event_prop(prop) {
            prop_lines.push(format!("  @Event() {}: any;", event_name(prop)));
        } else if let Some(code) = default_props
            .and_then(|m| m.get(prop))
            .and_then(|v| v.get("code"))
            .and_then(Value::as_str)
        {
            prop_lines.push(format!(
                "  @Prop() {prop}: any = {};",
                transform_code(code, &event_props, &contexts)
            ));
        } else {
            prop_lines.push(format!("  @Prop() {prop}: any;"));
        }
    }
    let mut state_lines: Vec<String> = Vec::new();
    let mut member_lines: Vec<String> = Vec::new();
    if let Some(state) = state_map(component) {
        for (key, val) in state {
            let kind = val.get("type").and_then(Value::as_str).unwrap_or("property");
            let code = val.get("code").and_then(Value::as_str).unwrap_or("");
            if kind == "getter" || kind == "method" {
                let transformed = transform_code(code, &event_props, &contexts);
                member_lines.extend(format_block(&transformed, 2));
            } else {
                state_lines.push(format!(
                    "  @State() {key} = {};",
                    transform_code(code, &event_props, &contexts)
                ));
            }
        }
    }
    let on_mount = hook_array(component, "onMount");
    let on_update = hook_array(component, "onUpdate");
    let on_unmount = component
        .get("hooks")
        .and_then(Value::as_object)
        .and_then(|h| h.get("onUnMount"))
        .and_then(|v| v.get("code"))
        .and_then(Value::as_str);
    let has_events = props.iter().any(|p| is_event_prop(p));
    let has_props = props.iter().any(|p| !is_event_prop(p));
    let root_node = component
        .get("children")
        .and_then(Value::as_array)
        .and_then(|c| c.first());
    let root_is_show = root_node.is_some_and(|c| node_name(c) == "Show");
    let has_state = !state_lines.is_empty();
    let mut imports = vec!["Component", "h", "Fragment"];
    if root_is_show {
        imports.push("Host");
    }
    if !on_update.is_empty() {
        imports.push("Watch");
    }
    if has_events {
        imports.push("Event");
        imports.push("EventEmitter");
    }
    if has_props {
        imports.push("Prop");
    }
    if has_state {
        imports.push("State");
    }
    let mut out = String::new();
    let user_imports = render_user_imports(component, "stencil", options.modern);
    if !user_imports.is_empty() {
        for line in &user_imports {
            out.push_str(line);
            out.push('\n');
        }
        out.push('\n');
    }
    let import_line = format!("import {{ {} }} from \"@stencil/core\";", imports.join(", "));
    if import_line.len() <= 80 {
        out.push_str(&import_line);
        out.push('\n');
    } else {
        out.push_str("import {\n");
        for item in &imports {
            out.push_str(&format!("  {item},\n"));
        }
        out.push_str("} from \"@stencil/core\";\n");
    }
    let ref_stubs = ref_stubs(component);
    if !ref_stubs.is_empty() {
        out.push('\n');
        for (ref_name, argument) in &ref_stubs {
            out.push_str(&format!(
                "const {ref_name}: any = {{ current: {} }};\n",
                normalize_quotes(argument)
            ));
        }
    }
    out.push_str("\n@Component({\n");
    // A web component name MUST contain a hyphen (WHATWG spec).
    // The original simply emits "counter" for "Counter" — Stencil then fails.
    // In standard mode an unnamed tag gets the prefix "x-" — short and collision-resistant
    // (the Lit target uses "my-"; both on one page would otherwise be the same element).
    let mut tag = dash_case(name);
    if options.modern && !tag.contains('-') {
        tag = format!("x-{tag}");
    }
    out.push_str(&format!("  tag: \"{tag}\",\n"));
    let component_style = super::css::component_style(component);
    if !css_rules.is_empty() || component_style.is_some() {
        out.push_str("\n  styles: `\n");
        for (selector, style) in &css_rules {
            if style.blocks.is_empty() {
                out.push_str(&format!("          .{selector} {{\n"));
                for (key, value) in &style.decls {
                    // The Mitosis source writes style keys in React case
                    // (borderRadius). That is invalid in a CSS text — there
                    // border-radius applies. (The same bug was in the Qwik generator.)
                    out.push_str(&format!("          {}: {value};\n", css_property_name(key)));
                }
                out.push_str("        }\n");
            } else {
                for line in super::css::css_rule_lines(
                    &format!(".{selector}"),
                    style,
                    &|key| css_property_name(key),
                ) {
                    out.push_str(&format!("          {line}\n"));
                }
            }
        }
        if let Some(style) = component_style {
            for line in style.lines() {
                out.push_str(&format!("          {line}\n"));
            }
        }
        out.push_str("`,\n");
    }
    out.push_str("})\n");
    out.push_str(&format!("export class {name} {{\n"));
    for line in prop_lines.iter().chain(state_lines.iter()) {
        out.push_str(line);
        out.push('\n');
    }
    if !prop_lines.is_empty() || !state_lines.is_empty() {
        out.push('\n');
    }
    if !member_lines.is_empty() {
        for line in &member_lines {
            out.push_str(line);
            out.push('\n');
        }
        out.push('\n');
    }
    for (i, hook) in on_update.iter().enumerate() {
        let code = hook.get("code").and_then(Value::as_str).unwrap_or("");
        let body = hook_lines(code, &event_props, &contexts, 4);
        out.push_str(&format!("  watch{i}Fn() {{\n"));
        for line in &body {
            out.push_str(line);
            out.push('\n');
        }
        out.push_str("  }\n\n");
        if let Some(deps) = hook.get("depsArray").and_then(Value::as_array) {
            for dep in deps.iter().filter_map(Value::as_str).map(dep_name) {
                out.push_str(&format!("  @Watch(\"{dep}\")\n"));
            }
        }
        out.push_str(&format!("  watch{i}() {{\n    this.watch{i}Fn();\n  }}\n\n"));
    }
    let mut did_load_body: Vec<String> = Vec::new();
    for hook in &on_mount {
        let code = hook.get("code").and_then(Value::as_str).unwrap_or("");
        did_load_body.extend(hook_lines(code, &event_props, &contexts, 4));
    }
    for i in 0..on_update.len() {
        did_load_body.push(format!("    this.watch{i}Fn();"));
    }
    if did_load_body.is_empty() {
        out.push_str("  componentDidLoad() {}\n");
    } else {
        out.push_str("  componentDidLoad() {\n");
        for line in &did_load_body {
            out.push_str(line);
            out.push('\n');
        }
        out.push_str("  }\n");
    }
    if let Some(code) = on_unmount {
        let body = hook_lines(code, &event_props, &contexts, 4);
        out.push_str("  disconnectedCallback() {\n");
        for line in &body {
            out.push_str(line);
            out.push('\n');
        }
        out.push_str("  }\n");
    }
    out.push_str("\n  render() {\n");
    let children = component
        .get("children")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or(&[]);
    if let Some(child) = children.first() {
        let lines = if root_is_show {
            let mut inner = vec!["      <Host>".to_string()];
            inner.extend(render_node(child, &event_props, &contexts, 8));
            inner.push("      </Host>".to_string());
            inner
        } else {
            render_node(child, &event_props, &contexts, 6)
        };
        if lines.len() == 1 {
            out.push_str(&format!("    return {};\n", lines[0].trim()));
        } else {
            out.push_str("    return (\n");
            for line in lines {
                out.push_str(&line);
                out.push('\n');
            }
            out.push_str("    );\n");
        }
    } else {
        out.push_str("    return null;\n");
    }
    out.push_str("  }\n}\n");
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
        assert!(out.contains("const inputRef: any = { current: null };"), "{out}");
        assert!(!out.contains("ref={inputRef}"), "{out}");

        let component = crate::build(FORWARD_REF).expect("valid component");
        let out = generate(&component, "forward.lite.tsx", super::super::Options::MODERN).unwrap();
        assert!(out.contains("const ref: any = { current: null };"), "{out}");
        assert!(!out.contains("ref={ref}"), "{out}");
    }

    #[test]
    fn styles_closing_backtick_has_no_indentation() {
        let component = crate::build(
            r#"import { useStyle } from '@builder.io/mitosis';
export default function Counter() {
    useStyle(`
        .div {
            color: red;
        }
    `);
    return <div class="div">hello</div>;
}"#,
        )
        .expect("valid component");
        let out = generate(&component, "counter.lite.tsx", super::super::Options::MODERN).unwrap();
        assert!(out.contains("\n`,\n"), "{out}");
        assert!(!out.contains("\n        `,\n"), "{out}");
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
        }
    }
}
