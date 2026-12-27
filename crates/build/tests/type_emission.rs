//! The project build writes `.d.ts` sidecars next to the emitted components when the
//! config asks for them — and writes nothing extra when it does not.
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_mitosis-rs-build")
}

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "mitosis-rs-type-emission-{}-{name}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

fn project_types_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join("testdata/project-types")
}

fn collect_files(root: &Path, dir: &Path, out: &mut Vec<String>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_files(root, &path, out);
        } else if let Ok(rel) = path.strip_prefix(root) {
            out.push(rel.to_string_lossy().replace('\\', "/"));
        }
    }
}

fn run_project(dir: &Path, out: &Path) -> std::process::Output {
    Command::new(bin())
        .args(["--out-dir", out.to_str().expect("utf8")])
        .current_dir(dir)
        .output()
        .expect("start build")
}

#[test]
fn types_true_writes_a_declaration_next_to_every_component() {
    let project = project_types_dir();
    let out = temp_dir("sidecars");
    let output = run_project(&project, &out);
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
            "react/src/note.d.ts",
            "react/src/note.tsx",
            "react/src/panel.d.ts",
            "react/src/panel.tsx",
        ]
    );

    let declaration = fs::read_to_string(out.join("react/src/panel.d.ts")).expect("panel.d.ts");
    assert!(
        declaration.contains("export interface PanelProps {"),
        "{declaration}"
    );
    assert!(declaration.contains("  heading: string;"), "{declaration}");
    assert!(declaration.contains("  collapsed?: boolean;"), "{declaration}");
    assert!(declaration.contains("  rows: string[];"), "{declaration}");
    assert!(
        declaration.contains("  align: \"start\" | \"center\";"),
        "{declaration}"
    );
    assert!(
        declaration.contains("export declare function Panel(props: PanelProps): any;"),
        "{declaration}"
    );

    let untyped = fs::read_to_string(out.join("react/src/note.d.ts")).expect("note.d.ts");
    assert!(
        untyped.contains("declares no props type, so its props are typed as `any`"),
        "{untyped}"
    );

    // The .tsx carries the declaration itself: TypeScript resolves `.tsx` before the
    // `.d.ts` next to it, so the sidecar alone would be shadowed.
    let component = fs::read_to_string(out.join("react/src/panel.tsx")).expect("panel.tsx");
    assert!(component.contains("interface PanelProps {"), "{component}");
    assert!(
        component.contains("function Panel(props: PanelProps) {"),
        "{component}"
    );
    let untyped_component = fs::read_to_string(out.join("react/src/note.tsx")).expect("note.tsx");
    assert!(
        untyped_component.contains("function Note(props: any) {"),
        "{untyped_component}"
    );

    let _ = fs::remove_dir_all(&out);
}

#[test]
fn without_the_option_no_sidecar_is_written() {
    let dir = temp_dir("no-types");
    fs::create_dir_all(dir.join("src")).expect("create src");
    fs::write(
        dir.join("mitosis.config.json"),
        r#"{"files":"src/**/*.lite.tsx","targets":["react"],"dest":"dist"}"#,
    )
    .expect("write config");
    fs::write(
        dir.join("src/comp.lite.tsx"),
        "export default function Comp(props: { x: string }) { return <div>{props.x}</div>; }\n",
    )
    .expect("write component");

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
    assert!(
        !dir.join("dist/react/src/comp.d.ts").exists(),
        "no declaration without the types option"
    );

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn a_target_that_cannot_emit_types_reports_it_instead_of_silence() {
    let dir = temp_dir("unsupported-target");
    fs::create_dir_all(dir.join("src")).expect("create src");
    fs::write(
        dir.join("mitosis.config.json"),
        r#"{"files":"src/**/*.lite.tsx","targets":["svelte"],"dest":"dist","options":{"svelte":{"types":true}}}"#,
    )
    .expect("write config");
    fs::write(
        dir.join("src/comp.lite.tsx"),
        "export default function Comp(props: { x: string }) { return <div>{props.x}</div>; }\n",
    )
    .expect("write component");

    let output = Command::new(bin())
        .current_dir(&dir)
        .output()
        .expect("start build");
    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("comp.lite.tsx"), "stderr: {stderr}");
    assert!(
        stderr.contains("prop-type sidecars are not implemented"),
        "stderr: {stderr}"
    );
    assert!(stderr.contains("svelte"), "stderr: {stderr}");

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn global_types_true_reports_a_target_that_cannot_emit_them() {
    // The global flag and the per-target one mean the same thing; neither may be
    // silently skipped just because it was not spelled per target.
    let dir = temp_dir("global-unsupported");
    fs::create_dir_all(dir.join("src")).expect("create src");
    fs::write(
        dir.join("mitosis.config.json"),
        r#"{"files":"src/**/*.lite.tsx","targets":["react","svelte"],"dest":"dist","types":true}"#,
    )
    .expect("write config");
    fs::write(
        dir.join("src/comp.lite.tsx"),
        "export default function Comp(props: { x: string }) { return <div>{props.x}</div>; }\n",
    )
    .expect("write component");

    let output = Command::new(bin())
        .current_dir(&dir)
        .output()
        .expect("start build");
    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("comp.lite.tsx"), "stderr: {stderr}");
    assert!(stderr.contains("svelte"), "stderr: {stderr}");
    assert!(
        stderr.contains("prop-type sidecars are not implemented"),
        "stderr: {stderr}"
    );
    // The react target still produced its sidecar; only the impossible request failed.
    assert!(dir.join("dist/react/src/comp.d.ts").is_file());

    let _ = fs::remove_dir_all(&dir);
}
