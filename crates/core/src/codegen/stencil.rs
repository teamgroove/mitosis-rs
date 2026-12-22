//! Generator für stencil — noch nicht implementiert.
//!
//! Diese Datei gehört genau einer Lane. Alles, was zum Anmelden des Ziels nötig ist
//! (Dispatch in `mod.rs`, Zielliste, Testharness), ist bereits vorhanden. Hier entsteht
//! die Übersetzung von IR nach stencil.
use serde_json::Value;

pub fn generate(
    _component: &Value,
    _path: &str,
    _options: super::Options,
) -> Result<String, String> {
    Err("Ziel stencil ist noch nicht implementiert".to_string())
}
