use std::fs;
use std::path::PathBuf;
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

    let react = fs::read_to_string(out.join("react/src/theme.context.jsx")).expect("react context");
    assert!(react.contains("import { createContext } from \"react\";"), "{react}");
    assert!(react.contains("createContext({"), "{react}");
    assert!(react.contains("foo: \"bar\""), "{react}");
    assert!(react.contains("get fooUpperCase()"), "{react}");
    assert!(react.contains("someMethod()"), "{react}");

    let solid = fs::read_to_string(out.join("solid/src/theme.context.jsx")).expect("solid context");
    assert!(solid.contains("import { createContext } from \"solid-js\";"), "{solid}");
    assert!(solid.contains("createContext({"), "{solid}");

    let svelte = fs::read_to_string(out.join("svelte/src/theme.context.svelte")).expect("svelte context");
    assert!(svelte.contains("const key = Symbol();"), "{svelte}");
    assert!(svelte.contains("Theme:"), "{svelte}");
    assert!(svelte.contains("key,"), "{svelte}");

    let vue = fs::read_to_string(out.join("vue/src/theme.context.vue")).expect("vue context");
    assert!(vue.contains("const key = Symbol();"), "{vue}");
    assert!(vue.contains("Theme:"), "{vue}");
    assert!(vue.contains("key,"), "{vue}");

    let html = fs::read_to_string(out.join("html/src/theme.context.html")).expect("html context");
    assert!(html.contains("export default {};"), "{html}");

    for target in ["react", "solid", "svelte", "vue", "html"] {
        let consumer = match target {
            "react" | "solid" => out.join(format!("{target}/src/ThemeCard.jsx")),
            "svelte" => out.join("svelte/src/ThemeCard.svelte"),
            "vue" => out.join("vue/src/ThemeCard.vue"),
            _ => out.join("html/src/ThemeCard.html"),
        };
        assert!(consumer.is_file(), "missing consumer for {target}");
        let code = fs::read_to_string(&consumer).expect("read consumer");
        if target == "html" {
            assert!(code.contains("theme.foo"), "{target}: {code}");
        } else {
            assert!(code.contains("ThemeContext"), "{target}: {code}");
        }
    }

    let _ = fs::remove_dir_all(&out);
}
