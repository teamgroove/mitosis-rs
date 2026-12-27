//! `--emit-types`: the CLI interface for the `.d.ts` sidecar.
//!
//! Checked at the binary because that is the path a user takes; the generator itself
//! is covered by `crates/core/tests/type_emission.rs`.
use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_mitosis-rs")
}

fn fixture(name: &str) -> String {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join("testdata/typed")
        .join(name)
        .to_string_lossy()
        .into_owned()
}

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "mitosis-rs-cli-types-{}-{name}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

#[test]
fn emit_types_writes_the_sidecar_next_to_the_component() {
    let out = temp_dir("ok");
    let output = Command::new(bin())
        .args([
            "-t",
            "react",
            "--emit-types",
            "--out-dir",
            out.to_str().expect("utf8"),
            &fixture("card.lite.tsx"),
        ])
        .output()
        .expect("start cli");
    assert!(
        output.status.success(),
        "status {:?}: {}",
        output.status,
        String::from_utf8_lossy(&output.stderr)
    );

    let declaration = fs::read_to_string(out.join("card.d.ts")).expect("card.d.ts written");
    assert!(
        declaration.contains("export interface CardProps {"),
        "{declaration}"
    );
    assert!(
        declaration.contains("export declare function Card(props: CardProps): any;"),
        "{declaration}"
    );
    assert!(out.join("card.jsx").is_file());

    let _ = fs::remove_dir_all(&out);
}

#[test]
fn emit_types_requires_an_output_directory() {
    let output = Command::new(bin())
        .args(["-t", "react", "--emit-types", &fixture("card.lite.tsx")])
        .output()
        .expect("start cli");
    assert_eq!(output.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("--out-dir"), "stderr: {stderr}");
}

#[test]
fn emit_types_is_refused_in_compatibility_mode() {
    let out = temp_dir("compat");
    let output = Command::new(bin())
        .args([
            "--compat",
            "-t",
            "react",
            "--emit-types",
            "--out-dir",
            out.to_str().expect("utf8"),
            &fixture("card.lite.tsx"),
        ])
        .output()
        .expect("start cli");
    // Compatibility mode reproduces the original's exit code 1 for usage errors.
    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("--compat"), "stderr: {stderr}");
    assert!(!out.join("card.d.ts").exists());

    let _ = fs::remove_dir_all(&out);
}

#[test]
fn emit_types_names_a_target_that_cannot_emit_them() {
    let out = temp_dir("html");
    let output = Command::new(bin())
        .args([
            "-t",
            "html",
            "--emit-types",
            "--out-dir",
            out.to_str().expect("utf8"),
            &fixture("card.lite.tsx"),
        ])
        .output()
        .expect("start cli");
    assert_eq!(output.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("not implemented for target html"),
        "stderr: {stderr}"
    );
    assert!(
        stderr.contains("supported: react, solid, vue, svelte, angular"),
        "stderr: {stderr}"
    );
    assert!(!out.join("card.d.ts").exists());

    let _ = fs::remove_dir_all(&out);
}

#[test]
fn emit_types_works_for_all_five_targets() {
    let out = temp_dir("five-targets");
    for (target, extension) in [
        ("react", "jsx"),
        ("solid", "jsx"),
        ("vue", "vue"),
        ("svelte", "svelte"),
        ("angular", "ts"),
    ] {
        let dir = out.join(target);
        let output = Command::new(bin())
            .args([
                "-t",
                target,
                "--emit-types",
                "--out-dir",
                dir.to_str().expect("utf8"),
                &fixture("card.lite.tsx"),
            ])
            .output()
            .expect("start cli");
        assert!(
            output.status.success(),
            "{target} status {:?}: {}",
            output.status,
            String::from_utf8_lossy(&output.stderr)
        );

        let declaration = fs::read_to_string(dir.join("card.d.ts"))
            .unwrap_or_else(|e| panic!("{target} card.d.ts: {e}"));
        assert!(
            declaration.contains("export interface CardProps {"),
            "{target}: {declaration}"
        );
        assert!(
            declaration.contains(&format!("for the {} target.", {
                let mut chars = target.chars();
                let mut first = chars.next().unwrap().to_ascii_uppercase().to_string();
                first.push_str(chars.as_str());
                first
            })),
            "{target}: {declaration}"
        );
        let component =
            fs::read_to_string(dir.join(format!("card.{extension}"))).unwrap_or_else(|e| {
                panic!("{target} card.{extension}: {e}")
            });
        match target {
            "vue" => {
                assert!(component.contains("<script lang=\"ts\">"), "{component}");
                assert!(component.contains("defineProps<CardProps>();"), "{component}");
            }
            "svelte" => {
                assert!(component.contains("<script lang=\"ts\">"), "{component}");
                assert!(component.contains("export let title: string;"), "{component}");
            }
            "angular" => {
                assert!(component.contains("@Input() title!: string;"), "{component}");
                assert!(component.contains("@Output() onSelect = new EventEmitter<any>();"), "{component}");
            }
            _ => {}
        }
    }

    // An unsupported target writes neither a component nor a sidecar.
    let unsupported = out.join("html");
    let output = Command::new(bin())
        .args([
            "-t",
            "html",
            "--emit-types",
            "--out-dir",
            unsupported.to_str().expect("utf8"),
            &fixture("card.lite.tsx"),
        ])
        .output()
        .expect("start cli");
    assert_eq!(output.status.code(), Some(2));
    assert!(!unsupported.join("card.d.ts").exists());
    assert!(!unsupported.join("card.html").exists());

    let _ = fs::remove_dir_all(&out);
}
