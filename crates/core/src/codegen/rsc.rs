//! IR → React Server Components.
//!
//! For client components the output matches the React output (including
//! `"use client"`). Server components (without client traits or with
//! explicit `rsc.componentType: "server"`) lose hooks, refs, context
//! and ref bindings — like in the original transformation plugin.
use serde_json::Value;

pub fn generate(
    component: &Value,
    path: &str,
    options: super::Options,
) -> Result<String, String> {
    let server = is_server_component(component);
    let transformed = prepare_component(component);
    let mut out = super::react::generate(&transformed, path, options);
    if options.modern {
        // In RSC mode every interactive component needs the client directive;
        // React's modern mode otherwise omits it.
        if !server && !out.starts_with("\"use client\";") {
            out = format!("\"use client\";\n{out}");
        }
    } else if server && let Some(rest) = out.strip_prefix("\"use client\";\n") {
        // Some server components (e.g. with getter state) count as client in the React port
        // across the board; the original sets no directive here.
        out = rest.to_string();
    }
    Ok(out)
}

fn component_type(component: &Value) -> Option<&str> {
    component
        .get("meta")
        .and_then(|m| m.get("useMetadata"))
        .and_then(|m| m.get("rsc"))
        .and_then(|r| r.get("componentType"))
        .and_then(Value::as_str)
}

fn is_client_component(component: &Value) -> bool {
    if component
        .get("state")
        .and_then(Value::as_object)
        .is_some_and(|s| {
            s.values()
                .any(|v| v.get("type").and_then(Value::as_str).unwrap_or("property") == "property")
        })
    {
        return true;
    }
    if component
        .get("refs")
        .and_then(Value::as_object)
        .is_some_and(|r| !r.is_empty())
    {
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
    if let Some(hooks) = component.get("hooks").and_then(Value::as_object) {
        if hooks
            .get("onMount")
            .and_then(Value::as_array)
            .is_some_and(|a| !a.is_empty())
        {
            return true;
        }
        if hooks
            .get("onUpdate")
            .and_then(Value::as_array)
            .is_some_and(|a| !a.is_empty())
        {
            return true;
        }
        if hooks
            .get("onUnMount")
            .and_then(|v| v.get("code"))
            .and_then(Value::as_str)
            .is_some_and(|s| !s.is_empty())
        {
            return true;
        }
    }
    component
        .get("children")
        .and_then(Value::as_array)
        .is_some_and(|children| children.iter().any(node_has_event))
}

fn node_has_event(node: &Value) -> bool {
    if let Some(bindings) = node.get("bindings").and_then(Value::as_object)
        && bindings.keys().any(|k| is_event_name(k))
    {
        return true;
    }
    node.get("children")
        .and_then(Value::as_array)
        .is_some_and(|children| children.iter().any(node_has_event))
}

fn is_event_name(key: &str) -> bool {
    key.starts_with("on")
        && key
            .chars()
            .nth(2)
            .is_some_and(|c| c.is_ascii_uppercase())
}

fn is_server_component(component: &Value) -> bool {
    match component_type(component) {
        Some("server") => true,
        Some("client") => false,
        _ => !is_client_component(component),
    }
}

fn prepare_component(component: &Value) -> Value {
    if !is_server_component(component) {
        return component.clone();
    }
    let mut transformed = component.clone();
    if let Some(obj) = transformed.as_object_mut() {
        if let Some(hooks) = obj.get_mut("hooks").and_then(Value::as_object_mut) {
            hooks.insert("onMount".to_string(), Value::Array(Vec::new()));
            hooks.remove("onUnMount");
            hooks.remove("onUpdate");
        }
        obj.insert("refs".to_string(), Value::Object(Default::default()));
        if let Some(context) = obj.get_mut("context").and_then(Value::as_object_mut) {
            context.insert("get".to_string(), Value::Object(Default::default()));
            context.insert("set".to_string(), Value::Object(Default::default()));
        }
    }
    strip_ref_bindings(&mut transformed);
    transformed
}

fn strip_ref_bindings(value: &mut Value) {
    match value {
        Value::Object(map) => {
            if let Some(bindings) = map.get_mut("bindings").and_then(Value::as_object_mut) {
                bindings.remove("ref");
            }
            for val in map.values_mut() {
                strip_ref_bindings(val);
            }
        }
        Value::Array(items) => {
            for item in items {
                strip_ref_bindings(item);
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn counter_ir() -> Value {
        serde_json::from_str(include_str!(
            "../../../../testdata/golden/counter.ir.json"
        ))
        .unwrap()
    }

    #[test]
    fn compat_client_has_directive() {
        let out = generate(
            &counter_ir(),
            "counter.lite.tsx",
            crate::codegen::Options::COMPAT,
        )
        .unwrap();
        assert!(out.starts_with("\"use client\";\nimport * as React from \"react\";"));
    }

    #[test]
    fn compat_server_without_directive() {
        let component: Value = serde_json::json!({
            "name": "GetterOnly",
            "state": {
                "double": { "type": "getter", "code": "get double() { return 2; }" }
            },
            "context": { "get": {}, "set": {} },
            "hooks": { "onMount": [] },
            "children": [{ "name": "div", "properties": { "_text": "hi" }, "bindings": {}, "children": [] }]
        });
        let out = generate(
            &component,
            "getter.lite.tsx",
            crate::codegen::Options::COMPAT,
        )
        .unwrap();
        assert!(!out.starts_with("\"use client\";"));
    }

    #[test]
    fn modern_client_keeps_directive() {
        let out = generate(
            &counter_ir(),
            "counter.lite.tsx",
            crate::codegen::Options::MODERN,
        )
        .unwrap();
        assert!(out.starts_with("\"use client\";\n"));
    }

    #[test]
    fn use_metadata_server_component_skips_directive() {
        let component = crate::build(
            r#"import { onMount, useMetadata } from '@builder.io/mitosis';
useMetadata({ rsc: { componentType: 'server' } });
export default function MetaCard(props) {
  onMount(() => { console.log('mounted'); });
  return <div>{props.title}</div>;
}"#,
        )
        .unwrap();
        let out = generate(
            &component,
            "meta-card.lite.tsx",
            crate::codegen::Options::COMPAT,
        )
        .unwrap();
        assert!(!out.starts_with("\"use client\";"), "{out}");
    }
}
