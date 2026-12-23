//! Generator für `customElement` — noch nicht implementiert.
//!
//! Diese Datei gehört genau einer Lane. Dispatch, Zielliste und Testharness sind bereits
//! verdrahtet (siehe `mod.rs`, `TARGETS` in CLI/Component, `scripts/challenges.py`).
use serde_json::Value;

pub fn generate(
    _component: &Value,
    _path: &str,
    _options: super::Options,
) -> Result<String, String> {
    Err("Ziel customElement ist noch nicht implementiert".to_string())
}
