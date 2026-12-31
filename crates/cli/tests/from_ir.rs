//! `--from-ir`: the IR input path, its version field and the full round-trip
//! guarantee (source `-t X` == `--emit-ir` then `--from-ir -t X`).
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_mitosis-rs")
}

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("repo root")
}

const TARGETS: &[&str] = &[
    "react",
    "svelte",
    "vue",
    "html",
    "solid",
    "angular",
    "qwik",
    "stencil",
    "lit",
    "alpine",
    "customElement",
    "liquid",
    "marko",
    "mitosis",
    "preact",
    "reactNative",
    "rsc",
    "swift",
    "taro",
    "template",
    "webcomponent",
];

fn run_with_stdin(args: &[&str], input: &str) -> std::process::Output {
    let mut child = Command::new(bin())
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("start binary");
    child
        .stdin
        .take()
        .expect("stdin")
        .write_all(input.as_bytes())
        .expect("write stdin");
    child.wait_with_output().expect("wait for binary")
}

fn run(args: &[&str]) -> std::process::Output {
    Command::new(bin()).args(args).output().expect("start binary")
}

fn collect_fixtures(dir: &Path, out: &mut Vec<PathBuf>) {
    let mut entries: Vec<_> = fs::read_dir(dir)
        .unwrap_or_else(|e| panic!("read {}: {e}", dir.display()))
        .map(|entry| entry.expect("dir entry").path())
        .collect();
    entries.sort();
    for path in entries {
        if path.is_dir() {
            collect_fixtures(&path, out);
        } else if path.to_string_lossy().ends_with(".lite.tsx") {
            out.push(path);
        }
    }
}

#[test]
fn emit_ir_carries_version_and_compat_omits_it() {
    let fixture = repo_root().join("testdata/components/button.lite.tsx");
    let fixture = fixture.to_str().expect("utf8");

    let standard = run(&["--emit-ir", fixture]);
    assert!(standard.status.success(), "standard emit-ir failed");
    let ir: serde_json::Value = serde_json::from_slice(&standard.stdout).expect("valid JSON");
    assert_eq!(ir["version"], serde_json::json!(1));

    let compat = run(&["--compat", "--emit-ir", fixture]);
    assert!(compat.status.success(), "compat emit-ir failed");
    let compat_ir: serde_json::Value =
        serde_json::from_slice(&compat.stdout).expect("valid JSON");
    assert!(compat_ir.get("version").is_none());
}

#[test]
fn from_ir_round_trips_every_fixture_for_all_21_targets() {
    let root = repo_root();
    let mut fixtures = Vec::new();
    collect_fixtures(&root.join("testdata"), &mut fixtures);
    assert!(
        fixtures.len() >= 65,
        "expected the testdata fixtures, found {}",
        fixtures.len()
    );

    // One IR dump per fixture, built from its real source.
    let mut inputs: Vec<(PathBuf, String, String)> = Vec::new();
    for fixture in &fixtures {
        let output = run(&["--emit-ir", fixture.to_str().expect("utf8")]);
        assert!(
            output.status.success(),
            "emit-ir failed for {}: {}",
            fixture.display(),
            String::from_utf8_lossy(&output.stderr)
        );
        inputs.push((
            fixture.clone(),
            fixture.to_string_lossy().into_owned(),
            String::from_utf8(output.stdout).expect("utf8 IR"),
        ));
    }

    let jobs: Vec<(usize, &str)> = (0..inputs.len())
        .flat_map(|index| TARGETS.iter().map(move |target| (index, *target)))
        .collect();
    let total_cases = jobs.len();
    let next = AtomicUsize::new(0);
    let failures = Mutex::new(Vec::<String>::new());
    let workers = std::thread::available_parallelism()
        .map(std::num::NonZeroUsize::get)
        .unwrap_or(1)
        .clamp(1, 4);

    std::thread::scope(|scope| {
        for _ in 0..workers {
            scope.spawn(|| loop {
                let job_index = next.fetch_add(1, Ordering::Relaxed);
                let Some(&(fixture_index, target)) = jobs.get(job_index) else {
                    break;
                };
                let (_, fixture, ir) = &inputs[fixture_index];
                let source_output = run(&["-t", target, fixture]);
                let ir_output = run_with_stdin(&["--from-ir", "-", "-t", target], ir);
                let source_code = source_output.status.code();
                let ir_code = ir_output.status.code();
                let mut mismatches = Vec::new();
                if source_code != ir_code {
                    mismatches.push(format!(
                        "status source {source_code:?} != from-ir {ir_code:?}"
                    ));
                }
                if source_output.stdout != ir_output.stdout {
                    mismatches.push(format!(
                        "stdout differs ({} vs {} bytes)",
                        source_output.stdout.len(),
                        ir_output.stdout.len()
                    ));
                }
                if source_output.stderr != ir_output.stderr {
                    mismatches.push(format!(
                        "stderr differs ({:?} vs {:?})",
                        String::from_utf8_lossy(&source_output.stderr).trim(),
                        String::from_utf8_lossy(&ir_output.stderr).trim()
                    ));
                }
                match source_code {
                    Some(0) => {
                        if !ir_output.status.success() {
                            mismatches.push("source succeeded but --from-ir failed".to_string());
                        }
                    }
                    Some(1) => {
                        // Rejected source codegen is a processing error: both paths
                        // must fail with a diagnostic (and equal stderr, checked above).
                        if source_output.stderr.is_empty() || ir_output.stderr.is_empty() {
                            mismatches.push("rejected source produced empty stderr".to_string());
                        }
                    }
                    other => mismatches.push(format!(
                        "unexpected source exit code {other:?} (expected 0 success or 1 processing error)"
                    )),
                }
                if !mismatches.is_empty() {
                    failures.lock().expect("failures lock").push(format!(
                        "{} -t {}: {}",
                        fixture,
                        target,
                        mismatches.join("; ")
                    ));
                }
            });
        }
    });

    let failures = failures.into_inner().expect("failures");
    assert!(
        failures.is_empty(),
        "{total_cases} cases over {} fixtures x {} targets: {} mismatches\n{}",
        inputs.len(),
        TARGETS.len(),
        failures.len(),
        failures
            .iter()
            .take(10)
            .cloned()
            .collect::<Vec<_>>()
            .join("\n")
    );
    assert_eq!(TARGETS.len(), 21);
    assert_eq!(total_cases, inputs.len() * 21);
}

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "mitosis-rs-from-ir-{}-{name}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

