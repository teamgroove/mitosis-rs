// Mitosis-IR als typisierte Strukturen — der Vertrag des ganzen Projekts.
//
// Lane A. Quelle der Wahrheit sind die Goldens unter testdata/golden/*.ir.json,
// erzeugt von Mitosis' eigenem parseJsx. Diese Datei bildet deren Form ab.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::BTreeMap;

/// MitosisComponent — Wurzel der IR.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Component {
    #[serde(rename = "@type")]
    pub r#type: String,
    pub name: String,
    pub imports: Vec<Value>,
    pub exports: Map<String, Value>,
    pub meta: Meta,
    pub refs: Map<String, Value>,
    pub state: BTreeMap<String, StateProperty>,
    pub context: Context,
    pub hooks: Hooks,
    pub inputs: Vec<Value>,
    pub children: Vec<Node>,
    pub sub_components: Vec<Value>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub style: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_props: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub types: Option<Value>,

    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// MitosisNode — ein Kind der Komponente.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Node {
    #[serde(rename = "@type")]
    pub r#type: String,
    pub name: String,
    pub properties: Map<String, Value>,
    pub bindings: BTreeMap<String, Binding>,
    pub children: Vec<Node>,
    pub meta: Meta,
    pub scope: Scope,

    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// MitosisBinding — eine Bindung an einem Node.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Binding {
    pub binding_type: String,
    pub code: String,
    pub r#type: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub arguments: Option<Vec<String>>,

    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// Eintrag in `Component.state` (Property, Getter, Setter, Function, …).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StateProperty {
    pub code: String,
    pub property_type: String,
    pub r#type: String,

    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// Freiform-Objekt mit Erhalt unbekannter Felder.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Meta {
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// Node-Scope (z. B. `forName` bei `For`).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Scope {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub for_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub index_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub collection_name: Option<String>,

    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// Context-Getter und -Setter.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Context {
    #[serde(default)]
    pub get: BTreeMap<String, Value>,
    #[serde(default)]
    pub set: BTreeMap<String, Value>,

    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// Lifecycle-Hooks der Komponente.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Hooks {
    #[serde(default)]
    pub on_event: Vec<Value>,
    #[serde(default)]
    pub on_mount: Vec<Value>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub on_update: Vec<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub on_un_mount: Option<Value>,

    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;

    fn roundtrip(file: &str) {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .join("testdata")
            .join("golden")
            .join(file);
        let text = fs::read_to_string(&path).expect("golden lesbar");
        let original: Value = serde_json::from_str(&text).expect("Golden ist JSON");
        let component: Component =
            serde_json::from_str(&text).expect("Golden parst zu Component");
        let value = serde_json::to_value(&component).expect("Component serialisierbar");
        assert_eq!(value, original, "Roundtrip weicht ab: {file}");
    }

    #[test]
    fn button_roundtrip() {
        roundtrip("button.ir.json");
    }

    #[test]
    fn counter_roundtrip() {
        roundtrip("counter.ir.json");
    }

    #[test]
    fn form_roundtrip() {
        roundtrip("form.ir.json");
    }

    #[test]
    fn list_roundtrip() {
        roundtrip("list.ir.json");
    }

    #[test]
    fn slots_roundtrip() {
        roundtrip("slots.ir.json");
    }
}
