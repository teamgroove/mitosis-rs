//! Generator für `customElement` — teilt sich die Implementierung mit `webcomponent`.
//!
//! Diese Datei gehört genau einer Lane. Dispatch, Zielliste und Testharness sind bereits
//! verdrahtet (siehe `mod.rs`, `TARGETS` in CLI/Component, `scripts/challenges.py`).
use serde_json::Value;

pub fn generate(
    component: &Value,
    path: &str,
    options: super::Options,
) -> Result<String, String> {
    super::webcomponent::generate(component, path, options)
}
