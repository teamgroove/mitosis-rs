//! Prop types → TypeScript declarations.
//!
//! One place for "IR prop type becomes TypeScript syntax", shared by every target that
//! emits a `.d.ts` sidecar (Phase 1: React). The vocabulary is [`crate::ir::PropType`];
//! anything it cannot express is `any`, never a guess.
//!
//! The emitted declaration is deliberately free of React type imports: it declares the
//! component as a function with one props parameter, which is exactly what a consumer's
//! JSX checks against, and keeps the file checkable with a bare `tsc --noEmit`.
use serde_json::Value;

use crate::ir::{PropType, Types};

/// Renders one prop type as TypeScript syntax.
pub fn render_prop_type(ty: &PropType) -> String {
    match ty {
        PropType::String => "string".to_string(),
        PropType::Number => "number".to_string(),
        PropType::Boolean => "boolean".to_string(),
        PropType::Function => "(...args: any[]) => any".to_string(),
        // We know it is rendered content, we do not model React's node union here.
        PropType::Node => "unknown".to_string(),
        PropType::Array(element) => {
            let inner = render_prop_type(element);
            if inner.contains(" | ") {
                format!("({inner})[]")
            } else {
                format!("{inner}[]")
            }
        }
        PropType::Object => "Record<string, unknown>".to_string(),
        PropType::Literal(values) => {
            if values.is_empty() {
                "any".to_string()
            } else {
                values.join(" | ")
            }
        }
        PropType::Ref => "{ current: any }".to_string(),
        PropType::Any => "any".to_string(),
    }
}

/// Reads the `types` member of an IR component back into [`Types`].
///
/// The builder writes it; codegen may have received the component as JSON (CLI, project
/// build, wasm), so the same typed view is reconstructed here instead of three
/// hand-written `Value` walks.
pub fn types_of(component: &Value) -> Option<Types> {
    serde_json::from_value(component.get("types")?.clone()).ok()
}

fn component_name(component: &Value) -> String {
    let raw = component
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or("Component");
    let mut out = String::with_capacity(raw.len());
    for (index, c) in raw.chars().enumerate() {
        let valid = c.is_ascii_alphanumeric() || c == '_' || c == '$';
        if index == 0 && !(c.is_ascii_alphabetic() || c == '_' || c == '$') {
            out.push('_');
        }
        if valid {
            out.push(c);
        } else {
            out.push('_');
        }
    }
    if out.is_empty() {
        "Component".to_string()
    } else {
        out
    }
}

fn is_valid_identifier(name: &str) -> bool {
    let mut chars = name.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    (first.is_ascii_alphabetic() || first == '_' || first == '$')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '$')
}

fn prop_key(name: &str) -> String {
    if is_valid_identifier(name) {
        name.to_string()
    } else {
        format!("\"{}\"", name.replace('\\', "\\\\").replace('"', "\\\""))
    }
}

fn source_file(path: &str) -> String {
    path.rsplit(['/', '\\']).next().unwrap_or(path).to_string()
}

/// The interface name a component's props get: `Card` → `CardProps`.
pub fn props_type_name(component: &Value) -> String {
    format!("{}Props", component_name(component))
}

/// Field lines (`  name?: type;`) for a component's declared props.
fn prop_field_lines(component: &Value) -> Vec<String> {
    let Some(types) = types_of(component).filter(|types| !types.props.is_empty()) else {
        return Vec::new();
    };
    types
        .props
        .iter()
        .map(|(prop_name, field)| {
            let optional = if field.optional { "?" } else { "" };
            format!(
                "  {}{optional}: {};",
                prop_key(prop_name),
                render_prop_type(&field.ty)
            )
        })
        .collect()
}

/// Field lines for the Angular sidecar: only the props the emitted Angular class
/// exposes as `@Input()` members. `@Output()` event emitters and `children` are not
/// class fields on the component, so the sidecar must not invent them as props.
fn angular_prop_field_lines(component: &Value) -> Vec<String> {
    let Some(types) = types_of(component).filter(|types| !types.props.is_empty()) else {
        return Vec::new();
    };
    let (inputs, _) = super::angular::collect_props(component);
    let defaults = component.get("defaultProps").and_then(Value::as_object);
    inputs
        .iter()
        .map(|prop_name| {
            let (ty, optional) = match types.props.get(prop_name) {
                Some(field) => (render_prop_type(&field.ty), field.optional),
                None => ("any".to_string(), false),
            };
            let optional =
                optional && !defaults.is_some_and(|defaults| defaults.contains_key(prop_name));
            let optional_mark = if optional { "?" } else { "" };
            format!("  {}{optional_mark}: {ty};", prop_key(prop_name))
        })
        .collect()
}

