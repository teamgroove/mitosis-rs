//! Generator for `swift`.
use serde_json::Value;

type PropScan<'a> = &'a dyn Fn(&str, &mut Vec<String>, &mut std::collections::HashSet<String>);

pub fn generate(
    component: &Value,
    _path: &str,
    _options: super::Options,
) -> Result<String, String> {
    let name = component
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or("MitosisComponent");

    let mut ref_names: Vec<String> = super::refs_of(component)
        .into_iter()
        .map(|entry| entry.name)
        .collect();
    if super::is_forward_ref(component) && !ref_names.iter().any(|name| name == "ref") {
        ref_names.push("ref".to_string());
    }
    let mut comp = component.clone();
    if !ref_names.is_empty() {
        super::walk_code_strings(&mut comp, &mut |code| {
            *code = rewrite_swift_refs(code, &ref_names);
        });
    }
    let component = &comp;

    let props = collect_props(component);
    let state = component.get("state").and_then(Value::as_object);

    let mut state_entries: Vec<(u8, &String, &Value)> = Vec::new();
    if let Some(state) = state {
        for (key, value) in state {
            let kind = value
                .get("type")
                .and_then(Value::as_str)
                .unwrap_or("property");
            let is_fn = kind == "method"
                || value
                    .get("code")
                    .and_then(Value::as_str)
                    .is_some_and(|c| c.contains("function") || c.contains("=>"));
            let rank = if is_fn {
                2
            } else if kind == "getter" {
                1
            } else {
                0
            };
            state_entries.push((rank, key, value));
        }
    }
    state_entries.sort_by_key(|(rank, _, _)| *rank);

    let mut state_decls = Vec::new();
    let mut function_decls = Vec::new();

    if let Some(state) = state {
        // Preserve the original (source) order as far as the JSON gives us, but group
        // properties before getters and functions.
        for (rank, key, value) in &state_entries {
            let raw_code = value.get("code").and_then(Value::as_str).unwrap_or("");
            let property_type = value
                .get("propertyType")
                .and_then(Value::as_str)
                .unwrap_or("");
            if *rank == 2 {
                continue;
            }
            let mut swift_type = "Any".to_string();
            if let Some(tp) = value.get("typeParameter").and_then(Value::as_str) {
                swift_type = swift_to_type_name(tp);
            } else if raw_code.contains('"') || raw_code.contains('\'') {
                swift_type = "String".to_string();
            } else if is_number_literal(raw_code) {
                swift_type = "Double".to_string();
            } else if raw_code == "true" || raw_code == "false" {
                swift_type = "Bool".to_string();
            } else if raw_code.starts_with('[') || raw_code.starts_with("Array") {
                swift_type = "[Any]".to_string();
            }
            let annotation = if property_type == "reactive" || property_type == "normal" {
                "@State private var"
            } else {
                "var"
            };
            let mut processed = process_code(raw_code, Some(state));
            if *rank == 1 {
                processed = strip_getter(&processed);
            }
            let mut decl = format!("{annotation} {key}: {swift_type}");
            if raw_code.is_empty() {
                match swift_type.as_str() {
                    "String" => decl.push_str(" = \"\""),
                    "Bool" => decl.push_str(" = false"),
                    "Double" | "Int" => decl.push_str(" = 0"),
                    "[Any]" => decl.push_str(" = []"),
                    _ => {}
                }
            } else {
                decl.push_str(" = ");
                decl.push_str(&processed);
            }
            state_decls.push(decl);
        }

        for (rank, key, value) in &state_entries {
            if *rank != 2 {
                continue;
            }
            let raw_code = value.get("code").and_then(Value::as_str).unwrap_or("");
            if raw_code.is_empty() {
                function_decls.push(format!(
                    "private var {key}: () -> Void = {{ () in /* Empty function */ }}"
                ));
                continue;
            }
            let processed = process_code(raw_code, Some(state));
            let (signature, body, param_names, param_types, return_type) =
                parse_js_function(&processed);
            if signature.is_empty() {
                function_decls.push(format!(
                    "var {key}: () -> Void = {{ () in /* Could not parse function */ }}"
                ));
                continue;
            }
            let params = param_names
                .iter()
                .zip(param_types.iter())
                .map(|(n, t)| format!("{n}: {t}"))
                .collect::<Vec<_>>()
                .join(", ");
            let function_type = if params.is_empty() {
                format!("() -> {return_type}")
            } else {
                format!("({}) -> {return_type}", param_types.join(", "))
            };
            let closure = if params.is_empty() {
                format!("{{ () -> {return_type} in\n    {body}\n  }}")
            } else {
                format!("{{ ({params}) -> {return_type} in\n    {body}\n  }}")
            };
            function_decls.push(format!("var {key}: {function_type} = {closure}"));
        }
    }

    let mut out = String::new();
    out.push_str("import SwiftUI\n\n");
    out.push_str(&format!("struct {name}: View {{\n"));
    for prop in &props {
        out.push_str(&format!("  let {prop}: Any\n"));
    }
    for decl in &state_decls {
        out.push_str("  ");
        out.push_str(decl);
        out.push('\n');
    }
    if !function_decls.is_empty() {
        out.push_str("\n  // Function state variables\n");
        for decl in &function_decls {
            out.push_str("  ");
            out.push_str(decl);
            out.push('\n');
        }
    }
    out.push_str("\n  var body: some View {\n");
    let children = component
        .get("children")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or(&[]);
    let mut rendered = Vec::new();
    for child in children {
        rendered.push(block_to_swift(child, state));
    }
    for line in rendered.join("\n").lines() {
        out.push_str("    ");
        out.push_str(line);
        out.push('\n');
    }
    out.push_str("  }\n}\n\n");

    out.push_str("#if DEBUG\n");
    out.push_str(&format!("struct {name}_Previews: PreviewProvider {{\n"));
    out.push_str("  static var previews: some View {\n");
    out.push_str(&format!("    {name}(\n"));
    let previews: Vec<String> = props
        .iter()
        .map(|p| format!("      {p}: /* provide preview value */"))
        .collect();
    out.push_str(&previews.join(",\n"));
    out.push('\n');
    out.push_str("    )\n");
    out.push_str("  }\n}\n");
    out.push_str("#endif\n");

    Ok(out)
}