#[test]
fn from_ir_file_and_stdin_match_for_stdout_out_dir_and_emit_types() {
    let root = repo_root();
    let fixture = root.join("testdata/components/counter.lite.tsx");
    let fixture = fixture.to_str().expect("utf8");
    let ir = run(&["--emit-ir", fixture]);
    assert!(ir.status.success());
    let ir_text = String::from_utf8(ir.stdout).expect("utf8");
    let dir = temp_dir("files");
    let ir_path = dir.join("counter.json");
    fs::write(&ir_path, &ir_text).expect("write IR file");
    let ir_path = ir_path.to_str().expect("utf8");

    for target in ["react", "vue", "svelte", "marko"] {
        let stdin_out = run_with_stdin(&["--from-ir", "-", "-t", target], &ir_text);
        let file_out = run(&["--from-ir", ir_path, "-t", target]);
        let source_out = run(&["-t", target, fixture]);
        assert_eq!(
            String::from_utf8_lossy(&stdin_out.stdout),
            String::from_utf8_lossy(&source_out.stdout),
            "stdin roundtrip differs for {target}"
        );
        assert_eq!(file_out.stdout, stdin_out.stdout, "file differs for {target}");
    }

    let source_dir = dir.join("source");
    let ir_dir = dir.join("ir");
    for (target, extension) in [
        ("react", "jsx"),
        ("solid", "jsx"),
        ("vue", "vue"),
        ("svelte", "svelte"),
        ("angular", "ts"),
    ] {
        let out = run(&[
            "-t",
            target,
            "--emit-types",
            "--out-dir",
            source_dir.to_str().expect("utf8"),
            fixture,
        ]);
        assert!(out.status.success(), "source emit-types {target}");
        let out = run(&[
            "--from-ir",
            ir_path,
            "-t",
            target,
            "--emit-types",
            "--out-dir",
            ir_dir.to_str().expect("utf8"),
        ]);
        assert!(
            out.status.success(),
            "from-ir emit-types {target}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        let source_code = fs::read(source_dir.join(format!("counter.{extension}"))).expect("code");
        // The output stem comes from the IR input path (`counter.json` -> `counter`),
        // so both land on the same file name.
        let ir_code = fs::read(ir_dir.join(format!("counter.{extension}"))).expect("ir code");
        assert_eq!(ir_code, source_code, "out-dir code differs for {target}");
        let declaration = fs::read_to_string(ir_dir.join("counter.d.ts")).expect("d.ts");
        assert!(declaration.contains("counter.json"), "{declaration}");
    }

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn malformed_ir_names_the_offending_field_or_location() {
    let fixture = repo_root().join("testdata/components/button.lite.tsx");
    let output = run(&["--emit-ir", fixture.to_str().expect("utf8")]);
    assert!(output.status.success());
    let valid: serde_json::Value =
        serde_json::from_slice(&output.stdout).expect("valid IR JSON");

    // Bad JSON syntax keeps serde's line/column location.
    let output = run_with_stdin(&["--from-ir", "-", "-t", "react"], "{not json");
    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("invalid IR JSON"), "{stderr}");
    assert!(stderr.contains("line 1"), "{stderr}");

    // Missing required field.
    let mut missing = valid.clone();
    missing.as_object_mut().expect("object").remove("name");
    let output = run_with_stdin(
        &["--from-ir", "-", "-t", "react"],
        &serde_json::to_string(&missing).expect("json"),
    );
    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("name"), "{stderr}");
    assert!(stderr.contains("missing field"), "{stderr}");

    // Wrongly typed nested field names the JSON path.
    let mut nested = valid.clone();
    nested["children"][0]["name"] = serde_json::json!(42);
    let output = run_with_stdin(
        &["--from-ir", "-", "-t", "react"],
        &serde_json::to_string(&nested).expect("json"),
    );
    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("children[0].name"), "{stderr}");
    assert!(stderr.contains("expected string"), "{stderr}");

    // Unknown/future version is refused with a clear message.
    let mut future = valid.clone();
    future["version"] = serde_json::json!(999);
    let output = run_with_stdin(
        &["--from-ir", "-", "-t", "react"],
        &serde_json::to_string(&future).expect("json"),
    );
    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("version"), "{stderr}");
    assert!(stderr.contains("unsupported IR version 999"), "{stderr}");

    // Wrongly typed version is refused too.
    let mut wrong_type = valid.clone();
    wrong_type["version"] = serde_json::json!("1");
    let output = run_with_stdin(
        &["--from-ir", "-", "-t", "react"],
        &serde_json::to_string(&wrong_type).expect("json"),
    );
    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("version"), "{stderr}");

    // A version-less IR (compat/golden shape) is accepted.
    let mut unversioned = valid.clone();
    unversioned.as_object_mut().expect("object").remove("version");
    let output = run_with_stdin(
        &["--from-ir", "-", "-t", "react"],
        &serde_json::to_string(&unversioned).expect("json"),
    );
    assert!(
        output.status.success(),
        "unversioned IR rejected: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    // Missing file behaves like other input errors.
    let output = run(&["--from-ir", "/tmp/definitiv-nicht-vorhanden-9999.json", "-t", "react"]);
    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("cannot read"), "{stderr}");
}