/// The Angular sidecar interface: only the `@Input()` props of the emitted class.
fn angular_props_interface(component: &Value) -> Option<String> {
    let fields = angular_prop_field_lines(component);
    if fields.is_empty() {
        return None;
    }
    let mut body = format!("interface {} {{\n", props_type_name(component));
    for field in fields {
        body.push_str(&field);
        body.push('\n');
    }
    body.push_str("}\n");
    Some(body)
}

/// One declared prop's rendered TypeScript type and whether it is optional.
pub fn declared_prop_type(component: &Value, name: &str) -> Option<(String, bool)> {
    let types = types_of(component)?;
    let field = types.props.get(name)?;
    Some((render_prop_type(&field.ty), field.optional))
}

/// Type annotation for an optional prop that has no default value.
/// `any` stays `any`; a function type needs parentheses before the union.
pub fn optional_prop_type(ty: &str) -> String {
    if ty == "any" {
        "any".to_string()
    } else if ty.contains("=>") || ty.contains(" | ") {
        format!("({ty}) | undefined")
    } else {
        format!("{ty} | undefined")
    }
}

/// The interface body for a component's declared props, ready to inline into a
/// `.tsx` component. `None` when the component declares no props.
pub fn props_interface(component: &Value) -> Option<String> {
    let fields = prop_field_lines(component);
    if fields.is_empty() {
        return None;
    }
    let mut body = format!("interface {} {{\n", props_type_name(component));
    for field in fields {
        body.push_str(&field);
        body.push('\n');
    }
    body.push_str("}\n");
    Some(body)
}

/// What the emitted TypeScript component annotates its props parameter with.
///
/// Declared props use the interface from [`props_interface`]; a component without a
/// prop declaration gets `any`, the same honest answer the sidecar gives.
pub fn props_parameter_type(component: &Value) -> String {
    match props_interface(component) {
        Some(_) => props_type_name(component),
        None => "any".to_string(),
    }
}

fn is_forward_ref(component: &Value) -> bool {
    component
        .get("forwardRef")
        .and_then(Value::as_bool)
        .unwrap_or(false)
}

fn target_label(target: &str) -> &'static str {
    match target {
        "react" => "React",
        "solid" => "Solid",
        "vue" => "Vue",
        "svelte" => "Svelte",
        "angular" => "Angular",
        _ => "React",
    }
}

fn exported_contract(component: &Value, interface: Option<&str>) -> String {
    let props_type = props_type_name(component);
    match interface {
        Some(interface) => format!("export {interface}"),
        None => format!("export type {props_type} = any;\n"),
    }
}

