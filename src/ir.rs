// Mitosis-IR als typisierte Strukturen — der Vertrag des ganzen Projekts.
//
// Lane A. Quelle der Wahrheit sind die Goldens unter testdata/golden/*.ir.json,
// erzeugt von Mitosis' eigenem parseJsx. Diese Datei bildet deren Form ab.
//
// Solange sie unvollständig ist, arbeiten builder und gen mit serde_json::Value.
// Das ist Absicht: die Generatoren sollen nicht auf den Vertrag warten müssen.
//
// TODO(Lane A): Strukturen aus den Goldens ableiten:
//   Component { name, imports, exports, meta, refs, state, context, hooks,
//               subComponents, children: Vec<Node>, style, defaultProps, types }
//   Node      { name, properties, bindings, children, meta, scope }
//   Binding   { binding_type, code, type }
//   `#[serde(rename = "@type")]` nicht vergessen — Mitosis schreibt es in jede
//   Komponente und jeden Node.