#[test]
fn from_ir_flag_usage_errors() {
    for args in [
        vec!["--from-ir"],
        vec!["--from-ir=", "-t", "react"],
        vec!["--from-ir", "--emit-ir", "-t", "react"],
        vec!["--from-ir", "-t", "react"],
        vec!["--from-ir", "--out-dir", "out", "-t", "react"],
    ] {
        let output = run(&args);
        assert_eq!(output.status.code(), Some(2), "args {args:?}");
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(
            stderr.contains("missing value for --from-ir"),
            "args {args:?}: {stderr}"
        );
        if args[0] == "--from-ir"
            && let Some(flag) = args.get(1)
            && flag.starts_with('-')
            && *flag != "-"
        {
            assert!(stderr.contains(flag), "args {args:?}: {stderr}");
        }
    }

    // Compatibility mode preserves the original exit code (1).
    for args in [
        vec!["--compat", "--from-ir"],
        vec!["--compat", "--from-ir", "--emit-ir", "-t", "react"],
        vec!["--compat", "--from-ir="],
    ] {
        let output = run(&args);
        assert_eq!(output.status.code(), Some(1), "args {args:?}");
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(
            stderr.contains("missing value for --from-ir"),
            "args {args:?}: {stderr}"
        );
    }

    let output = run(&["--from-ir", "x.json", "--emit-ir"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("--emit-ir"));

    let output = run(&["--from-ir", "x.json"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("-t"));
}

#[test]
fn from_ir_attached_form_allows_dash_prefixed_filename() {
    let fixture = repo_root().join("testdata/components/button.lite.tsx");
    let ir = run(&["--emit-ir", fixture.to_str().expect("utf8")]);
    assert!(ir.status.success());
    let dir = temp_dir("dash-ir");
    fs::write(dir.join("-input.json"), &ir.stdout).expect("write dash-named IR");
    let output = Command::new(bin())
        .current_dir(&dir)
        .args(["--from-ir=-input.json", "-t", "react"])
        .output()
        .expect("start binary");
    assert!(
        output.status.success(),
        "--from-ir=-input.json: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(!output.stdout.is_empty());
    let _ = fs::remove_dir_all(&dir);
}
