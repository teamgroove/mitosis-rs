//! Prop types survive the trip from source to IR, and the React `.d.ts` sidecar
//! describes the component's real prop surface.
use mitosis_rs_core::codegen::{generate, generate_types, supports_type_sidecar, Options};
use mitosis_rs_core::{build, build_compat};
use serde_json::Value;

const CARD: &str = include_str!("../../../testdata/typed/card.lite.tsx");
const BADGE: &str = include_str!("../../../testdata/typed/badge.lite.tsx");
const TOGGLE: &str = include_str!("../../../testdata/typed/toggle.lite.tsx");
const PLAIN: &str = include_str!("../../../testdata/typed/plain.lite.tsx");
const PROFILE: &str = include_str!("../../../testdata/typed-targets/profile.lite.tsx");
const VUE_DEFAULTS: &str = include_str!("../../../testdata/typed-targets/vue-defaults.lite.tsx");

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
fn sidecars_are_emitted_for_the_five_typed_targets() {
    let component = ir(CARD);
    for (target, label) in [
        ("react", "React"),
        ("solid", "Solid"),
        ("vue", "Vue"),
        ("svelte", "Svelte"),
        ("angular", "Angular"),
    ] {
        assert!(supports_type_sidecar(target), "{target}");
        let declaration = generate_types(target, &component, "card.lite.tsx")
            .unwrap_or_else(|err| panic!("{target}: {err}"));
        assert!(declaration.contains("export interface CardProps {"), "{target}: {declaration}");
        assert!(
            declaration.contains(&format!("for the {label} target.")),
            "{target}: {declaration}"
        );
    }

    // Vue, Svelte and Angular get target-shaped declarations.
    let vue = generate_types("vue", &component, "card.lite.tsx").expect("vue");
    assert!(vue.contains("import type { DefineComponent } from \"vue\";"), "{vue}");
    assert!(vue.contains("declare const Card: DefineComponent<CardProps>;"), "{vue}");
    let svelte = generate_types("svelte", &component, "card.lite.tsx").expect("svelte");
    assert!(svelte.contains("export declare class Card {"), "{svelte}");
    assert!(svelte.contains("$$prop_def: CardProps;"), "{svelte}");
    let angular = generate_types("angular", &component, "card.lite.tsx").expect("angular");
    assert!(angular.contains("export declare class Card {"), "{angular}");
    assert!(angular.contains("  title: string;"), "{angular}");

    for target in ["html", "qwik", "lit", "alpine", "mitosis"] {
        assert!(!supports_type_sidecar(target), "{target}");
        let err = generate_types(target, &component, "card.lite.tsx")
            .expect_err("other targets have no type sidecar");
        assert!(err.contains(target), "{err}");
        assert!(err.contains("supported: react, solid, vue, svelte, angular"), "{err}");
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

        for target in ["react", "solid", "vue", "svelte", "angular"] {
            for options in [
                Options::COMPAT,
                Options::MODERN,
                Options::COMPAT.with_types(true),
            ] {
                let out = generate(target, &typed, path, options).expect("generation");
                let out_without =
                    generate(target, &without_types, path, options).expect("generation");
                assert_eq!(
                    out, out_without,
                    "types leaked into the {target} output of {path}"
                );
                assert!(
                    !out.contains("Props"),
                    "types leaked into {target} {path}:\n{out}"
                );
                assert!(
                    !out.contains("interface "),
                    "types leaked into {target} {path}:\n{out}"
                );
                assert!(
                    !out.contains("lang=\"ts\""),
                    "types leaked into {target} {path}:\n{out}"
                );
            }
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
    for target in ["react", "solid", "vue", "svelte", "angular"] {
        let compat =
            generate(target, &component, "card.lite.tsx", Options::COMPAT).expect("compat");
        let compat_typed = generate(
            target,
            &component,
            "card.lite.tsx",
            Options::COMPAT.with_types(true),
        )
        .expect("compat");
        assert_eq!(compat, compat_typed, "{target}");
        assert!(!compat_typed.contains("interface "), "{target}: {compat_typed}");
    }
}

#[test]
fn typed_inline_targets_carry_their_prop_annotations() {
    let card = ir(CARD);
    let plain = ir(PLAIN);

    // Solid: same shape as React, typed `props` parameter + inline interface.
    let solid = generate(
        "solid",
        &card,
        "card.lite.tsx",
        Options::MODERN.with_types(true),
    )
    .expect("solid");
    assert!(solid.contains("interface CardProps {"), "{solid}");
    assert!(solid.contains("function Card(props: CardProps) {"), "{solid}");
    let solid_plain = generate(
        "solid",
        &plain,
        "plain.lite.tsx",
        Options::MODERN.with_types(true),
    )
    .expect("solid");
    assert!(solid_plain.contains("function Plain(props: any) {"), "{solid_plain}");
    assert!(!solid_plain.contains("interface "), "{solid_plain}");

    // Vue: defineProps in <script setup lang="ts">, no runtime props array when
    // a declared prop surface exists; untyped props stay any via the runtime array.
    let vue = generate(
        "vue",
        &card,
        "card.lite.tsx",
        Options::MODERN.with_types(true),
    )
    .expect("vue");
    assert!(vue.contains("<script lang=\"ts\">"), "{vue}");
    assert!(vue.contains("<script setup lang=\"ts\">"), "{vue}");
    assert!(vue.contains("interface CardProps {"), "{vue}");
    assert!(vue.contains("defineProps<CardProps>();"), "{vue}");
    assert!(vue.contains("  status: \"on\" | \"off\";"), "{vue}");
    assert!(!vue.contains("props: ["), "{vue}");
    let vue_plain = generate(
        "vue",
        &plain,
        "plain.lite.tsx",
        Options::MODERN.with_types(true),
    )
    .expect("vue");
    assert!(vue_plain.contains("<script lang=\"ts\">"), "{vue_plain}");
    assert!(!vue_plain.contains("script setup"), "{vue_plain}");
    assert!(!vue_plain.contains("interface "), "{vue_plain}");

    // Svelte: lang="ts" + typed `export let` annotations; optional props get
    // `= undefined` so a consumer may omit them.
    let svelte = generate(
        "svelte",
        &card,
        "card.lite.tsx",
        Options::MODERN.with_types(true),
    )
    .expect("svelte");
    assert!(svelte.contains("<script lang=\"ts\">"), "{svelte}");
    assert!(svelte.contains("export let title: string;"), "{svelte}");
    assert!(svelte.contains("export let count: number | undefined = undefined;"), "{svelte}");
    assert!(svelte.contains("export let status: \"on\" | \"off\";"), "{svelte}");
    assert!(svelte.contains("export let onSelect: (...args: any[]) => any;"), "{svelte}");
    let svelte_plain = generate(
        "svelte",
        &plain,
        "plain.lite.tsx",
        Options::MODERN.with_types(true),
    )
    .expect("svelte");
    assert!(svelte_plain.contains("<script lang=\"ts\">"), "{svelte_plain}");
    assert!(svelte_plain.contains("export let anything: any;"), "{svelte_plain}");

    // Angular: typed @Input() fields on the generated class; @Output stays
    // EventEmitter<any> because event-handler signatures remain Any.
    let angular = generate(
        "angular",
        &card,
        "card.lite.tsx",
        Options::MODERN.with_types(true),
    )
    .expect("angular");
    assert!(angular.contains("@Input() title!: string;"), "{angular}");
    assert!(angular.contains("@Input() count?: number;"), "{angular}");
    assert!(angular.contains("@Input() status!: \"on\" | \"off\";"), "{angular}");
    assert!(angular.contains("@Input() tags!: string[];"), "{angular}");
    assert!(angular.contains("@Output() onSelect = new EventEmitter<any>();"), "{angular}");
    let angular_plain = generate(
        "angular",
        &plain,
        "plain.lite.tsx",
        Options::MODERN.with_types(true),
    )
    .expect("angular");
    assert!(angular_plain.contains("@Input() anything!: any;"), "{angular_plain}");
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

#[test]
fn angular_sidecar_describes_only_the_emitted_input_members() {
    let component = ir(PROFILE);
    let component_out = generate(
        "angular",
        &component,
        "profile.lite.tsx",
        Options::MODERN.with_types(true),
    )
    .expect("angular component");
    let declaration =
        generate_types("angular", &component, "profile.lite.tsx").expect("angular sidecar");

    // The emitted class has typed @Input fields for the template inputs and an
    // @Output EventEmitter for the handler; children is not a class member.
    assert!(component_out.contains("@Input() name!: string;"), "{component_out}");
    assert!(component_out.contains("@Input() age?: number;"), "{component_out}");
    assert!(
        component_out.contains("@Output() onSave = new EventEmitter<any>();"),
        "{component_out}"
    );
    assert!(!component_out.contains("children"), "{component_out}");

    // The sidecar mirrors that surface: no callback-typed onSave and no children.
    assert!(declaration.contains("  name: string;"), "{declaration}");
    assert!(declaration.contains("  age?: number;"), "{declaration}");
    assert!(declaration.contains("  active: boolean;"), "{declaration}");
    assert!(declaration.contains("  level: \"basic\" | \"pro\";"), "{declaration}");
    assert!(declaration.contains("  tags: string[];"), "{declaration}");
    assert!(!declaration.contains("onSave"), "{declaration}");
    assert!(!declaration.contains("children"), "{declaration}");
    assert!(!declaration.contains("(...args: any[]) => any"), "{declaration}");
    assert!(declaration.contains("export declare class Profile {"), "{declaration}");
}

#[test]
fn vue_with_defaults_emits_the_macro_when_default_props_exist() {
    let component = ir(VUE_DEFAULTS);
    let emitted = generate(
        "vue",
        &component,
        "vue-defaults.lite.tsx",
        Options::MODERN.with_types(true),
    )
    .expect("vue component");
    assert!(emitted.contains("withDefaults(defineProps<DefaultsProps>(), {"), "{emitted}");
    assert!(emitted.contains("  count: 2,"), "{emitted}");
    assert!(emitted.contains("  active: true,"), "{emitted}");
    assert!(!emitted.contains("defineProps<DefaultsProps>();"), "{emitted}");

    let declaration =
        generate_types("vue", &component, "vue-defaults.lite.tsx").expect("vue sidecar");
    assert!(declaration.contains("interface DefaultsProps {"), "{declaration}");
    assert!(declaration.contains("  count?: number;"), "{declaration}");
    assert!(declaration.contains("DefineComponent<DefaultsProps>"), "{declaration}");
}