/// The `.d.ts` sidecar for one component and target.
///
/// With a prop declaration: a `<Name>Props` interface plus the component's signature.
/// Without one: `any`, and the file header says so instead of inventing a shape.
/// React and Solid declare a function
/// component, Vue a `DefineComponent`, Svelte a component class and Angular a
/// class whose fields carry the `@Input()` props (outputs and children are omitted,
/// matching the emitted class).
pub fn emit_declaration_for(target: &str, component: &Value, path: &str) -> String {
    let name = component_name(component);
    let file = source_file(path);
    let props_type = props_type_name(component);
    let interface = if target == "angular" {
        angular_props_interface(component)
    } else {
        props_interface(component)
    };

    let mut out = String::new();
    out.push_str("/**\n");
    out.push_str(&format!(
        " * Generated by mitosis-rs from {file} for the {} target.\n",
        target_label(target)
    ));
    match &interface {
        Some(_) => {
            out.push_str(
                " * Prop types come from the component's public prop declaration\n * (the props parameter annotation or useMetadata props).\n",
            );
        }
        None => {
            out.push_str(
                " * This component declares no props type, so its props are typed as `any`.\n",
            );
        }
    }
    if target == "angular" {
        out.push_str(
            " * Angular sidecar contract: inputs only; event outputs and child content are not class fields.\n",
        );
    }
    out.push_str(" */\n\n");

    match target {
        "vue" => {
            out.push_str("import type { DefineComponent } from \"vue\";\n\n");
            out.push_str(&exported_contract(component, interface.as_deref()));
            out.push_str(&format!(
                "\ndeclare const {name}: DefineComponent<{props_type}>;\nexport default {name};\n"
            ));
        }
        "svelte" => {
            out.push_str(&exported_contract(component, interface.as_deref()));
            out.push_str(&format!(
                "\nexport declare class {name} {{\n  $$prop_def: {props_type};\n  constructor(options: {{ target: Element; props: {props_type} }});\n  $set(props: Partial<{props_type}>): void;\n  $destroy(): void;\n}}\nexport default {name};\n"
            ));
        }
        "angular" => {
            out.push_str(&exported_contract(component, interface.as_deref()));
            out.push_str(&format!("\nexport declare class {name} {{\n"));
            for field in angular_prop_field_lines(component) {
                out.push_str(&field);
                out.push('\n');
            }
            out.push_str("}\n");
            out.push_str(&format!("export default {name};\n"));
        }
        _ => {
            let forward_ref = is_forward_ref(component);
            let ref_parameter = if forward_ref { ", ref?: any" } else { "" };
            out.push_str(&exported_contract(component, interface.as_deref()));
            out.push_str(&format!(
                "\nexport declare function {name}(props: {props_type}{ref_parameter}): any;\nexport default {name};\n"
            ));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ir::PropField;
    use serde_json::json;

    #[test]
    fn prop_types_render_as_typescript() {
        assert_eq!(render_prop_type(&PropType::String), "string");
        assert_eq!(render_prop_type(&PropType::Number), "number");
        assert_eq!(render_prop_type(&PropType::Boolean), "boolean");
        assert_eq!(
            render_prop_type(&PropType::Array(Box::new(PropType::String))),
            "string[]"
        );
        assert_eq!(
            render_prop_type(&PropType::Array(Box::new(PropType::Literal(vec![
                "\"a\"".to_string(),
                "\"b\"".to_string()
            ])))),
            "(\"a\" | \"b\")[]"
        );
        assert_eq!(
            render_prop_type(&PropType::Literal(vec!["1".to_string(), "2".to_string()])),
            "1 | 2"
        );
        assert_eq!(render_prop_type(&PropType::Object), "Record<string, unknown>");
        assert_eq!(render_prop_type(&PropType::Any), "any");
        assert_eq!(render_prop_type(&PropType::Node), "unknown");
        assert_eq!(render_prop_type(&PropType::Ref), "{ current: any }");
    }

    #[test]
    fn untyped_component_says_any_in_the_header() {
        let component = json!({ "name": "Plain" });
        let declaration = emit_declaration_for("react", &component, "src/plain.lite.tsx");
        assert!(
            declaration.contains("declares no props type, so its props are typed as `any`"),
            "{declaration}"
        );
        assert!(declaration.contains("export type PlainProps = any;"), "{declaration}");
        assert!(
            declaration.contains("export declare function Plain(props: PlainProps): any;"),
            "{declaration}"
        );
    }

    #[test]
    fn optional_props_and_quoting() {
        let component = json!({
            "name": "Card",
            "types": {
                "props": {
                    "title": { "type": { "kind": "string" } },
                    "count": { "type": { "kind": "number" }, "optional": true },
                    "data-role": { "type": { "kind": "string" } }
                }
            }
        });
        let declaration = emit_declaration_for("react", &component, "card.lite.tsx");
        assert!(declaration.contains("  title: string;"), "{declaration}");
        assert!(declaration.contains("  count?: number;"), "{declaration}");
        assert!(declaration.contains("  \"data-role\": string;"), "{declaration}");
    }

    #[test]
    fn types_round_trip_through_the_ir_value() {
        let types = Types {
            props: [(
                "count".to_string(),
                PropField {
                    ty: PropType::Number,
                    optional: true,
                },
            )]
            .into_iter()
            .collect(),
        };
        let component = json!({ "name": "X", "types": types });
        let read = types_of(&component).expect("types readable");
        assert_eq!(read, types);
    }
}
