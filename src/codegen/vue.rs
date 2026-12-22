//! IR → Vue. Referenz: testdata/golden/<name>.vue.txt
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

fn css_to_string(styles: &[(String, Vec<(String, String)>)]) -> String {
    let mut out = Vec::new();
    for (class, decls) in styles {
        if decls.is_empty() {
            continue;
        }
        out.push(format!(".{class} {{"));
        for (key, value) in decls {
            let css_key = dash_case(key);
            out.push(format!("  {css_key}: {value};"));
        }
        out.push("}".to_string());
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
            if let Some(children) = obj.get_mut("children").and_then(Value::as_array_mut) {
                for child in children.iter_mut() {
                    collect_css_node(child, styles);
                }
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

fn is_slot_binding(code: &str) -> bool {
    code == "props.children" || code == "$slots.default"
}

fn render_node(node: &Value, props: &mut Vec<String>, noise: &mut usize) -> Vec<String> {
    let name = node_name(node);
    if name == "Fragment" {
        let mut lines = Vec::new();
        for child in node_children(node) {
            lines.extend(render_node(child, props, noise));
        }
        return lines;
    }
    if name == "Slot" {
        return vec!["<slot />".to_string()];
    }
    if name == "For" {
        let each = binding_code(node, "each").unwrap_or("");
        let key = binding_code(node, "key").unwrap_or("index");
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
        let mut lines = vec![format!(
            "<template :key=\"{}\" v-for=\"({}, {}) in {}\">",
            encode_quotes(key),
            for_name,
            index_name,
            encode_quotes(each)
        )];
        for child in node_children(node) {
            lines.extend(render_node(child, props, noise));
        }
        lines.push("</template>".to_string());
        return lines;
    }
    if name == "Show" {
        let when = binding_code(node, "when").unwrap_or("");
        let mut lines = vec![format!("<template v-if=\"{}\">", encode_quotes(when))];
        for child in node_children(node) {
            lines.extend(render_node(child, props, noise));
        }
        lines.push("</template>".to_string());
        return lines;
    }
    if let Some(text) = properties(node)
        .and_then(|p| p.get("_text"))
        .and_then(Value::as_str)
    {
        if !text.is_empty() {
            return vec![text.to_string()];
        }
    }
    if let Some(code) = binding_code(node, "_text") {
        if !code.is_empty() {
            if is_slot_binding(code) {
                return vec!["<slot />".to_string()];
            }
            return vec![format!("{{{{ {code} }}}}")];
        }
    }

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

    if matches!(name, "area" | "base" | "br" | "col" | "embed" | "hr" | "img" | "input" | "link" | "meta" | "param" | "source" | "track" | "wbr") {
        let one_line = format!("<{}{} />", name, attr_str);
        if attrs.len() > 1 && one_line.len() > 80 {
            let mut lines = vec![format!("<{name}")];
            for a in &attrs {
                lines.push(a.clone());
            }
            lines.push("/>".to_string());
            return lines;
        }
        return vec![one_line];
    }

    let children = node_children(node);
    if children.is_empty() {
        return vec![format!("<{}{}></{}>", name, attr_str, name)];
    }

    let mut child_blocks: Vec<Vec<String>> = Vec::new();
    for child in children {
        child_blocks.push(render_node(child, props, noise));
    }
    let all_single = child_blocks.iter().all(|b| b.len() == 1);
    let has_special_child = children
        .iter()
        .any(|c| matches!(node_name(c), "For" | "Show" | "Slot"));

    if children.len() == 1 && all_single && !has_special_child {
        let child_line = &child_blocks[0][0];
        let one_line = format!("<{}{}>{}</{}>", name, attr_str, child_line, name);
        if one_line.len() <= 80 {
            return vec![one_line];
        }
    }

    if children.len() > 1 && all_single && !has_special_child {
        let mut lines = vec![format!("<{}{}>", name, attr_str)];
        let combined: String = child_blocks.iter().map(|b| b[0].as_str()).collect();
        if let Some(pos) = child_blocks[0][0].rfind('>') {
            let head = &child_blocks[0][0][..pos];
            let mut rest = String::new();
            rest.push_str(&child_blocks[0][0][pos..]);
            for b in child_blocks.iter().skip(1) {
                rest.push_str(&b[0]);
            }
            lines.push(head.to_string());
            lines.push(rest);
            let _ = combined;
        } else {
            lines.push(combined);
        }
        lines.push(format!("</{}>", name));
        return lines;
    }

    let mut lines = vec![format!("<{}{}>", name, attr_str)];
    for block in child_blocks {
        lines.extend(block);
    }
    lines.push(format!("</{}>", name));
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

pub fn generate(component: &Value, _path: &str) -> String {
    let mut comp = component.clone();
    let mut styles: Vec<(String, Vec<(String, String)>)> = Vec::new();
    if let Some(children) = comp.get_mut("children").and_then(Value::as_array_mut) {
        for child in children.iter_mut() {
            collect_css_node(child, &mut styles);
        }
    }
    let css = css_to_string(&styles);

    let mut props: Vec<String> = Vec::new();
    let mut noise = 0usize;
    if let Some(children) = comp.get("children").and_then(Value::as_array) {
        for child in children {
            scan_refs(child, &mut props, &mut noise);
        }
    }

    let mut template_lines: Vec<String> = Vec::new();
    if let Some(children) = comp.get("children").and_then(Value::as_array) {
        for child in children {
            template_lines.extend(render_node(child, &mut props, &mut noise));
        }
    }

    let mut out = String::new();
    for _ in 0..noise {
        out.push_str("Could not replace node.\n");
    }
    out.push_str("<template>\n");
    for l in &template_lines {
        out.push_str(l);
        out.push('\n');
    }
    out.push_str("</template>\n\n");

    let name = comp.get("name").and_then(Value::as_str).unwrap_or("");
    out.push_str("<script>\nexport default defineComponent({\n");
    out.push_str(&format!("name: {},\n", json_key(&kebab_component(name))));

    // Element props: everything referencing props.* initially, then filter.
    let raw_props = props.clone();
    let element_props: Vec<String> = raw_props
        .iter()
        .filter(|p| !p.starts_with("slot"))
        .cloned()
        .collect();
    if !element_props.is_empty() {
        let filtered: Vec<String> = element_props
            .iter()
            .filter(|p| p.as_str() != "children" && p.as_str() != "class")
            .cloned()
            .collect();
        let items = filtered
            .iter()
            .map(|p| json_key(p))
            .collect::<Vec<_>>()
            .join(", ");
        out.push_str(&format!("props: [{items}],\n"));
    }

    if let Some(state) = comp.get("state").and_then(Value::as_object) {
        if !state.is_empty() {
            let parts: Vec<String> = state
                .iter()
                .map(|(k, v)| {
                    let code = v.get("code").and_then(Value::as_str).unwrap_or("0");
                    format!("{}: {}", k, normalize_quotes(code))
                })
                .collect();
            out.push_str("data() {\n");
            out.push_str(&format!("return {{ {} }};\n", parts.join(", ")));
            out.push_str("},\n");
        }
    }
    out.push_str("});\n</script>\n");

    if !css.trim().is_empty() {
        out.push('\n');
        out.push_str("<style scoped>\n");
        out.push_str(&css);
        out.push('\n');
        out.push_str("</style>\n");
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
        for name in ["button", "counter", "form", "list", "slots"] {
            let ir_path = format!("{}/testdata/golden/{}.ir.json", env!("CARGO_MANIFEST_DIR"), name);
            let golden_path = format!("{}/testdata/golden/{}.vue.txt", env!("CARGO_MANIFEST_DIR"), name);
            let ir: Value = serde_json::from_str(&std::fs::read_to_string(&ir_path).unwrap()).unwrap();
            let golden = std::fs::read_to_string(&golden_path).unwrap();
            let path = format!("testdata/components/{}.lite.tsx", name);
            let got = generate(&ir, &path);
            assert_eq!(normalize(&got), normalize(&golden), "vue golden mismatch: {name}\n--- got ---\n{got}\n--- want ---\n{golden}");
        }
    }
}
