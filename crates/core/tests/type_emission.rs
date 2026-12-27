//! Prop types survive the trip from source to IR, and the React `.d.ts` sidecar
//! describes the component's real prop surface.
use mitosis_rs_core::codegen::{generate, generate_types, supports_type_sidecar, Options};
use mitosis_rs_core::{build, build_compat};
use serde_json::Value;

const CARD: &str = include_str!("../../../testdata/typed/card.lite.tsx");
const BADGE: &str = include_str!("../../../testdata/typed/badge.lite.tsx");
const TOGGLE: &str = include_str!("../../../testdata/typed/toggle.lite.tsx");
const PLAIN: &str = include_str!("../../../testdata/typed/plain.lite.tsx");

fn ir(source: &str) -> Value {
    build(source).expect("fixture builds")
}

#[test]
fn props_parameter_annotation_reaches_the_ir() {
    let component = ir(CARD);
    let props = &component["types"]["props"];

    assert_eq!(props["title"]["type"]["kind"], "string");
    assert!(props["title"].get("optional").is_none(), "title is required");

    assert_eq!(props["count"]["type"]["kind"], "number");
    assert_eq!(props["count"]["optional"], true);

    assert_eq!(props["onSelect"]["type"]["kind"], "function");

    assert_eq!(props["tags"]["type"]["kind"], "array");
    assert_eq!(props["tags"]["type"]["value"]["kind"], "string");

    assert_eq!(props["meta"]["type"]["kind"], "object");

    // A literal union keeps its members, already quoted as TypeScript literal source.
    assert_eq!(props["status"]["type"]["kind"], "literal");
    assert_eq!(props["status"]["type"]["value"], serde_json::json!(["\"on\"", "\"off\""]));

    assert_eq!(props["children"]["type"]["kind"], "any");
    assert_eq!(props["children"]["optional"], true);
}

#[test]
fn metadata_props_and_undefined_unions_reach_the_ir() {
    // No props annotation at all: `useMetadata({ props })` is the declaration.
    let badge = ir(BADGE);
    let props = &badge["types"]["props"];
    assert_eq!(props["label"]["type"]["kind"], "string");
    assert_eq!(props["count"]["type"]["kind"], "number");
    assert_eq!(props["tone"]["type"]["kind"], "boolean");
    assert_eq!(props["onPress"]["type"]["kind"], "function");
    assert_eq!(props["children"]["type"]["kind"], "node");
    // Metadata cannot express "required", so declared props are optional.
    assert_eq!(props["label"]["optional"], true);

    // `selected: string | undefined` and `items: Array<number>`.
    let toggle = ir(TOGGLE);
    let props = &toggle["types"]["props"];
    assert_eq!(props["selected"]["type"]["kind"], "string");
    assert_eq!(props["selected"]["optional"], true);
    assert_eq!(props["items"]["type"]["kind"], "array");
    assert_eq!(props["items"]["type"]["value"]["kind"], "number");
    assert_eq!(props["label"]["optional"], true);
    assert_eq!(props["onChange"]["type"]["kind"], "function");
}

#[test]
fn untyped_props_leave_the_ir_unchanged() {
    let component = ir(PLAIN);
    assert!(
        component.get("types").is_none(),
        "an untyped component must not gain a types key: {}",
        component["types"]
    );
}

#[test]
fn declaration_declares_the_interface_and_signature() {
    let component = ir(CARD);
    let declaration = generate_types("react", &component, "src/card.lite.tsx").expect("declaration");

    assert!(declaration.contains("export interface CardProps {"), "{declaration}");
    assert!(declaration.contains("  title: string;"), "{declaration}");
    assert!(declaration.contains("  count?: number;"), "{declaration}");
    assert!(
        declaration.contains("  status: \"on\" | \"off\";"),
        "{declaration}"
    );
    assert!(declaration.contains("  tags: string[];"), "{declaration}");
    assert!(
        declaration.contains("export declare function Card(props: CardProps): any;"),
        "{declaration}"
    );
    assert!(declaration.contains("export default Card;"), "{declaration}");
    // Provenance is in the header, and the sidecar never contains the component body.
    assert!(declaration.contains("card.lite.tsx"), "{declaration}");
    assert!(!declaration.contains("return ("), "{declaration}");
}

