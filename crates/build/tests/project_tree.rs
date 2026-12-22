use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_mitosis-rs-build")
}

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "mitosis-rs-project-tree-{}-{name}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("temp dir anlegen");
    dir
}

fn write(dir: &Path, rel: &str, content: &str) {
    let path = dir.join(rel);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("verzeichnis");
    }
    fs::write(path, content).expect("datei schreiben");
}

#[test]
fn relative_imports_are_rewritten_per_target() {
    let dir = temp_dir("rewrite");
    write(
        &dir,
        "mitosis.config.json",
        r#"{"files":"src/**/*.lite.tsx","targets":["react","solid","svelte","vue"],"dest":"dist"}"#,
    );
    write(
        &dir,
        "src/App.lite.tsx",
        "import './x.css';\nimport Header from './Header.lite';\nimport * as Badge from './ui/Badge.lite.tsx';\nimport Button from './Button';\nexport { Foo as Bar } from './Foo.lite';\nexport default function App() { return <div><Header /><Button /><Badge.Badge /></div>; }\n",
    );
    for (name, ext) in [("Header", "lite"), ("Button", "lite"), ("Foo", "lite")] {
        let path = format!("src/{name}.{ext}.tsx");
        write(
            &dir,
            &path,
            &format!("export default function {name}() {{ return <div>{name}</div>; }}\n"),
        );
    }
    write(
        &dir,
        "src/ui/Badge.lite.tsx",
        "export default function Badge() { return <span>badge</span>; }\n",
    );
    write(&dir, "src/x.css", ".x {}\n");

    let output = Command::new(bin())
        .current_dir(&dir)
        .output()
        .expect("build starten");
    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let react = fs::read_to_string(dir.join("dist/react/src/App.jsx")).expect("react");
    assert!(react.contains("import \"./x.css\";"), "{react}");
    assert!(react.contains("from \"./Header.jsx\""), "{react}");
    assert!(react.contains("from \"./ui/Badge.jsx\""), "{react}");
    assert!(react.contains("from \"./Button.jsx\""), "{react}");
    assert!(react.contains("export { Foo as Bar } from \"./Foo.jsx\""), "{react}");

    let solid = fs::read_to_string(dir.join("dist/solid/src/App.jsx")).expect("solid");
    assert!(solid.contains("from \"./Header.jsx\""), "{solid}");
    let svelte = fs::read_to_string(dir.join("dist/svelte/src/App.svelte")).expect("svelte");
    assert!(svelte.contains("from \"./Header.svelte\""), "{svelte}");
    let vue = fs::read_to_string(dir.join("dist/vue/src/App.vue")).expect("vue");
    assert!(vue.contains("from \"./Header.vue\""), "{vue}");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn dest_and_files_resolve_against_config_directory_from_foreign_cwd() {
    let dir = temp_dir("foreign-cwd");
    let project = dir.join("nest");
    write(
        &project,
        "mitosis.config.json",
        r#"{"files":"src/**/*.lite.tsx","targets":["react"],"dest":"dist"}"#,
    );
    write(
        &project,
        "src/App.lite.tsx",
        "export default function App() { return <div>ok</div>; }\n",
    );
    let foreign = dir.join("somewhere");
    fs::create_dir_all(&foreign).expect("fremdes cwd");
    let config = project.join("mitosis.config.json");
    let output = Command::new(bin())
        .args(["--config", config.to_str().expect("utf8")])
        .current_dir(&foreign)
        .output()
        .expect("build starten");
    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(project.join("dist/react/src/App.jsx").is_file());
    assert!(!foreign.join("dist").exists());
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn cycle_is_reported_with_chain_and_nonzero_exit() {
    let dir = temp_dir("cycle");
    write(
        &dir,
        "mitosis.config.json",
        r#"{"files":"src/**/*.lite.tsx","targets":["react"],"dest":"dist"}"#,
    );
    write(
        &dir,
        "src/A.lite.tsx",
        "import B from './B.lite';\nexport default function A() { return <div><B /></div>; }\n",
    );
    write(
        &dir,
        "src/B.lite.tsx",
        "import A from './A.lite';\nexport default function B() { return <div><A /></div>; }\n",
    );
    let output = Command::new(bin())
        .current_dir(&dir)
        .output()
        .expect("build starten");
    assert_ne!(output.status.code(), Some(0));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("Zyklus: src/A.lite.tsx -> src/B.lite.tsx -> src/A.lite.tsx"),
        "stderr: {stderr}"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn missing_relative_import_is_reported_with_file_and_name() {
    let dir = temp_dir("missing");
    write(
        &dir,
        "mitosis.config.json",
        r#"{"files":"src/**/*.lite.tsx","targets":["react"],"dest":"dist"}"#,
    );
    write(
        &dir,
        "src/App.lite.tsx",
        "import Missing from './Missing.lite';\nexport default function App() { return <div><Missing /></div>; }\n",
    );
    let output = Command::new(bin())
        .current_dir(&dir)
        .output()
        .expect("build starten");
    assert_ne!(output.status.code(), Some(0));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("src/App.lite.tsx"), "stderr: {stderr}");
    assert!(stderr.contains("./Missing.lite"), "stderr: {stderr}");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn package_imports_are_not_missing() {
    let dir = temp_dir("package");
    write(
        &dir,
        "mitosis.config.json",
        r#"{"files":"src/**/*.lite.tsx","targets":["react"],"dest":"dist"}"#,
    );
    write(
        &dir,
        "src/App.lite.tsx",
        "import { useState } from 'react';\nexport default function App() { const [x] = useState(0); return <div>{x}</div>; }\n",
    );
    let output = Command::new(bin())
        .current_dir(&dir)
        .output()
        .expect("build starten");
    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let _ = fs::remove_dir_all(&dir);
}
