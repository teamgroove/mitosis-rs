use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_mitosis-rs-build")
}

fn cli_bin() -> PathBuf {
    // Depending on the environment the CLI binary sits next to, above or far above the
    // Test-Binary (target/debug/deps, oder unter target/debug/build/.../out).
    // so search upwards instead of assuming a fixed location.
    let name = format!("mitosis-rs{}", std::env::consts::EXE_SUFFIX);
    let exe = std::env::current_exe().expect("current exe");
    for dir in exe.ancestors().skip(1) {
        let candidate = dir.join(&name);
        if candidate.is_file() {
            return candidate;
        }
    }
    panic!(
        "mitosis-rs not found above {:?}; run `cargo build --workspace --bins` first",
        exe
    );
}

fn project_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join("testdata/project")
}

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "mitosis-rs-build-test-{}-{name}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

fn collect_files(root: &Path, dir: &Path, out: &mut Vec<String>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_files(root, &path, out);
        } else if path.is_file() {
            let rel = path.strip_prefix(root).expect("relative");
            out.push(rel.to_string_lossy().replace('\\', "/"));
        }
    }
}

#[test]
fn project_build_matches_layout_and_single_invocation() {
    let project = project_dir();
    let out = temp_dir("project");
    let output = Command::new(bin())
        .args(["--out-dir", out.to_str().expect("utf8")])
        .current_dir(&project)
        .output()
        .expect("start build");
    assert!(
        output.status.success(),
        "status {:?}\nstdout: {}\nstderr: {}",
        output.status,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );

    let mut files = Vec::new();
    collect_files(&out, &out, &mut files);
    files.sort();
    assert_eq!(
        files,
        vec![
            "react/src/button.jsx",
            "react/src/counter.jsx",
            "react/src/nested/badge.jsx",
            "svelte/src/button.svelte",
            "svelte/src/counter.svelte",
            "svelte/src/nested/badge.svelte",
        ]
    );

    for (source, react_out, svelte_out) in [
        ("src/button.lite.tsx", "react/src/button.jsx", "svelte/src/button.svelte"),
        (
            "src/counter.lite.tsx",
            "react/src/counter.jsx",
            "svelte/src/counter.svelte",
        ),
        (
            "src/nested/badge.lite.tsx",
            "react/src/nested/badge.jsx",
            "svelte/src/nested/badge.svelte",
        ),
    ] {
        for (target, out_rel) in [("react", react_out), ("svelte", svelte_out)] {
            let single = Command::new(cli_bin())
                .args(["-t", target, source])
                .current_dir(&project)
                .output()
                .expect("start single invocation");
            assert!(
                single.status.success(),
                "-t {target} {source}: {}",
                String::from_utf8_lossy(&single.stderr)
            );
            let built = fs::read(out.join(out_rel)).expect("read output");
            assert_eq!(
                built,
                single.stdout,
                "content of {out_rel} differs from `-t {target} {source}`"
            );
        }
    }

    let _ = fs::remove_dir_all(&out);
}

#[test]
fn dry_run_prints_paths_and_writes_nothing() {
    let project = project_dir();
    let out = temp_dir("dry-run");
    let _ = fs::remove_dir_all(&out);
    let output = Command::new(bin())
        .args([
            "--dry-run",
            "--out-dir",
            out.to_str().expect("utf8"),
        ])
        .current_dir(&project)
        .output()
        .expect("start dry-run");
    assert!(output.status.success(), "status {:?}", output.status);
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("react/src/button.jsx"), "stdout: {stdout}");
    assert!(
        stdout.contains("svelte/src/nested/badge.svelte"),
        "stdout: {stdout}"
    );
    assert!(!out.exists(), "dry-run must not write anything");
    let _ = fs::remove_dir_all(&out);
}

#[test]
fn js_only_config_aborts_with_json_hint() {
    let dir = temp_dir("js-config");
    fs::write(
        dir.join("mitosis.config.js"),
        "module.exports = { files: 'src/**/*.lite.tsx', targets: ['react'], dest: 'dist' };\n",
    )
    .expect("write config");
    let output = Command::new(bin())
        .current_dir(&dir)
        .output()
        .expect("start build");
    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("mitosis.config.json"), "stderr: {stderr}");
    assert!(stderr.contains("JSON"), "stderr: {stderr}");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn non_component_js_ts_is_transpiled_like_the_original() {
    let dir = temp_dir("skip-js");
    fs::create_dir_all(dir.join("src")).expect("create src");
    fs::write(
        dir.join("mitosis.config.json"),
        r#"{"files":"src/**/*","targets":["react"],"dest":"dist"}"#,
    )
    .expect("write config");
    fs::write(
        dir.join("src/comp.lite.tsx"),
        "export default function Comp(props) { return <div>{props.x}</div>; }\n",
    )
    .expect("write component");
    fs::write(
        dir.join("src/helper.ts"),
        "export const answer: number = 42;\n",
    )
    .expect("write helper");

    let output = Command::new(bin())
        .current_dir(&dir)
        .output()
        .expect("start build");
    assert!(
        output.status.success(),
        "status {:?}\nstderr: {}",
        output.status,
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(dir.join("dist/react/src/comp.jsx").is_file());

    // Non-Mitosis `.ts` has been transpiled since the oxc chain, no longer skipped.
    let helper = dir.join("dist/react/src/helper.js");
    assert!(helper.is_file(), "helper.js missing");
    let code = fs::read_to_string(&helper).expect("read helper.js");
    assert!(!code.contains(": number"), "types not stripped: {code}");
    assert!(code.contains("42"), "value missing: {code}");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn compile_failure_exits_1_and_lists_file() {
    let dir = temp_dir("failure");
    fs::create_dir_all(dir.join("src")).expect("create src");
    fs::write(
        dir.join("mitosis.config.json"),
        r#"{"files":"src/**/*.lite.tsx","targets":["react"],"dest":"dist"}"#,
    )
    .expect("write config");
    fs::write(
        dir.join("src/good.lite.tsx"),
        "export default function Good() { return <div>ok</div>; }\n",
    )
    .expect("write good");
    fs::write(
        dir.join("src/broken.lite.tsx"),
        "export default function Broken() { return <div>;\n",
    )
    .expect("write broken");

    let output = Command::new(bin())
        .current_dir(&dir)
        .output()
        .expect("start build");
    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("broken.lite.tsx"), "stderr: {stderr}");
    let _ = fs::remove_dir_all(&dir);
}
