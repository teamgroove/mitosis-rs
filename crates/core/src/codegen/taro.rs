//! IR → Taro.
//!
//! Taro nutzt denselben Renderer wie React; zuvor werden Knoten auf die
//! `@tarojs/components`-Tags abgebildet und `class`/`className` entfernt.
use serde_json::{Value, json};

pub fn generate(
    component: &Value,
    path: &str,
    options: super::Options,
) -> Result<String, String> {
    let mut json = component.clone();
    let needs_client = has_client_state(&json);
    apply_taro_plugin(&mut json);
    if options.modern {
        rewrite_imports(&mut json);
    }
    let mut out = super::react::generate(&json, path, options);
    if !options.modern && !needs_client && out.starts_with("\"use client\";\n") {
        out = out["\"use client\";\n".len()..].to_string();
    }
    Ok(out)
}

fn has_client_state(component: &Value) -> bool {
    let non_empty_object = |key: &str| {
        component
            .get(key)
            .and_then(Value::as_object)
            .is_some_and(|m| !m.is_empty())
    };
    if non_empty_object("state") || non_empty_object("refs") {
        return true;
    }
    if let Some(context) = component.get("context").and_then(Value::as_object) {
        for key in ["get", "set"] {
            if context
                .get(key)
                .and_then(Value::as_object)
                .is_some_and(|m| !m.is_empty())
            {
                return true;
            }
        }
    }
    if let Some(hooks) = component.get("hooks").and_then(Value::as_object)
        && (hooks
            .get("onMount")
            .and_then(Value::as_array)
            .is_some_and(|a| !a.is_empty())
            || hooks
                .get("onUpdate")
                .and_then(Value::as_array)
                .is_some_and(|a| !a.is_empty())
            || hooks
                .get("onUnMount")
                .and_then(|v| v.get("code"))
                .and_then(Value::as_str)
                .is_some_and(|s| !s.is_empty()))
    {
        return true;
    }
    false
}

fn rewrite_imports(json: &mut Value) {
    if let Some(imports) = json.get_mut("imports").and_then(Value::as_array_mut) {
        for import in imports {
            if let Some(obj) = import.as_object_mut()
                && let Some(raw) = obj.get("path").and_then(Value::as_str)
            {
                let rewritten = super::rewrite_import_path(raw, "taro", true);
                obj.insert("path".to_string(), Value::String(rewritten));
            }
        }
    }
}

fn apply_taro_plugin(json: &mut Value) {
    if !json.get("imports").is_some_and(Value::is_array) {
        json["imports"] = Value::Array(Vec::new());
    }
    let import = json!({
        "path": "@tarojs/components",
        "imports": {},
    });
    if let Some(imports) = json.get_mut("imports").and_then(Value::as_array_mut) {
        imports.push(import);
    }
    let mut added: Vec<String> = Vec::new();
    if let Some(children) = json.get_mut("children").and_then(Value::as_array_mut) {
        for child in children {
            transform_node(child, &mut added);
        }
    }
    if let Some(imports) = json.get_mut("imports").and_then(Value::as_array_mut)
        && let Some(entry) = imports.iter_mut().rev().find(|i| {
            i.get("path").and_then(Value::as_str) == Some("@tarojs/components")
        })
        && let Some(map) = entry.get_mut("imports").and_then(Value::as_object_mut)
    {
        for name in added {
            map.insert(name.clone(), Value::String(name));
        }
    }
}

fn add_component(added: &mut Vec<String>, name: &str) {
    if !added.iter().any(|n| n == name) {
        added.push(name.to_string());
    }
}

fn transform_node(node: &mut Value, added: &mut Vec<String>) {
    let Some(obj) = node.as_object_mut() else {
        return;
    };
    let name = obj
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();

    let mapped = match name.as_str() {
        "span" => Some(("Text", "div")),
        "button" => Some(("Button", "Button")),
        "input" => Some(("Input", "Input")),
        "img" => Some(("Image", "Image")),
        "form" => Some(("Form", "Form")),
        "textarea" => Some(("Textarea", "Textarea")),
        _ => None,
    };

    let has_text = obj
        .get("properties")
        .and_then(Value::as_object)
        .and_then(|p| p.get("_text"))
        .and_then(Value::as_str)
        .is_some_and(|s| !s.trim().is_empty())
        || obj
            .get("bindings")
            .and_then(Value::as_object)
            .and_then(|b| b.get("_text"))
            .and_then(|b| b.get("code"))
            .and_then(Value::as_str)
            .is_some_and(|s| !s.trim().is_empty());

    if let Some((import_name, node_name)) = mapped {
        add_component(added, import_name);
        obj.insert("name".to_string(), Value::String(node_name.to_string()));
    } else if !name.is_empty() && name.to_lowercase() == name {
        add_component(added, "View");
        obj.insert("name".to_string(), Value::String("View".to_string()));
    }

    if has_text {
        add_component(added, "Text");
        obj.insert("name".to_string(), Value::String("Text".to_string()));
    }

    if let Some(props) = obj.get_mut("properties").and_then(Value::as_object_mut) {
        props.remove("class");
        props.remove("className");
    }
    if let Some(bindings) = obj.get_mut("bindings").and_then(Value::as_object_mut) {
        bindings.remove("class");
        bindings.remove("className");
    }

    if let Some(children) = obj.get_mut("children").and_then(Value::as_array_mut) {
        for child in children {
            transform_node(child, added);
        }
    }
}
