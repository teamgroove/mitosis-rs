use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_mitosis-rs-build")
}

fn project_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join("testdata/project-css")
}

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "mitosis-rs-project-css-{}-{name}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

fn write(dir: &Path, rel: &str, content: &str) {
    let path = dir.join(rel);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("directory");
    }
    fs::write(path, content).expect("write file");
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

fn build(project: &Path, out: &Path, extra: &[&str]) -> std::process::Output {
    let output = Command::new(bin())
        .args(["--out-dir", out.to_str().expect("utf8")])
        .args(extra)
        .current_dir(project)
        .output()
        .expect("start build");
    assert!(
        output.status.success(),
        "status {:?}\nstdout: {}\nstderr: {}",
        output.status,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    output
}

#[test]
fn local_stylesheets_are_copied_next_to_emitted_modules() {
    let project = project_dir();
    let out = temp_dir("copied");
    build(&project, &out, &[]);

    let mut files = Vec::new();
    collect_files(&out, &out, &mut files);
    files.sort();
    assert_eq!(
        files,
        vec![
            "react/src/Card.jsx",
            "react/src/Panel.jsx",
            "react/src/card.css",
            "react/src/nested/Badge.jsx",
            "react/src/panel.module.css",
            "react/src/shared.css",
            "react/src/styles/base.css",
            "solid/src/Card.jsx",
            "solid/src/Panel.jsx",
            "solid/src/card.css",
            "solid/src/nested/Badge.jsx",
            "solid/src/panel.module.css",
            "solid/src/shared.css",
            "solid/src/styles/base.css",
        ]
    );

    // The import specifier is emitted unchanged; the file it names now exists.
    let card = fs::read_to_string(out.join("react/src/Card.jsx")).expect("react card");
    assert!(card.contains("import \"./card.css\";"), "{card}");
    assert!(card.contains("import \"./styles/base.css\";"), "{card}");

    // A nested module's `../shared.css` lands where that specifier points.
    let badge = fs::read_to_string(out.join("react/src/nested/Badge.jsx")).expect("react badge");
    assert!(badge.contains("import \"../shared.css\";"), "{badge}");

    // Default (CSS-module style) imports are copied too.
    let panel = fs::read_to_string(out.join("solid/src/Panel.jsx")).expect("solid panel");
    assert!(panel.contains("from \"./panel.module.css\";"), "{panel}");

    // Content is byte-identical to the source file.
    assert_eq!(
        fs::read_to_string(out.join("react/src/card.css")).expect("card css"),
        fs::read_to_string(project.join("src/card.css")).expect("fixture card css")
    );
    assert_eq!(
        fs::read_to_string(out.join("solid/src/styles/base.css")).expect("base css"),
        fs::read_to_string(project.join("src/styles/base.css")).expect("fixture base css")
    );

    // Same stylesheet, two importers: one copy per output tree.
    let base_copies: Vec<&String> = files
        .iter()
        .filter(|file| file.ends_with("src/styles/base.css"))
        .collect();
    assert_eq!(base_copies.len(), 2, "{files:?}");
    assert_eq!(
        files
            .iter()
            .filter(|file| file.starts_with("react/") && file.ends_with("src/styles/base.css"))
            .count(),
        1,
        "{files:?}"
    );

    let _ = fs::remove_dir_all(&out);
}

#[test]
fn duplicate_stylesheet_imports_copy_once() {
    let project = project_dir();
    let out = temp_dir("dedup");
    build(&project, &out, &["--targets", "react"]);

    let mut files = Vec::new();
    collect_files(&out, &out, &mut files);
    files.sort();
    let base: Vec<&String> = files
        .iter()
        .filter(|file| file.ends_with("styles/base.css"))
        .collect();
    assert_eq!(base, vec!["react/src/styles/base.css"], "{files:?}");

    let _ = fs::remove_dir_all(&out);
}

#[test]
fn missing_stylesheet_import_is_reported() {
    let dir = temp_dir("missing");
    write(
        &dir,
        "mitosis.config.json",
        r#"{"files":"src/**/*.lite.tsx","targets":["react"],"dest":"dist"}"#,
    );
    write(
        &dir,
        "src/App.lite.tsx",
        "import './missing.css';\nexport default function App() { return <div>app</div>; }\n",
    );

    let output = Command::new(bin())
        .current_dir(&dir)
        .output()
        .expect("start build");
    assert_ne!(output.status.code(), Some(0));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("src/App.lite.tsx"), "stderr: {stderr}");
    assert!(stderr.contains("./missing.css"), "stderr: {stderr}");

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn non_mitosis_stylesheets_are_copied() {
    let dir = temp_dir("non-mitosis");
    write(
        &dir,
        "mitosis.config.json",
        r#"{"files":["src/**/*.lite.tsx","src/**/*.tsx"],"targets":["react"],"dest":"dist"}"#,
    );
    // A plain module and a component sharing one stylesheet, plus a stylesheet
    // only the plain module imports.
    write(
        &dir,
        "src/App.tsx",
        "import './app.css';\nimport './shared.css';\n\nexport const label: string = 'app';\n",
    );
    write(
        &dir,
        "src/Card.lite.tsx",
        "import './shared.css';\n\nexport default function Card() { return <div class=\"card\">card</div>; }\n",
    );
    write(&dir, "src/app.css", ".app { color: red; }\n");
    write(&dir, "src/shared.css", ".shared { color: blue; }\n");

    let out = temp_dir("non-mitosis-out");
    build(&dir, &out, &[]);

    let mut files = Vec::new();
    collect_files(&out, &out, &mut files);
    files.sort();
    assert_eq!(
        files,
        vec![
            "react/src/App.js",
            "react/src/Card.jsx",
            "react/src/app.css",
            "react/src/shared.css",
        ],
        "{files:?}"
    );

    // The transpiled module keeps the import the copied file answers.
    let app = fs::read_to_string(out.join("react/src/App.js")).expect("app");
    assert!(app.contains("./app.css"), "{app}");
    assert!(app.contains("./shared.css"), "{app}");
    assert_eq!(
        fs::read_to_string(out.join("react/src/app.css")).expect("app css"),
        fs::read_to_string(dir.join("src/app.css")).expect("fixture app css")
    );
    // Imported by a component and by a plain module: still one copy.
    assert_eq!(
        files
            .iter()
            .filter(|file| file.ends_with("src/shared.css"))
            .count(),
        1,
        "{files:?}"
    );

    let _ = fs::remove_dir_all(&dir);
    let _ = fs::remove_dir_all(&out);
}

#[test]
fn missing_stylesheet_import_in_non_mitosis_source_is_reported() {
    let dir = temp_dir("non-mitosis-missing");
    write(
        &dir,
        "mitosis.config.json",
        r#"{"files":["src/**/*.lite.tsx","src/**/*.tsx"],"targets":["react"],"dest":"dist"}"#,
    );
    write(
        &dir,
        "src/App.tsx",
        "import './missing.css';\n\nexport const label: string = 'app';\n",
    );
    write(
        &dir,
        "src/Card.lite.tsx",
        "export default function Card() { return <div class=\"card\">card</div>; }\n",
    );

    let output = Command::new(bin())
        .current_dir(&dir)
        .output()
        .expect("start build");
    assert_ne!(output.status.code(), Some(0));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("src/App.tsx"), "stderr: {stderr}");
    assert!(stderr.contains("./missing.css"), "stderr: {stderr}");

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn queried_stylesheet_imports_copy_the_stripped_file_once() {
    let dir = temp_dir("queried");
    write(
        &dir,
        "mitosis.config.json",
        r#"{"files":"src/**/*.lite.tsx","targets":["react"],"dest":"dist"}"#,
    );
    // Query, fragment and the plain specifier all name the same file; the
    // emitted specifiers stay exactly as written.
    write(
        &dir,
        "src/App.lite.tsx",
        "import './q.css?inline';\nimport './q.css#frag';\nimport './q.css';\n\nexport default function App() { return <div>app</div>; }\n",
    );
    write(&dir, "src/q.css", ".q { color: green; }\n");

    let out = temp_dir("queried-out");
    build(&dir, &out, &[]);

    let mut files = Vec::new();
    collect_files(&out, &out, &mut files);
    files.sort();
    assert_eq!(files, vec!["react/src/App.jsx", "react/src/q.css"], "{files:?}");

    let app = fs::read_to_string(out.join("react/src/App.jsx")).expect("app");
    assert!(app.contains("./q.css?inline"), "{app}");
    assert!(app.contains("./q.css#frag"), "{app}");
    assert!(app.contains("import \"./q.css\";"), "{app}");
    assert_eq!(
        fs::read_to_string(out.join("react/src/q.css")).expect("q css"),
        fs::read_to_string(dir.join("src/q.css")).expect("fixture q css")
    );

    let _ = fs::remove_dir_all(&dir);
    let _ = fs::remove_dir_all(&out);
}

#[test]
fn missing_queried_stylesheet_import_is_reported() {
    let dir = temp_dir("queried-missing");
    write(
        &dir,
        "mitosis.config.json",
        r#"{"files":"src/**/*.lite.tsx","targets":["react"],"dest":"dist"}"#,
    );
    write(
        &dir,
        "src/App.lite.tsx",
        "import './missing.css?inline';\n\nexport default function App() { return <div>app</div>; }\n",
    );

    let output = Command::new(bin())
        .current_dir(&dir)
        .output()
        .expect("start build");
    assert_ne!(output.status.code(), Some(0));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("src/App.lite.tsx"), "stderr: {stderr}");
    assert!(stderr.contains("./missing.css?inline"), "stderr: {stderr}");

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn absolute_and_package_stylesheet_imports_are_left_alone() {
    let dir = temp_dir("external");
    write(
        &dir,
        "mitosis.config.json",
        r#"{"files":"src/**/*.lite.tsx","targets":["react"],"dest":"dist"}"#,
    );
    write(
        &dir,
        "src/App.lite.tsx",
        "import '/theme/global.css';\nimport '@scope/pkg/style.css';\nimport './local.css';\nexport default function App() { return <div>app</div>; }\n",
    );
    write(&dir, "src/local.css", ".local { color: red; }\n");

    let out = temp_dir("external-out");
    build(&dir, &out, &[]);

    let mut files = Vec::new();
    collect_files(&out, &out, &mut files);
    files.sort();
    assert_eq!(files, vec!["react/src/App.jsx", "react/src/local.css"], "{files:?}");

    let app = fs::read_to_string(out.join("react/src/App.jsx")).expect("app");
    assert!(app.contains("import \"/theme/global.css\";"), "{app}");
    assert!(app.contains("import \"@scope/pkg/style.css\";"), "{app}");
    assert!(app.contains("import \"./local.css\";"), "{app}");

    let _ = fs::remove_dir_all(&dir);
    let _ = fs::remove_dir_all(&out);
}
