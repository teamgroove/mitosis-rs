#[allow(dead_code)]
#[path = "../src/ir.rs"]
mod ir;

#[allow(dead_code)]
#[path = "../src/builder/mod.rs"]
mod builder;

#[test]
fn nicht_abbildbarer_use_store_bricht_mit_datei_feld_und_grund_ab() {
    let generator = r#"
export default function GenStore(props) {
  const state = useStore({
    *items() { yield 1; },
  });
  return <div>{state.items}</div>;
}
"#;
    let err = builder::build_with_file(generator, "src/gen-store.lite.tsx")
        .expect_err("Generator-Methode im useStore darf nicht still akzeptiert werden");
    assert!(
        err.starts_with("src/gen-store.lite.tsx: state.items: "),
        "Dateiname und Feld fehlen: {err}"
    );
    assert!(err.contains("Generator-Methoden"), "Grund fehlt: {err}");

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
        .expect_err("Spread im useStore darf nicht still ignoriert werden");
    assert!(
        err.starts_with("src/spread-store.lite.tsx: state: "),
        "Dateiname und Feld fehlen: {err}"
    );
    assert!(err.contains("Spread-Eigenschaften"), "Grund fehlt: {err}");
}
