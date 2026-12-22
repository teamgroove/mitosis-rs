//! IR → Qwik.
use serde_json::{Map, Value};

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

fn state_entries(component: &Value) -> Vec<(String, String, String)> {
    let mut entries = Vec::new();
    if let Some(state) = component.get("state").and_then(Value::as_object) {
        for (key, val) in state {
            let kind = val
                .get("type")
                .and_then(Value::as_str)
                .unwrap_or("property")
                .to_string();
            let code = val.get("code").and_then(Value::as_str).unwrap_or("0");
            entries.push((key.clone(), kind, code.to_string()));
        }
    }
    entries
}

pub fn generate(
    component: &Value,
    _path: &str,
    _options: super::Options,
) -> Result<String, String> {
    let name = component
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or("Component");
    let state = state_entries(component);
    let has_state = state.iter().any(|(_, kind, _)| kind == "property" || kind == "normal");

    let mut imports = vec!["Fragment", "component$", "h"];
    if has_state {
        imports.push("useStore");
    }

    let mut out = String::new();
    out.push_str(&format!(
        "import {{ {} }} from \"@builder.io/qwik\";\n\n",
        imports.join(", ")
    ));
    out.push_str(&format!(
        "export const {name} = component$((props) => {{\n"
    ));
    if has_state {
        let props: Vec<String> = state
            .iter()
            .filter(|(_, kind, _)| kind == "property" || kind == "normal")
            .map(|(key, _, code)| format!("{key}: {}", normalize_quotes(code)))
            .collect();
        out.push_str(&format!("  const state = useStore({{ {} }});\n\n", props.join(", ")));
    }
    out.push_str("  return <div></div>;\n});\n\n");
    out.push_str(&format!("export default {name};\n"));
    Ok(out)
}

