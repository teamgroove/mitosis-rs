use std::io::Write;
use std::process::{Command, Stdio};

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_mitosis-rs")
}

fn run_stdin(args: &[&str], input: &str) -> std::process::Output {
    let mut child = Command::new(bin())
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("binary starten");
    child
        .stdin
        .take()
        .expect("stdin")
        .write_all(input.as_bytes())
        .expect("stdin schreiben");
    child.wait_with_output().expect("binary warten")
}

#[test]
fn list_lists_all_targets_and_exits_zero() {
    let output = Command::new(bin()).arg("--list").output().expect("starten");
    assert!(output.status.success(), "status: {:?}", output.status);
    assert_eq!(output.status.code(), Some(0));
    let stdout = String::from_utf8_lossy(&output.stdout);
    for target in ["react", "svelte", "vue", "html", "solid"] {
        assert!(
            stdout.lines().any(|line| line.trim() == target),
            "Ziel {target} fehlt in: {stdout}"
        );
    }
}

#[test]
fn help_exits_zero_and_shows_usage() {
    let output = Command::new(bin()).arg("--help").output().expect("starten");
    assert!(output.status.success(), "status: {:?}", output.status);
    assert_eq!(output.status.code(), Some(0));
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("Usage"));
    assert!(stdout.contains("--emit-ir"));
    assert!(stdout.contains("--out-dir"));
    assert!(stdout.contains("-t, --to"));
}

#[test]
fn missing_target_value_exits_2() {
    for flag in ["-t", "--to"] {
        let output = Command::new(bin()).arg(flag).output().expect("starten");
        assert_eq!(
            output.status.code(),
            Some(2),
            "flag {flag}: status {:?}",
            output.status
        );
        assert!(!output.stderr.is_empty());
    }
}

#[test]
fn unknown_option_exits_2() {
    let output = Command::new(bin())
        .arg("--gibt-es-nicht")
        .output()
        .expect("starten");
    assert_eq!(output.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("unbekannte Option"));
}

#[test]
fn unknown_target_exits_2() {
    let output = Command::new(bin())
        .args(["-t", "gibtsnicht"])
        .output()
        .expect("starten");
    assert_eq!(output.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("unbekanntes Ziel"));
}

#[test]
fn stdin_is_default_and_outline_is_printed() {
    let input = "export default function Comp() {\n  return <div><span>hi</span></div>;\n}\n";
    let output = run_stdin(&[], input);
    assert!(output.status.success(), "status: {:?}", output.status);
    assert_eq!(output.status.code(), Some(0));
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("// component.lite.tsx"));
    assert!(stdout.contains("<div>"));
    assert!(stdout.contains("<span>"));
}

#[test]
fn dash_reads_from_stdin() {
    let input = "export default function Comp() {\n  return <section />;\n}\n";
    let output = run_stdin(&["-"], input);
    assert!(output.status.success(), "status: {:?}", output.status);
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("<section>"));
}

#[test]
fn version_exits_zero() {
    let output = Command::new(bin())
        .arg("--version")
        .output()
        .expect("starten");
    assert!(output.status.success());
    assert_eq!(output.status.code(), Some(0));
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("mitosis-rs"));
}

#[test]
fn unreadable_file_exits_1() {
    let output = Command::new(bin())
        .arg("/tmp/definitiv-nicht-vorhanden-xyz.lite.tsx")
        .output()
        .expect("starten");
    assert_eq!(output.status.code(), Some(1));
}

#[test]
fn compat_mode_keeps_original_exit_code() {
    // Das Original beantwortet Aufruffehler mit 1; --compat bildet das nach.
    let output = Command::new(bin())
        .args(["--compat", "--gibt-es-nicht"])
        .output()
        .expect("starten");
    assert_eq!(output.status.code(), Some(1));
}
