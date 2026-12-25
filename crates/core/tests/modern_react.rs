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
        out.contains("function useLocalStore(initial)") && out.contains("new Proxy(initial"),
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

#[test]
fn compat_store_still_uses_valtios_local_proxy() {
    let out = react(STORE_WITH_GETTER, Options::COMPAT);
    assert!(
        out.contains("useLocalProxy("),
        "compat output lost useLocalProxy:\n{out}"
    );
    assert!(
        !out.contains("useLocalStore"),
        "compat output must stay byte-identical and not use the modern helper:\n{out}"
    );
}
