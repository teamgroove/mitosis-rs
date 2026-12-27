# Review do8j class-merge-do8j

- lane: feat/class-merge-do8j → not merged
- range: git diff main...feat/class-merge-do8j      (files touched: 2)
- reviewer: fresh general subagent, read-only except this file
- date: 2026-12-27T04:50Z

Tip reviewed: `141ec22` (`Merge branch 'main' into feat/class-merge-do8j`, which includes main's
gate fix `6997ff8`). Merge-base with main is `6997ff8`; lane diff vs main is exactly
`M crates/core/src/builder/mod.rs` and `A testdata/challenges/class-and-classname.lite.tsx`.
`git status --porcelain` in the lane was clean before and after every command.

## Gate, run by the reviewer itself

Run in `/home/agents/workspace/projects/mitosis-rs-wt/class-merge-do8j` as `./scripts/check.sh .`.
Overall exit 0, final line `GREEN — mergeable.`

| step | command | result |
|---|---|---|
| 0/6 build | `cargo build --workspace --locked --bins` | ok |
| 1/6 test | `cargo test --workspace --quiet` | 200 tests, 200 pass, 0 fail, 0 ignored (19 suites) |
| 2/6 clippy | `./scripts/clippy.sh` | ok / 0 warnings with `-D warnings` |
| 3/6 goldens | `python3 scripts/compare.py` | 36/36 identical (6 components × IR + react/svelte/vue/html/solid), GREEN |
| 4/6 python component | `./scripts/check-python-component.sh --source-only` | GREEN / NOTE: bundled component is older than this branch's core (expected off main; artifact refreshed on main) |
| 5/6 local paths | `python3 scripts/check-no-local-paths.py` | ok / no machine-local absolute paths in 60 published files |

## Acceptance (from the bean and lane spec)

- [x] `class` and `className` merge in source order with one `class` entry — `build_element` collects both normalised names into `class_parts` in attribute order; `merge_class_attribute` writes one property or one binding, never both. All four fixture combinations match the claimed IR/emitted values.
- [x] Whitespace semantics / null-undefined guard preserved — `join_class_text` adds a space only when neither boundary has whitespace; static+static joins with one space (`"static-a static-b"`), static+expr is `"card " + ((expr) ?? "")`, expr+expr joins with `" "`, expr+static keeps static second (`((expr) ?? "") + " card"`); `((expr) ?? "")` prevents null/undefined tokens. Boundary-whitespace unit test passes.
- [x] Single-attribute output shape and insertion slot unchanged — `single_class_attribute_keeps_its_previous_shape` covers static, `className`, dynamic binding and bare `class`; `class_property_keeps_its_slot_among_other_attributes` asserts `class="a" id="panel" className="b" title="t"` yields properties `["class","id","title"]`; 36/36 goldens byte-identical confirms no output regression.
- [x] Both values appear in emitted class in React, Vue, Svelte and CSS targets; no duplicate class attributes — compiled `testdata/challenges/class-and-classname.lite.tsx` for react/vue/svelte/html/solid in standard and `--compat` modes. Programmatic scan of emitted opening tags found 0 tags with >1 `class`/`className`/`:class` attribute in all 10 runs; `static-a`, `static-b`, `card`, `card--active` and `extraClass` are present in every target. React/Vue/Svelte/HTML/Solid each emit one merged class per element (HTML assigns via one `el.className =`).
- [x] CSS-prop generated class coexists with merged class — unit test `merged_class_binding_coexists_with_a_css_prop` passes; temp fixture `class="card" className={props.extra} css={{ color: 'red' }}` compiled for all five targets, producing one combined class in Vue (`"div-css-merge " + (("card " + ((extra) ?? "")) ?? "")`), Svelte (`"div " + (("card " + ((extra) ?? "")) ?? "")`), HTML (`"css-merge-1 " + (("card " + ((props.extra) ?? "")) ?? "")`) and merged class plus inline style in React/Solid.
- [x] Function-valued class rejected with clear error — temp fixture fails exit 1: `builder: <input>: attr.class: class and className cannot be merged when one of them is a function`; unit test `class_and_class_name_function_values_cannot_be_merged` passes.
- [x] Fixture and tests cover all combinations — `testdata/challenges/class-and-classname.lite.tsx` covers static+static, static+dynamic, dynamic+static and dynamic+dynamic with mixed `class`/`className` source orders; all six new builder tests pass.
- [x] `challenges.py class-and-classname` expected MISMATCH vs original — `TARGETS=react,vue,svelte,html,solid python3 scripts/challenges.py class-and-classname` reports 0/5 green (all five MISMATCH). Original CLI warns `[div]: Ended up with both a property and binding for 'class'`, emits duplicate `className` attributes for static+dynamic/dynamic+static, and drops one value for dynamic+dynamic; ours emits one combined attribute.
- [x] Goldens and components byte-identical to main — `git diff --exit-code main...feat/class-merge-do8j -- testdata/golden testdata/components` exits 0; compare.py is 36/36 identical.
- [x] Scope clean; wasm/source artifact is main side — lane diff touches only `crates/core/src/builder/mod.rs` and `testdata/challenges/class-and-classname.lite.tsx`; `git diff --exit-code main...feat/class-merge-do8j -- adapters/python` exits 0. No docs, beans, scripts, `check.sh`, goldens, components or other source edits in the lane.
- [x] Docs row coordinator-owned (not failed) — `docs/content/JSX-LITE.md:552` is unchanged on the lane and still says `partial` with the old overwrite wording and outdated `builder/mod.rs:988-993` reference; counts at `:554` still read **18 supported, 3 partial, 0 missing**. Coordinator should move the row to `supported` (source-order merge, one emitted attribute, whitespace/null semantics) and set counts to **20 supported, 0 partial, 0 missing** once all lanes are merged.
- [x] Gate green — steps 0–3 and 5 pass; step 4/6 prints the expected off-main NOTE and exits 0; overall `GREEN — mergeable.`

## Findings

- P3 (coordinator-owned, non-blocking): update `docs/content/JSX-LITE.md` `class` / `className` row and counts after merge as noted above; no lane change required.
- P3 (non-blocking edge note): in `merged_class_value`, a `ClassPart::Placeholder` is ignored when merged with another class attribute, while a single placeholder still installs a binding via `out_binding_placeholder`; existing single-attribute behavior and normal string/expression cases are unaffected.

## VERDICT: pass

Code merge logic, fixture, tests, target outputs, scope and goldens satisfy acceptance, and the reviewer-run gate is GREEN — mergeable with step 4/6's expected off-main NOTE.
