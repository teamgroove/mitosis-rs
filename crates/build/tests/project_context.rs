use oxc_allocator::Allocator;
use oxc_parser::Parser;
use oxc_span::SourceType;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_mitosis-rs-build")
}

fn project_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join("testdata/project-context")
}

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "mitosis-rs-project-context-{}-{name}",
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

fn assert_parses(label: &str, source: &str, file: &str) {
    let source_type = SourceType::from_path(file).unwrap_or_else(|e| panic!("{label}: {e}"));
    let allocator = Allocator::default();
    let ret = Parser::new(&allocator, source, source_type).parse();
    assert!(
        !ret.diagnostics.has_errors(),
        "{label} is not valid {file}: {:?}\n{source}",
        ret.diagnostics
    );
}

fn between<'a>(source: &'a str, open: &str, close: &str) -> &'a str {
    let start = source.find(open).expect("opening tag") + open.len();
    let end = source[start..].find(close).expect("closing tag") + start;
    &source[start..end]
}

#[test]
fn context_module_and_consumer_build_for_five_targets() {
    let project = project_dir();
    let out = temp_dir("five-targets");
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
            "html/src/ThemeCard.html",
            "html/src/theme.context.js",
            "react/src/ThemeCard.jsx",
            "react/src/theme.context.js",
            "solid/src/ThemeCard.jsx",
            "solid/src/theme.context.js",
            "svelte/src/ThemeCard.svelte",
            "svelte/src/theme.context.js",
            "vue/src/ThemeCard.vue",
            "vue/src/theme.context.js",
        ]
    );

    let react = fs::read_to_string(out.join("react/src/theme.context.js")).expect("react context");
    assert!(react.contains("import { createContext } from \"react\";"), "{react}");
    assert!(react.contains("createContext({"), "{react}");
    assert!(react.contains("foo: 'bar'"), "{react}");
    assert!(react.contains("get fooUpperCase()"), "{react}");
    assert!(react.contains("someMethod(prefix)"), "{react}");
    assert!(react.contains("label()"), "{react}");
    assert!(react.contains("\"it's fine\""), "{react}");
    assert!(!react.contains(": string"), "{react}");
    assert_parses("react context", &react, "theme.context.js");

    let solid = fs::read_to_string(out.join("solid/src/theme.context.js")).expect("solid context");
    assert!(solid.contains("import { createContext } from \"solid-js\";"), "{solid}");
    assert!(solid.contains("createContext({"), "{solid}");
    assert!(solid.contains("\"it's fine\""), "{solid}");
    assert!(!solid.contains(": string"), "{solid}");
    assert_parses("solid context", &solid, "theme.context.js");

    for target in ["svelte", "vue"] {
        let context = fs::read_to_string(out.join(format!("{target}/src/theme.context.js")))
            .expect("script context");
        assert!(context.contains("const key = Symbol();"), "{target}: {context}");
        assert!(context.contains("Theme:"), "{target}: {context}");
        assert!(context.contains("key,"), "{target}: {context}");
        assert!(context.contains("get fooUpperCase()"), "{target}: {context}");
        assert!(context.contains("someMethod(prefix)"), "{target}: {context}");
        assert!(context.contains("label()"), "{target}: {context}");
        assert!(context.contains("\"it's fine\""), "{target}: {context}");
        assert!(!context.contains(": string"), "{target}: {context}");
        assert_parses(target, &context, "theme.context.js");
    }

    let html_context =
        fs::read_to_string(out.join("html/src/theme.context.js")).expect("html context");
    assert!(html_context.contains("export default {};"), "{html_context}");
    assert_parses("html context", &html_context, "theme.context.js");

    for target in ["react", "solid", "svelte", "vue"] {
        let consumer_path = match target {
            "react" | "solid" => {
                let path = out.join(format!("{target}/src/ThemeCard.jsx"));
                let code = fs::read_to_string(&path).expect("read consumer");
                assert!(code.contains("from \"./theme.context.js\";"), "{target}: {code}");
                assert_parses(target, &code, "ThemeCard.jsx");
                path
            }
            "svelte" => {
                let path = out.join("svelte/src/ThemeCard.svelte");
                let code = fs::read_to_string(&path).expect("read consumer");
                let script = between(&code, "<script>", "</script>");
                assert!(script.contains("from \"./theme.context.js\";"), "{target}: {code}");
                assert_parses(target, script, "ThemeCard.mjs");
                path
            }
            _ => {
                let path = out.join("vue/src/ThemeCard.vue");
                let code = fs::read_to_string(&path).expect("read consumer");
                let script = between(&code, "<script>", "</script>");
                assert!(script.contains("from \"./theme.context.js\";"), "{target}: {code}");
                assert_parses(target, script, "ThemeCard.mjs");
                path
            }
        };
        assert!(consumer_path.is_file(), "missing consumer for {target}");
        let context_path = out.join(format!("{target}/src/theme.context.js"));
        assert!(context_path.is_file(), "missing context module for {target}");
    }

    let html = fs::read_to_string(out.join("html/src/ThemeCard.html")).expect("html consumer");
    assert!(html.contains("let theme = {};"), "{html}");
    let html_script = between(&html, "<script>", "</script>");
    assert_parses("html consumer", html_script, "ThemeCard.mjs");

    let _ = fs::remove_dir_all(&out);
}