fn is_number_literal(code: &str) -> bool {
    let bytes = code.as_bytes();
    if bytes.is_empty() {
        return false;
    }
    let mut seen_dot = false;
    for (i, b) in bytes.iter().enumerate() {
        if b.is_ascii_digit() {
            continue;
        }
        if *b == b'.' && !seen_dot && i > 0 && i + 1 < bytes.len() {
            seen_dot = true;
            continue;
        }
        return false;
    }
    true
}

fn swift_to_type_name(tp: &str) -> String {
    let lower = tp.to_ascii_lowercase();
    if lower.contains("array<") || lower.contains("[]") || lower.starts_with("array") {
        return "[Any]".to_string();
    }
    match lower.as_str() {
        "string" => "String".to_string(),
        "number" => "Double".to_string(),
        "boolean" | "bool" => "Bool".to_string(),
        "any" => "Any".to_string(),
        "void" => "Void".to_string(),
        "object" => "[String: Any]".to_string(),
        "null" | "undefined" => "Optional<Any>".to_string(),
        _ => {
            let mut chars = tp.chars();
            match chars.next() {
                Some(c) => format!("{}{}", c.to_ascii_uppercase(), chars.as_str()),
                None => "Any".to_string(),
            }
        }
    }
}

fn collect_props(component: &Value) -> Vec<String> {
    let mut props: Vec<String> = Vec::new();
    let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();
    let scan = |code: &str,
                props: &mut Vec<String>,
                seen: &mut std::collections::HashSet<String>| {
        let chars: Vec<char> = code.chars().collect();
        let mut i = 0;
        while i < chars.len() {
            if chars[i] == 'p'
                && i + 5 <= chars.len()
                && chars[i..i + 5].iter().collect::<String>() == "props"
                && (i == 0 || !is_ident_part(chars[i - 1]))
            {
                let mut j = i + 5;
                while j < chars.len() && chars[j].is_whitespace() {
                    j += 1;
                }
                if j < chars.len() && chars[j] == '.' {
                    j += 1;
                    while j < chars.len() && chars[j].is_whitespace() {
                        j += 1;
                    }
                    let start = j;
                    while j < chars.len() && is_ident_part(chars[j]) {
                        j += 1;
                    }
                    if j > start {
                        let prop: String = chars[start..j].iter().collect();
                        if seen.insert(prop.clone()) {
                            props.push(prop);
                        }
                        i = j;
                        continue;
                    }
                }
            }
            i += 1;
        }
    };

    let scan_value_strings = |value: &Value,
                              props: &mut Vec<String>,
                              seen: &mut std::collections::HashSet<String>| {
        fn walk(
            v: &Value,
            props: &mut Vec<String>,
            seen: &mut std::collections::HashSet<String>,
            f: PropScan<'_>,
        ) {
            match v {
                Value::String(s) => f(s, props, seen),
                Value::Array(arr) => {
                    for item in arr {
                        walk(item, props, seen, f);
                    }
                }
                Value::Object(map) => {
                    for (key, val) in map {
                        if key == "depsArray" {
                            if let Value::Array(arr) = val {
                                for item in arr {
                                    if let Some(s) = item.as_str() {
                                        f(s, props, seen);
                                    }
                                }
                            }
                            continue;
                        }
                        if key == "code" || key == "deps" || key == "typeParameter" {
                            if let Some(s) = val.as_str() {
                                f(s, props, seen);
                            }
                            continue;
                        }
                        if (key == "value" || key == "ref")
                            && let Some(s) = val.as_str()
                        {
                            f(s, props, seen);
                            continue;
                        }
                        walk(val, props, seen, f);
                    }
                }
                _ => {}
            }
        }
        walk(value, props, seen, &|code, props, seen| scan(code, props, seen));
    };

    if let Some(hooks) = component.get("hooks") {
        scan_value_strings(hooks, &mut props, &mut seen);
    }
    if let Some(state) = component.get("state")
        && let Some(map) = state.as_object()
    {
        for val in map.values() {
            if let Some(code) = val.get("code").and_then(Value::as_str) {
                scan(code, &mut props, &mut seen);
            }
            if let Some(tp) = val.get("typeParameter").and_then(Value::as_str) {
                scan(tp, &mut props, &mut seen);
            }
        }
    }
    if let Some(context) = component.get("context")
        && let Some(set) = context.get("set")
    {
        scan_value_strings(set, &mut props, &mut seen);
    }
    fn walk_nodes(
        node: &Value,
        props: &mut Vec<String>,
        seen: &mut std::collections::HashSet<String>,
        scan: PropScan<'_>,
    ) {
        if let Some(name) = node.get("name").and_then(Value::as_str) {
            scan(name, props, seen);
        }
        if let Some(bindings) = node.get("bindings").and_then(Value::as_object) {
            for binding in bindings.values() {
                if let Some(code) = binding.get("code").and_then(Value::as_str) {
                    scan(code, props, seen);
                }
            }
        }
        if let Some(children) = node.get("children").and_then(Value::as_array) {
            for child in children {
                walk_nodes(child, props, seen, scan);
            }
        }
    }
    if let Some(children) = component.get("children").and_then(Value::as_array) {
        for child in children {
            walk_nodes(child, &mut props, &mut seen, &scan);
        }
    }
    props
}

