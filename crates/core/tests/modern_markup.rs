use mitosis_rs_core::build;
use mitosis_rs_core::codegen::{Options, generate};

const COUNTER: &str = r#"import { useState, Show, For } from '@builder.io/mitosis';

export default function Counter(props) {
  const [count, setCount] = useState(0);
  const [items, setItems] = useState(['a', 'b']);

  return (
    <div css={{ color: 'red', padding: '8px' }}>
      <button onClick={() => setCount(count + 1)}>+</button>
      <Show when={count > 0}><span>{count}</span></Show>
      <For each={items}>{(item) => <p>{item}</p>}</For>
    </div>
  );
}
"#;

fn generate_for(source: &str, target: &str, options: Options) -> String {
    let component = build(source).expect("valid component");
    generate(target, &component, "counter.lite.tsx", options).expect("generation")
}

#[test]
fn modern_webcomponent_emits_data_bind_not_data_el() {
    let out = generate_for(COUNTER, "webcomponent", Options::MODERN);
    assert!(
        !out.contains("data-el"),
        "data-el leaked into modern output:\n{out}"
    );
    assert!(
        out.contains("data-bind="),
        "binding attribute missing:\n{out}"
    );
    assert!(out.contains("[data-bind="), "binding query missing:\n{out}");
}

#[test]
fn compat_webcomponent_keeps_data_el() {
    let out = generate_for(COUNTER, "webcomponent", Options::COMPAT);
    assert!(out.contains("data-el="), "compat lost data-el:\n{out}");
    assert!(
        out.contains("[data-el="),
        "compat query lost data-el:\n{out}"
    );
}

#[test]
fn modern_templates_drop_placeholder_comments() {
    for target in ["webcomponent", "html"] {
        let out = generate_for(COUNTER, target, Options::MODERN);
        assert!(
            !out.contains("<!--"),
            "{target} modern template kept placeholder comment:\n{out}"
        );
        assert!(
            out.contains("<template") && out.contains("></template>"),
            "{target} modern output lost its template binding:\n{out}"
        );
    }
}

#[test]
fn compat_templates_keep_placeholder_comments() {
    for target in ["webcomponent", "html"] {
        let out = generate_for(COUNTER, target, Options::COMPAT);
        assert!(
            out.contains("<!-- state.count -->") && out.contains("<!-- item -->"),
            "{target} compat lost placeholder comments:\n{out}"
        );
    }
}

#[test]
fn modern_scopes_css_to_component_class_and_keeps_author_class() {
    for target in ["webcomponent", "html"] {
        let out = generate_for(COUNTER, target, Options::MODERN);
        assert!(
            out.contains("class=\"counter-1\""),
            "{target} modern missing scoped class:\n{out}"
        );
        assert!(
            out.contains("<style>") && out.contains(".counter-1 {"),
            "{target} modern missing style block/rule:\n{out}"
        );
        assert!(
            !out.contains("class=\"div\""),
            "{target} modern emitted element-name class:\n{out}"
        );
        assert!(
            !out.contains(".div {"),
            "{target} modern emitted dead element-name rule:\n{out}"
        );
        assert!(
            !out.contains("style=\""),
            "{target} modern injected inline style from CSS:\n{out}"
        );

        let authored = r#"export default function Card() {
  return <div class="card real" css={{ color: 'red' }}>hello</div>;
}"#;
        let out = generate_for(authored, target, Options::MODERN);
        assert!(
            out.contains("class=\"card real card-1\""),
            "{target} modern did not append scoped class to author class:\n{out}"
        );
        assert!(
            !out.contains("style=\""),
            "{target} modern injected inline style for authored class:\n{out}"
        );
    }
}

#[test]
fn compat_keeps_generated_element_class() {
    for target in ["webcomponent", "html"] {
        let out = generate_for(COUNTER, target, Options::COMPAT);
        assert!(
            out.contains("class=\"div\""),
            "{target} compat lost the original element-name class:\n{out}"
        );
        assert!(
            out.contains(".div {"),
            "{target} compat lost the original style rule:\n{out}"
        );
    }
}
