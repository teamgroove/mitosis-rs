//! IR → Zielcode. Dispatch gehört hierher, die Generatoren in die Nachbardateien.
//!
//! Naht: `generate(target, &component, path) -> Result<String, String>`
pub mod html;
pub mod react;
pub mod solid;
pub mod svelte;
pub mod vue;

use serde_json::Value;

pub fn generate(target: &str, component: &Value, path: &str) -> Result<String, String> {
    match target {
        "react" => Ok(react::generate(component, path)),
        "svelte" => Ok(svelte::generate(component, path)),
        "vue" => Ok(vue::generate(component, path)),
        "html" => Ok(html::generate(component, path)),
        "solid" => Ok(solid::generate(component, path)),
        other => Err(format!(
            "unbekanntes Ziel: {other} (bekannt: react, svelte, vue, html, solid)"
        )),
    }
}
