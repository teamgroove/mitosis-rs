//! AST → Mitosis-IR. Gehört Lane E.
//!
//! Naht: `build(&source) -> Result<serde_json::Value, String>`
//! Der Rückgabewert muss strukturell dem entsprechen, was Mitosis' parseJsx
//! liefert (siehe testdata/golden/*.ir.json). Reihenfolge der Schlüssel ist
//! egal, zusätzliche Felder sind ein Fehler.
use serde_json::Value;

pub fn build(_source: &str) -> Result<Value, String> {
    Err("IR-Builder noch nicht implementiert (Lane E)".to_string())
}
