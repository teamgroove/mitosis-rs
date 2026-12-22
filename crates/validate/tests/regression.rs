//! Regressions-Test für den historischen Codegen-Fehler `+ =`.
//!
//! Textvergleiche konnten zwei identisch falsche Ausgaben als grün werten.
//! Das Gültigkeits-Gate muss genau solche Ausgaben ablehnen.

use mitosis_rs_validate::{validate_html, validate_js};

#[test]
fn historische_regression_plus_equals_wird_abgelehnt() {
    let kaputt = "export default function Counter() {\n  const s = { n: 0 };\n  s.n + = 1;\n  return <div>{s.n}</div>;\n}\n";
    let fehler = validate_js(kaputt).expect_err("`s.n + = 1` muss als ungültig erkannt werden");
    assert!(!fehler.is_empty(), "mindestens eine oxc-Diagnose erwartet");
    assert!(
        fehler.iter().any(|m| m.to_lowercase().contains("unexpected")
            || m.to_lowercase().contains("token")
            || m.to_lowercase().contains("expect")),
        "unerwartete Diagnose: {fehler:?}"
    );
}

#[test]
fn gueltiges_jsx_mit_plus_gleich_wird_akzeptiert() {
    let gueltig = "export default function Counter() {\n  const s = { n: 0 };\n  s.n += 1;\n  return <div>{s.n}</div>;\n}\n";
    assert_eq!(validate_js(gueltig), Ok(()));
}

#[test]
fn html_struktur_wird_geprueft() {
    assert_eq!(
        validate_html("<div><span>ok</span><input type=\"text\"><script>if (a < b) {}</script></div>"),
        Ok(())
    );
    assert!(validate_html("<div><span></div>").is_err());
    assert!(validate_html("<div><template></template></div>").is_err());
    assert!(validate_html("<div><Show when={x} /></div>").is_err());
}
