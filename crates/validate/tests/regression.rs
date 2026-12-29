//! Regression test for the historic codegen bug `+ =`.
//!
//! Text comparisons could mark two identically wrong outputs as green.
//! The validity gate must reject exactly such outputs.

use mitosis_rs_validate::{TARGETS, validate_html, validate_js, validate_output};

#[test]
fn historical_regression_plus_equals_is_rejected() {
    let kaputt = "export default function Counter() {\n  const s = { n: 0 };\n  s.n + = 1;\n  return <div>{s.n}</div>;\n}\n";
    let fehler = validate_js(kaputt).expect_err("`s.n + = 1` must be detected as invalid");
    assert!(!fehler.is_empty(), "expected at least one oxc diagnostic");
    assert!(
        fehler.iter().any(|m| m.to_lowercase().contains("unexpected")
            || m.to_lowercase().contains("token")
            || m.to_lowercase().contains("expect")),
        "unexpected diagnostic: {fehler:?}"
    );
}

#[test]
fn valid_jsx_with_plus_equals_is_accepted() {
    let gueltig = "export default function Counter() {\n  const s = { n: 0 };\n  s.n += 1;\n  return <div>{s.n}</div>;\n}\n";
    assert_eq!(validate_js(gueltig), Ok(()));
}

#[test]
fn targets_match_core_codegen_list() {
    assert_eq!(TARGETS, mitosis_rs_core::codegen::TARGETS);
    assert_eq!(TARGETS.len(), 21);
    for target in ["alpine", "liquid", "mitosis", "swift", "template"] {
        assert!(TARGETS.contains(&target), "missing target {target}");
    }
}

#[test]
fn unknown_target_is_reported() {
    let errors = validate_output("no-such-target", "", "x")
        .expect_err("unknown targets must not be silently accepted");
    assert_eq!(errors, vec!["no validity check for target no-such-target".to_string()]);
}

#[test]
fn html_structure_is_checked() {
    assert_eq!(
        validate_html("<div><span>ok</span><input type=\"text\"><script>if (a < b) {}</script></div>"),
        Ok(())
    );
    assert!(validate_html("<div><span></div>").is_err());
    assert!(validate_html("<div><template></template></div>").is_err());
    assert!(validate_html("<div><Show when={x} /></div>").is_err());
}
