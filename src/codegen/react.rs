//! IR → React. Gehört Lane B.
//!
//! Referenz: testdata/golden/<name>.react.txt — dort steht, was herauskommen muss.
//! Solange der IR-Builder (Lane E) nicht liefert, arbeitet dieser Generator gegen
//! die Golden-JSONs direkt.
use serde_json::Value;

pub fn generate(_component: &Value, _path: &str) -> String {
    unimplemented!("react-Generator (Lane B)")
}
