use mitosis_rs_core::codegen::{Options, generate};

const STORE_WITH_GETTER: &str = r#"import { useState, useStore } from '@builder.io/mitosis';
export default function Form(props) {
  const state = useStore({
    name: 'a',
    get upper() { return state.name.toUpperCase(); },
  });
  return <input value={state.name} onChange={(e) => (state.name = e.target.value)} />;
}
"#;

fn react(source: &str, options: Options) -> String {
    let component = mitosis_rs_core::build(source).expect("fixture builds");
    generate("react", &component, "src/Form.lite.tsx", options).expect("react generates")
}

#[test]
fn modern_store_is_self_contained_without_valtio() {
    let out = react(STORE_WITH_GETTER, Options::MODERN);
    assert!(!out.contains("valtio"), "modern output still mentions valtio:\n{out}");
    assert!(
        !out.contains("useLocalProxy"),
        "modern output still uses useLocalProxy:\n{out}"
    );
    assert!(
        out.contains("function useLocalStore(initial)") && out.contains("new Proxy(target"),
        "modern output is missing the local proxy helper:\n{out}"
    );
    assert!(
        out.contains("const state = useLocalStore("),
        "modern output does not mount the local proxy helper:\n{out}"
    );
    assert!(
        out.contains("get upper()") && out.contains("return state.name.toUpperCase()"),
        "modern output lost the state getter:\n{out}"
    );
}

const STORE_WITH_NESTED_AND_GETTER: &str = r#"import { useStore } from '@builder.io/mitosis';
export default function Deep(props) {
  const state = useStore({
    user: { name: 'a' },
    get upper() { return state.user.name.toUpperCase(); },
  });
  return <button onClick={() => (state.user.name = 'b')}>{state.upper}</button>;
}
"#;

#[test]
fn modern_store_wraps_nested_objects_with_stable_cache() {
    let out = react(STORE_WITH_NESTED_AND_GETTER, Options::MODERN);
    assert!(!out.contains("valtio"), "modern output still mentions valtio:\n{out}");
    assert!(
        !out.contains("useLocalProxy"),
        "modern output still uses useLocalProxy:\n{out}"
    );
    assert!(
        out.contains("new WeakMap()")
            && out.contains("cache.set(target, proxy)")
            && out.contains("cache.get(target)"),
        "modern helper is missing the raw-object proxy cache:\n{out}"
    );
    assert!(
        out.contains("get(t, key, receiver)")
            && out.contains("return wrap(Reflect.get(t, key, receiver));"),
        "modern helper get does not recursively wrap nested values:\n{out}"
    );
    assert!(
        out.contains("set(t, key, value)")
            && out.contains("rerender();"),
        "modern helper set does not trigger rerender:\n{out}"
    );
}

#[test]
fn modern_store_renders_getter_and_nested_object() {
    let out = react(STORE_WITH_NESTED_AND_GETTER, Options::MODERN);
    assert!(
        out.contains("user: {") && out.contains("name: \"a\""),
        "modern output lost the nested state object:\n{out}"
    );
    assert!(
        out.contains("get upper()") && out.contains("return state.user.name.toUpperCase()"),
        "modern output lost the state getter:\n{out}"
    );
    assert!(
        out.contains("state.upper") && out.contains("state.user.name = \"b\""),
        "modern output lost the rendered getter or nested write:\n{out}"
    );
}

#[test]
fn compat_store_still_uses_valtios_local_proxy() {
    let out = react(STORE_WITH_NESTED_AND_GETTER, Options::COMPAT);
    assert!(
        out.contains("useLocalProxy("),
        "compat output lost valtio's useLocalProxy:\n{out}"
    );
    assert!(
        !out.contains("useLocalStore") && !out.contains("WeakMap"),
        "compat output must stay byte-identical and not use the modern helper:\n{out}"
    );
}
