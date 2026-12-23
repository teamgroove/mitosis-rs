#[allow(dead_code)]
#[path = "../src/ir.rs"]
mod ir;

#[allow(dead_code)]
#[path = "../src/builder/mod.rs"]
mod builder;

#[test]
fn unrepresentable_use_store_fails_with_file_field_and_reason() {
    let generator = r#"
export default function GenStore(props) {
  const state = useStore({
    *items() { yield 1; },
  });
  return <div>{state.items}</div>;
}
"#;
    let err = builder::build_with_file(generator, "src/gen-store.lite.tsx")
        .expect_err("generator method in useStore must not be silently accepted");
    assert!(
        err.starts_with("src/gen-store.lite.tsx: state.items: "),
        "filename and field missing: {err}"
    );
    assert!(err.contains("generator methods"), "reason missing: {err}");

    let spread = r#"
export default function SpreadStore(props) {
  const state = useStore({
    ...props.initial,
    count: 1,
  });
  return <div>{state.count}</div>;
}
"#;
    let err = builder::build_with_file(spread, "src/spread-store.lite.tsx")
        .expect_err("spread in useStore must not be silently ignored");
    assert!(
        err.starts_with("src/spread-store.lite.tsx: state: "),
        "filename and field missing: {err}"
    );
    assert!(err.contains("spread properties"), "reason missing: {err}");
}