#[test]
fn untyped_component_declares_any_and_says_so() {
    let component = ir(PLAIN);
    let declaration = generate_types("react", &component, "plain.lite.tsx").expect("declaration");
    assert!(
        declaration.contains("declares no props type, so its props are typed as `any`"),
        "{declaration}"
    );
    assert!(declaration.contains("export type PlainProps = any;"), "{declaration}");
    assert!(
        declaration.contains("export declare function Plain(props: PlainProps): any;"),
        "{declaration}"
    );
}

#[test]
fn sidecar_is_a_react_only_artifact_in_phase_one() {
    let component = ir(CARD);
    assert!(supports_type_sidecar("react"));
    for target in ["svelte", "vue", "solid", "html"] {
        assert!(!supports_type_sidecar(target), "{target}");
        let err = generate_types(target, &component, "card.lite.tsx")
            .expect_err("only react emits a sidecar in phase 1");
        assert!(err.contains(target), "{err}");
    }
}

#[test]
fn prop_types_never_change_the_emitted_component() {
    // Types are a sidecar artifact. If the IR carries them, codegen must produce the
    // byte-identical component — otherwise `--compat` (which records no types at all)
    // would diverge from standard mode.
    for (source, path) in [
        (CARD, "card.lite.tsx"),
        (BADGE, "badge.lite.tsx"),
        (TOGGLE, "toggle.lite.tsx"),
    ] {
        let typed = build_compat(source).expect("compat IR");
        assert!(
            typed.get("types").is_none(),
            "compat IR must not gain types for {path}"
        );
        let mut without_types = typed.clone();
        without_types.as_object_mut().expect("object").remove("types");

        for options in [Options::COMPAT, Options::MODERN] {
            let out = generate("react", &typed, path, options).expect("generation");
            let out_without = generate("react", &without_types, path, options).expect("generation");
            assert_eq!(out, out_without, "types leaked into the output of {path}");
            assert!(!out.contains("Props"), "types leaked into {path}:\n{out}");
            assert!(!out.contains("interface "), "types leaked into {path}:\n{out}");
        }
    }
}

#[test]
fn typed_tsx_component_carries_its_own_props_interface() {
    // `types: true` + `options.react.typescript: true` emits a `.tsx`, and TypeScript
    // resolves `.tsx` before the `.d.ts` next to it. The component therefore has to
    // declare the props itself, or consumers get untyped props.
    let component = ir(CARD);
    let out = generate(
        "react",
        &component,
        "card.lite.tsx",
        Options::MODERN.with_types(true),
    )
    .expect("generation");
    assert!(out.contains("interface CardProps {"), "{out}");
    assert!(out.contains("  title: string;"), "{out}");
    assert!(out.contains("  count?: number;"), "{out}");
    assert!(out.contains("function Card(props: CardProps) {"), "{out}");

    // No declared props: the same honest `any` the sidecar uses.
    let plain = ir(PLAIN);
    let out = generate(
        "react",
        &plain,
        "plain.lite.tsx",
        Options::MODERN.with_types(true),
    )
    .expect("generation");
    assert!(out.contains("function Plain(props: any) {"), "{out}");
    assert!(!out.contains("interface "), "{out}");
}

#[test]
fn compatibility_mode_never_carries_types() {
    // The build never combines the two, and the CLI refuses the combination, but the
    // gate must not depend on that: compat bytes stay type-free whatever is asked.
    let component = ir(CARD);
    let compat = generate("react", &component, "card.lite.tsx", Options::COMPAT).expect("compat");
    let compat_typed = generate(
        "react",
        &component,
        "card.lite.tsx",
        Options::COMPAT.with_types(true),
    )
    .expect("compat");
    assert_eq!(compat, compat_typed);
    assert!(!compat_typed.contains("interface "), "{compat_typed}");
}

#[test]
fn null_in_a_union_is_not_silently_dropped() {
    // `string | null` must not become a required `string`: null is not part of the
    // vocabulary, so `any` is the honest answer. `undefined` still means optional.
    let component = build(
        r#"export default function N(props: {
  label: string | null;
  other: number | undefined;
  plain: string;
}) {
  return <div>{props.plain}</div>;
}"#,
    )
    .expect("valid component");
    let props = &component["types"]["props"];
    assert_eq!(props["label"]["type"]["kind"], "any");
    assert!(
        props["label"].get("optional").is_none(),
        "null does not make a prop optional"
    );
    assert_eq!(props["other"]["type"]["kind"], "number");
    assert_eq!(props["other"]["optional"], true);
}
