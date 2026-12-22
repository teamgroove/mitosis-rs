//! Gemessene Testvektoren für Nicht-Mitosis-JS/TS-Dateien.
//!
//! Die Erwartungen unter `testdata/transpile/**` stammen byte-genau aus der
//! Original-CLI (`mitosis build`, esbuild/Babel). Der Projekt-Build muss für
//! jede Eingabe exakt dieselbe Ausgabe schreiben.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_mitosis-rs-build")
}

fn vector_dir(case: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join("testdata/transpile")
        .join(case)
}

fn temp_dir(case: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "mitosis-rs-transpile-{}-{case}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("temp dir anlegen");
    dir
}

fn check_case(case: &str) {
    let vector = vector_dir(case);
    let (input_name, input_path) = if vector.join("input.ts").is_file() {
        ("input.ts", vector.join("input.ts"))
    } else {
        ("input.js", vector.join("input.js"))
    };
    let source = fs::read(&input_path).expect("eingabe lesen");
    let expected = fs::read(vector.join("expected.js")).expect("erwartung lesen");

    let dir = temp_dir(case);
    fs::create_dir_all(dir.join("src")).expect("src anlegen");
    fs::write(
        dir.join("mitosis.config.json"),
        r#"{"files":"src/**/*","targets":["react"],"dest":"dist"}"#,
    )
    .expect("config schreiben");
    // Der Build bricht ohne Mitosis-Komponente ab, auch wenn nur die
    // Nicht-Mitosis-Datei geprüft werden soll.
    fs::write(
        dir.join("src/comp.lite.tsx"),
        "export default function Comp(props) { return <div>{props.x}</div>; }\n",
    )
    .expect("komponente schreiben");
    fs::write(dir.join("src").join(input_name), &source).expect("eingabe schreiben");

    let output = Command::new(bin())
        .current_dir(&dir)
        .output()
        .expect("build starten");
    assert!(
        output.status.success(),
        "{case}: status {:?}\nstderr: {}",
        output.status,
        String::from_utf8_lossy(&output.stderr)
    );

    let actual = fs::read(dir.join("dist/react/src/input.js")).unwrap_or_else(|err| {
        panic!(
            "{case}: ausgabe fehlt ({err})\nstdout: {}\nstderr: {}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        )
    });
    assert_eq!(
        String::from_utf8_lossy(&actual),
        String::from_utf8_lossy(&expected),
        "{case}: ausgabe weicht von der Original-CLI ab"
    );
    assert_eq!(actual, expected, "{case}: nicht byte-gleich");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn arrow_and_fn() {
    check_case("arrow_and_fn");
}

#[test]
fn async_await() {
    check_case("async_await");
}

#[test]
fn class_typed() {
    check_case("class_typed");
}

#[test]
fn default_fn() {
    check_case("default_fn");
}

#[test]
fn export_const() {
    check_case("export_const");
}

#[test]
fn generics() {
    check_case("generics");
}

#[test]
fn interface_obj() {
    check_case("interface_obj");
}

#[test]
fn mixed() {
    check_case("mixed");
}

#[test]
fn plain() {
    check_case("plain");
}

#[test]
fn all_vectors_are_covered() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join("testdata/transpile");
    let mut cases: Vec<String> = fs::read_dir(&root)
        .expect("vektoren lesen")
        .flatten()
        .filter(|entry| entry.path().is_dir())
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    cases.sort();
    assert_eq!(
        cases,
        vec![
            "arrow_and_fn",
            "async_await",
            "class_typed",
            "default_fn",
            "export_const",
            "generics",
            "interface_obj",
            "mixed",
            "plain",
        ]
    );
}