fn is_ident_part(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_' || c == '$'
}

fn single_to_double_quotes(code: &str) -> String {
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
        } else if c == '"' {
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
                if ch == '"' {
                    break;
                }
            }
        } else if c == '`' {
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
                if ch == '`' {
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

fn replace_state_props_refs(code: &str) -> String {
    let chars: Vec<char> = code.chars().collect();
    let len = chars.len();
    let mut out = String::new();
    let mut i = 0;
    while i < len {
        let c = chars[i];
        if c == '\'' || c == '"' || c == '`' {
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
            continue;
        }
        if c == 'p' || c == 's' {
            let prev_ok = i == 0 || (!is_ident_part(chars[i - 1]) && chars[i - 1] != '.');
            if prev_ok {
                let mut end = i;
                while end < len && is_ident_part(chars[end]) {
                    end += 1;
                }
                let ident: String = chars[i..end].iter().collect();
                if ident == "state" || ident == "props" {
                    let mut j = end;
                    while j < len && chars[j].is_whitespace() {
                        j += 1;
                    }
                    if j < len && chars[j] == '.' {
                        j += 1;
                        while j < len && chars[j].is_whitespace() {
                            j += 1;
                        }
                        let prop_start = j;
                        while j < len && is_ident_part(chars[j]) {
                            j += 1;
                        }
                        if j > prop_start {
                            let prop: String = chars[prop_start..j].iter().collect();
                            out.push_str("self.");
                            out.push_str(&prop);
                            i = j;
                            continue;
                        }
                    }
                }
                out.extend(&chars[i..end]);
                i = end;
                continue;
            }
        }
        out.push(c);
        i += 1;
    }
    out
}

fn remove_single_arrow_parens(code: &str) -> String {
    let chars: Vec<char> = code.chars().collect();
    let len = chars.len();
    let mut out = String::new();
    let mut i = 0;
    while i < len {
        if chars[i] == '(' {
            let mut j = i + 1;
            while j < len && chars[j].is_whitespace() {
                j += 1;
            }
            let start = j;
            while j < len && is_ident_part(chars[j]) {
                j += 1;
            }
            let ident_end = j;
            if j > start {
                while j < len && chars[j].is_whitespace() {
                    j += 1;
                }
                if j < len && chars[j] == ')' {
                    let close = j;
                    j += 1;
                    while j < len && chars[j].is_whitespace() {
                        j += 1;
                    }
                    if j + 1 < len && chars[j] == '=' && chars[j + 1] == '>' {
                        let ident: String = chars[start..ident_end].iter().collect();
                        out.push_str(&ident);
                        i = close + 1;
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

fn rewrite_swift_refs(code: &str, ref_names: &[String]) -> String {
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
        if is_ident_part(c) && (i == 0 || !is_ident_part(chars[i - 1])) {
            let start = i;
            while i < chars.len() && is_ident_part(chars[i]) {
                i += 1;
            }
            let ident: String = chars[start..i].iter().collect();
            let preceded_by_dot = prev_sig == Some('.');
            if !preceded_by_dot && ref_names.iter().any(|name| name == &ident) {
                let mut j = i;
                while j < chars.len() && chars[j].is_whitespace() {
                    j += 1;
                }
                let mut k = j;
                if chars.get(k) == Some(&'?') {
                    k += 1;
                    while k < chars.len() && chars[k].is_whitespace() {
                        k += 1;
                    }
                }
                if chars.get(k) == Some(&'.') {
                    let mut m = k + 1;
                    while m < chars.len() && chars[m].is_whitespace() {
                        m += 1;
                    }
                    let member_start = m;
                    while m < chars.len() && is_ident_part(chars[m]) {
                        m += 1;
                    }
                    let member: String = chars[member_start..m].iter().collect();
                    if member == "current" {
                        i = m;
                    }
                }
                out.push_str("Optional<Any>.none");
                prev_sig = Some('e');
                continue;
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

fn process_code(code: &str, _state: Option<&serde_json::Map<String, Value>>) -> String {
    let converted = single_to_double_quotes(code);
    let refs = replace_state_props_refs(&converted);
    remove_single_arrow_parens(&refs)
}

fn strip_getter(code: &str) -> String {
    let trimmed = code.trim_start();
    if let Some(rest) = trimmed.strip_prefix("get ") {
        rest.trim_start().to_string()
    } else if let Some(rest) = trimmed.strip_prefix("get\t") {
        rest.trim_start().to_string()
    } else {
        code.trim().to_string()
    }
}

fn parse_js_function(code: &str) -> (String, String, Vec<String>, Vec<String>, String) {
    // Extract name + parameter list.
    let bytes = code.as_bytes();
    let mut i = 0;
    while i < bytes.len() && bytes[i].is_ascii_whitespace() {
        i += 1;
    }
    if code[i..].starts_with("function") {
        let rest = &code[i + 8..];
        i += 8;
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        let _ = rest;
    }
    let name_start = i;
    while i < bytes.len()
        && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_' || bytes[i] == b'$')
    {
        i += 1;
    }
    let name = code[name_start..i].to_string();
    while i < bytes.len() && bytes[i] != b'(' {
        i += 1;
    }
    if i >= bytes.len() {
        return (String::new(), String::new(), Vec::new(), Vec::new(), "Void".to_string());
    }
    let paren_start = i + 1;
    let mut depth = 1;
    i = paren_start;
    while i < bytes.len() && depth > 0 {
        match bytes[i] {
            b'(' => depth += 1,
            b')' => depth -= 1,
            _ => {}
        }
        if depth == 0 {
            break;
        }
        i += 1;
    }
    let params_str = &code[paren_start..i.min(code.len())];
    let mut param_names = Vec::new();
    let mut param_types = Vec::new();
    let mut param_decls = Vec::new();
    for raw in params_str.split(',') {
        let p = raw.trim();
        if p.is_empty() {
            continue;
        }
        let parts: Vec<&str> = p.split(':').collect();
        let pname = parts[0].trim().to_string();
        let ptype = if parts.len() > 1 {
            swift_to_type_name(parts[1].trim())
        } else {
            "Any".to_string()
        };
        param_decls.push(format!("{pname}: {ptype}"));
        param_names.push(pname);
        param_types.push(ptype);
    }
    let body_open = code.find('{');
    let body = if let Some(open) = body_open {
        let rest = &code[open + 1..];
        // Match up to matching closing brace (first closing brace is fine for these methods).
        if let Some(close) = rest.find('}') {
            rest[..close].trim().to_string()
        } else {
            rest.trim().to_string()
        }
    } else {
        String::new()
    };
    let body = body
        .replace("const ", "let ")
        .replace(".includes(", ".contains(")
        .replace("console.log(", "print(");
    let return_type = if body.contains("return") {
        if let Some(ret) = body.find("return ") {
            let expr = body[ret + 7..].trim_start();
            if expr.starts_with('"') || expr.starts_with('\'') {
                "String".to_string()
            } else if expr.starts_with("true") || expr.starts_with("false") {
                "Bool".to_string()
            } else if expr.starts_with('[') {
                "[Any]".to_string()
            } else {
                "Void".to_string()
            }
        } else {
            "Void".to_string()
        }
    } else {
        "Void".to_string()
    };
    let signature = format!(
        "func _{name}({}) -> {return_type}",
        param_decls.join(", ")
    );
    (signature, body, param_names, param_types, return_type)
}

fn node_prop<'a>(node: &'a Value, key: &str) -> Option<&'a str> {
    node.get("properties")
        .and_then(Value::as_object)
        .and_then(|p| p.get(key))
        .and_then(Value::as_str)
}

fn binding_code<'a>(node: &'a Value, key: &str) -> Option<&'a str> {
    node.get("bindings")
        .and_then(Value::as_object)
        .and_then(|b| b.get(key))
        .and_then(|b| b.get("code"))
        .and_then(Value::as_str)
}

fn children_of(node: &Value) -> &[Value] {
    node.get("children")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or(&[])
}

fn capitalize(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        Some(c) => format!("{}{}", c.to_ascii_uppercase(), chars.as_str()),
        None => String::new(),
    }
}

fn jsx_element_to_swiftui_view(tag: &str) -> String {
    match tag.to_ascii_lowercase().as_str() {
        "div" => "VStack".to_string(),
        "span" | "p" | "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => "Text".to_string(),
        "img" => "Image".to_string(),
        "input" => "TextField".to_string(),
        "button" => "Button".to_string(),
        "a" => "Link".to_string(),
        "ul" => "List".to_string(),
        "li" => "Text".to_string(),
        "form" => "Form".to_string(),
        "select" => "Picker".to_string(),
        "option" => "Text".to_string(),
        _ => capitalize(tag),
    }
}

fn get_event_handler_name(event: &str) -> &str {
    match event {
        "onClick" => "onTapGesture",
        "onChange" => "onChange",
        "onInput" => "onEditingChanged",
        "onBlur" => "onSubmit",
        "onFocus" => "onEditingChanged",
        other => other,
    }
}

fn sanitize_text_for_swift(text: &str) -> String {
    if text.is_empty() {
        return "\"\"".to_string();
    }
    if text.contains('\n') {
        format!("\"\"\"{text}\"\"\"")
    } else {
        format!("\"{}\"", text.replace('"', "\\\""))
    }
}

fn block_to_swift(node: &Value, state: Option<&serde_json::Map<String, Value>>) -> String {
    if let Some(text) = node_prop(node, "_text")
        && !text.is_empty()
    {
        return format!("Text({})", sanitize_text_for_swift(text));
    }

    let tag = node.get("name").and_then(Value::as_str).unwrap_or("div");
    if tag == "Fragment" {
        return children_of(node)
            .iter()
            .map(|c| block_to_swift(c, state))
            .collect::<Vec<_>>()
            .join("\n");
    }

    if let Some(each) = binding_code(node, "each") {
        let collection = process_code(each, state);
        let children_src = children_of(node)
            .iter()
            .map(|c| block_to_swift(c, state))
            .collect::<Vec<_>>()
            .join("\n");
        return format!(
            "ForEach({collection}, id: \\.self) {{ item in\n{children_src}\n}}"
        );
    }

    let component = jsx_element_to_swiftui_view(tag);
    let has_children = !children_of(node).is_empty();

    let mut event_handlers: Vec<String> = Vec::new();
    if let Some(bindings) = node.get("bindings").and_then(Value::as_object) {
        for (key, binding) in bindings {
            if key.starts_with("on")
                && let Some(code) = binding.get("code").and_then(Value::as_str)
                && !code.is_empty()
            {
                let swift_event = get_event_handler_name(key);
                event_handlers.push(format!(
                    ".{swift_event}({})",
                    process_code(code, state)
                ));
            }
        }
    }

    let render_children = |children: &[Value]| -> String {
        children
            .iter()
            .map(|c| block_to_swift(c, state))
            .collect::<Vec<_>>()
            .join("\n")
    };

    let mut component_code = match component.as_str() {
        "Text" => {
            let mut text_content = String::new();
            if let Some(text) = node_prop(node, "_text") {
                if !text.is_empty() {
                    text_content = sanitize_text_for_swift(text);
                }
            } else if let Some(html) = binding_code(node, "innerHTML") {
                text_content = process_code(html, state);
            } else {
                text_content = "\"\"".to_string();
            }
            format!("Text({text_content})")
        }
        "Button" => {
            let mut button_action = "{}".to_string();
            if let Some(pos) = event_handlers.iter().position(|h| h.contains("onTapGesture")) {
                let handler = event_handlers.remove(pos);
                let stripped = handler.replace(".onTapGesture(", "");
                button_action = stripped.replacen(')', "", 1);
            }
            let button_label = if has_children {
                render_children(children_of(node))
            } else {
                format!(
                    "Text(\"{}\")",
                    node_prop(node, "_text").unwrap_or("Button")
                )
            };
            format!("Button(action: {{ {button_action} }}) {{\n{button_label}\n}}")
        }
        "TextField" => {
            let mut binding_expression = String::new();
            if let Some(value) = binding_code(node, "value")
                && !value.is_empty()
            {
                binding_expression = process_code(value, state);
            }
            // bind:value style keys
            if binding_expression.is_empty()
                && let Some(bindings) = node.get("bindings").and_then(Value::as_object)
            {
                for (key, binding) in bindings {
                    if key.starts_with("bind:")
                        && let Some(code) = binding.get("code").and_then(Value::as_str)
                    {
                        binding_expression = process_code(code, state);
                    }
                }
            }
            let placeholder = node_prop(node, "placeholder").unwrap_or("");
            if !binding_expression.is_empty() {
                binding_expression = replace_self_with_dollar(&binding_expression);
                if !binding_expression.starts_with('$') {
                    binding_expression = format!("${binding_expression}");
                }
                format!("TextField(\"{placeholder}\", text: {binding_expression})")
            } else {
                let value = node_prop(node, "value").unwrap_or("");
                format!("TextField(\"{placeholder}\", text: .constant(\"{value}\"))")
            }
        }
        "Image" => {
            let src = node_prop(node, "src").unwrap_or("");
            let mut code = if let Some(system) = src.strip_prefix("system-") {
                format!("Image(systemName: \"{system}\")")
            } else if src.starts_with("http") {
                format!(
                    "AsyncImage(url: URL(string: \"{src}\")!) {{ image in\n  image.resizable()\n}} placeholder: {{\n  ProgressView()\n}}"
                )
            } else {
                format!("Image(\"{}\")", if src.is_empty() { "placeholder" } else { src })
            };
            if let Some(resize) = node_prop(node, "resizeMode") {
                code.push_str(&format!(
                    ".resizable().aspectRatio(contentMode: .{resize})"
                ));
            } else if !src.starts_with("http") {
                code.push_str(".resizable().aspectRatio(contentMode: .fit)");
            }
            code
        }
        "VStack" | "HStack" | "ZStack" => {
            let alignment = node_prop(node, "alignment").unwrap_or("leading");
            let spacing = node_prop(node, "spacing").unwrap_or("8");
            let mut code = format!("{component}(alignment: .{alignment}, spacing: {spacing}) {{\n");
            if has_children {
                code.push_str(&render_children(children_of(node)));
            }
            code.push_str("\n}");
            code
        }
        "List" => {
            let mut code = "List {\n".to_string();
            if has_children {
                code.push_str(&render_children(children_of(node)));
            }
            code.push_str("\n}");
            code
        }
        "Picker" => {
            let selection = binding_code(node, "value")
                .map(|c| process_code(c, state))
                .unwrap_or_else(|| ".constant(\"\")".to_string());
            let picker_label = node_prop(node, "label")
                .map(|l| format!("Text(\"{l}\")"))
                .unwrap_or_else(|| "Text(\"Select\")".to_string());
            let mut code = format!(
                "Picker(selection: Binding(get: {{ {selection} }}, set: {{ {selection} = $0 }}), label: {{ {picker_label} }}) {{"
            );
            if has_children {
                for child in children_of(node) {
                    let child_name = child.get("name").and_then(Value::as_str).unwrap_or("");
                    if child_name.eq_ignore_ascii_case("option") {
                        let option_value = node_prop(child, "value").unwrap_or("");
                        let option_text = node_prop(child, "_text").unwrap_or(option_value);
                        code.push_str(&format!(
                            "\nText(\"{option_text}\").tag(\"{option_value}\")"
                        ));
                    } else {
                        code.push('\n');
                        code.push_str(&block_to_swift(child, state));
                    }
                }
            }
            code.push_str("\n}");
            code
        }
        _ => {
            if has_children {
                format!(
                    "{component} {{\n{}\n}}",
                    render_children(children_of(node))
                )
            } else {
                format!("{component}()")
            }
        }
    };

    for handler in &event_handlers {
        if !component_code.contains(handler) {
            component_code.push('\n');
            component_code.push_str(handler);
        }
    }

    component_code
}

fn replace_self_with_dollar(code: &str) -> String {
    let chars: Vec<char> = code.chars().collect();
    let len = chars.len();
    let mut out = String::new();
    let mut i = 0;
    while i < len {
        if i + 5 <= len
            && chars[i..i + 5].iter().collect::<String>() == "self."
            && (i == 0 || !is_ident_part(chars[i - 1]))
        {
            let mut j = i + 5;
            let start = j;
            while j < len && is_ident_part(chars[j]) {
                j += 1;
            }
            if j > start {
                out.push('$');
                out.extend(&chars[start..j]);
                i = j;
                continue;
            }
        }
        out.push(chars[i]);
        i += 1;
    }
    out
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
    fn use_ref_and_forward_ref_emit_no_dangling_refs() {
        let component = crate::build(USE_REF).expect("valid component");
        let out = generate(&component, "ref.lite.tsx", super::super::Options::MODERN).unwrap();
        assert!(!out.contains("inputRef"), "{out}");
        assert!(out.contains("Optional<Any>.none"), "{out}");

        let component = crate::build(FORWARD_REF).expect("valid component");
        let out = generate(&component, "forward.lite.tsx", super::super::Options::MODERN).unwrap();
        assert!(!out.contains("ref.current"), "{out}");
        assert!(!out.contains("ref="), "{out}");
    }
}
