use std::ffi::{CStr, CString};
use std::path::PathBuf;
use std::ptr;
use std::sync::{Arc, Barrier};
use std::thread;

use mitosis_rs_capi::{
    mitosis_rs_compile_ir, mitosis_rs_compile_lite, mitosis_rs_free, mitosis_rs_last_error,
    mitosis_rs_targets, mitosis_rs_version,
};
use mitosis_rs_core::codegen::{self, Options, TARGETS};

fn fixture(name: &str) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join("testdata/components")
        .join(name);
    std::fs::read_to_string(&path).unwrap_or_else(|err| panic!("read {}: {err}", path.display()))
}

const SIMPLE_SOURCE: &str = "export default function Box() { return <div />; }";

fn cstring(value: &str) -> CString {
    CString::new(value).expect("test input has no NUL")
}

fn compile_lite(source: &str, target: &str) -> *mut std::os::raw::c_char {
    let source = cstring(source);
    let target = cstring(target);
    mitosis_rs_compile_lite(source.as_ptr(), target.as_ptr())
}

fn compile_ir(ir_json: &str, target: &str) -> *mut std::os::raw::c_char {
    let ir_json = cstring(ir_json);
    let target = cstring(target);
    mitosis_rs_compile_ir(ir_json.as_ptr(), target.as_ptr())
}

fn take_string(pointer: *mut std::os::raw::c_char) -> Option<String> {
    if pointer.is_null() {
        return None;
    }
    let text = unsafe { CStr::from_ptr(pointer) }
        .to_str()
        .expect("returned string is UTF-8")
        .to_owned();
    unsafe { mitosis_rs_free(pointer) };
    Some(text)
}

fn last_error() -> Option<String> {
    take_string(mitosis_rs_last_error())
}

fn expected_lite(source: &str, target: &str) -> String {
    let component = mitosis_rs_core::build(source).expect("valid fixture");
    let code = codegen::generate(target, &component, "component.lite.tsx", Options::MODERN)
        .expect("target generates");
    format!("{}\n", code.trim_end_matches('\n'))
}

#[test]
fn targets_is_json_array_of_the_21_core_targets() {
    let raw = take_string(mitosis_rs_targets()).expect("targets string");
    let parsed: Vec<String> = serde_json::from_str(&raw).expect("targets is JSON array");
    assert_eq!(parsed.len(), 21);
    let expected: Vec<String> = TARGETS.iter().map(|target| (*target).to_string()).collect();
    assert_eq!(parsed, expected);
}

#[test]
fn version_is_the_crate_version_and_static() {
    let pointer = mitosis_rs_version();
    assert!(!pointer.is_null());
    let version = unsafe { CStr::from_ptr(pointer) }
        .to_str()
        .expect("version is UTF-8");
    assert_eq!(version, env!("CARGO_PKG_VERSION"));
    assert!(!version.is_empty());
    // Do not pass the static version pointer to mitosis_rs_free.
}

#[test]
fn compile_lite_matches_core_for_react_vue_svelte() {
    for fixture_name in ["counter.lite.tsx", "button.lite.tsx"] {
        let source = fixture(fixture_name);
        for target in ["react", "vue", "svelte"] {
            let out = take_string(compile_lite(&source, target))
                .unwrap_or_else(|| panic!("{fixture_name} -> {target} failed: {:?}", last_error()));
            assert_eq!(out, expected_lite(&source, target), "{fixture_name} -> {target}");
            assert!(out.ends_with('\n'), "missing trailing newline");
            assert!(!out.ends_with("\n\n"), "more than one trailing newline");
        }
    }
    assert_eq!(last_error(), None, "successful calls clear last_error");
}

#[test]
fn compile_ir_matches_lite_and_tolerates_version_field() {
    let source = fixture("counter.lite.tsx");
    let component = mitosis_rs_core::build(&source).expect("valid fixture");
    let ir = serde_json::to_string_pretty(&component).expect("IR serializes");
    for target in ["react", "vue", "svelte"] {
        let from_ir = take_string(compile_ir(&ir, target))
            .unwrap_or_else(|| panic!("IR -> {target} failed: {:?}", last_error()));
        assert_eq!(from_ir, expected_lite(&source, target), "IR -> {target}");

        let mut versioned = component.clone();
        versioned
            .as_object_mut()
            .expect("IR object")
            .insert("version".to_string(), serde_json::json!(1));
        let versioned_ir = serde_json::to_string_pretty(&versioned).expect("versioned IR");
        let from_versioned = take_string(compile_ir(&versioned_ir, target))
            .unwrap_or_else(|| panic!("versioned IR -> {target} failed: {:?}", last_error()));
        assert_eq!(from_versioned, from_ir, "versioned IR -> {target}");
    }
}

