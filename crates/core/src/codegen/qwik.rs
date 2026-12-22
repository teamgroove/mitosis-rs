//! IR → Qwik.
use serde_json::Value;

pub fn generate(
    component: &Value,
    _path: &str,
    _options: super::Options,
) -> Result<String, String> {
    let name = component
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or("Component");

    let mut out = String::new();
    out.push_str("import { Fragment, component$, h } from \"@builder.io/qwik\";\n\n");
    out.push_str(&format!(
        "export const {name} = component$((props) => {{\n  return <div></div>;\n}});\n\nexport default {name};\n"
    ));
    Ok(out)
}