#[test]
fn null_inputs_return_null_with_readable_error() {
    let source = cstring(SIMPLE_SOURCE);
    let target = cstring("react");

    let cases = [
        mitosis_rs_compile_lite(ptr::null(), target.as_ptr()),
        mitosis_rs_compile_lite(source.as_ptr(), ptr::null()),
        mitosis_rs_compile_ir(ptr::null(), target.as_ptr()),
        mitosis_rs_compile_ir(source.as_ptr(), ptr::null()),
    ];
    for pointer in cases {
        assert!(pointer.is_null());
        let error = last_error().expect("null input sets last_error");
        assert!(!error.is_empty());
        assert!(error.contains("null"), "{error}");
    }
}

#[test]
fn empty_source_and_empty_target_are_errors() {
    assert!(compile_lite("", "react").is_null());
    let error = last_error().expect("empty source error");
    assert!(!error.is_empty());

    assert!(compile_lite(SIMPLE_SOURCE, "").is_null());
    let error = last_error().expect("empty target error");
    assert!(error.contains("unknown target"), "{error}");

    assert!(compile_ir("", "react").is_null());
    let error = last_error().expect("empty IR error");
    assert!(!error.is_empty());
}

#[test]
fn unknown_target_names_the_target() {
    let pointer = compile_lite(SIMPLE_SOURCE, "bogus-target");
    assert!(pointer.is_null());
    let error = last_error().expect("unknown target error");
    assert!(error.contains("unknown target"), "{error}");
    assert!(error.contains("bogus-target"), "{error}");

    // A later success clears the previous error.
    let ok = compile_lite(SIMPLE_SOURCE, "react");
    assert!(!ok.is_null());
    unsafe { mitosis_rs_free(ok) };
    assert_eq!(last_error(), None);
}

#[test]
fn bad_ir_reports_json_or_missing_field() {
    assert!(compile_ir("not json", "react").is_null());
    let error = last_error().expect("invalid JSON error");
    assert!(error.contains("invalid IR JSON"), "{error}");

    assert!(compile_ir(r#"{"@type":"@builder.io/mitosis/component"}"#, "react").is_null());
    let error = last_error().expect("missing field error");
    assert!(error.contains("invalid IR"), "{error}");
    assert!(error.contains("name"), "error names the missing field: {error}");

    assert!(compile_lite("export default function Broken( {", "react").is_null());
    let error = last_error().expect("bad source error");
    assert!(!error.is_empty());
}

#[test]
fn last_error_is_isolated_per_thread() {
    let barrier = Arc::new(Barrier::new(3));
    let handles: Vec<_> = ["thread-a-bad", "thread-b-bad"]
        .into_iter()
        .map(|bad_target| {
            let barrier = Arc::clone(&barrier);
            thread::spawn(move || {
                let pointer = compile_lite(SIMPLE_SOURCE, bad_target);
                assert!(pointer.is_null());
                barrier.wait();
                let error = last_error().expect("thread-local error present");
                assert!(
                    error.contains(bad_target),
                    "thread saw another thread's error: {error}"
                );
                barrier.wait();
                barrier.wait();
                // The success on the other thread below must not clear this thread.
                let error = last_error().expect("error survives until next call on this thread");
                assert!(error.contains(bad_target), "{error}");
            })
        })
        .collect();

    barrier.wait();
    // Main thread has its own error slot; reading it must not see either worker.
    let pointer = compile_lite(SIMPLE_SOURCE, "main-bad");
    assert!(pointer.is_null());
    let error = last_error().expect("main error");
    assert!(error.contains("main-bad"), "{error}");
    barrier.wait();
    // Trigger a successful call on main; worker errors must remain intact.
    let ok = compile_lite(SIMPLE_SOURCE, "react");
    assert!(!ok.is_null());
    unsafe { mitosis_rs_free(ok) };
    barrier.wait();

    for handle in handles {
        handle.join().expect("thread finished");
    }
}

#[test]
fn last_error_returns_null_when_no_error() {
    let ok = compile_lite(SIMPLE_SOURCE, "react");
    assert!(!ok.is_null());
    unsafe { mitosis_rs_free(ok) };
    assert_eq!(last_error(), None);
}

#[test]
fn free_null_is_safe() {
    unsafe { mitosis_rs_free(ptr::null_mut()) };
}
