---
# mitosis-rs-9c05
title: 'Input path: --from-ir, so a tool can hand over a tree instead of JSX text'
status: completed
type: task
priority: normal
created_at: 2026-12-31T19:37:08Z
updated_at: 2026-12-31T19:57:31Z
---

Input is one-way today. `--emit-ir` prints Mitosis IR as JSON, but nothing reads IR back in:
the only input is `.lite.tsx` on disk or stdin. Any tool that already holds a component tree -
a design tool, an agent, a Figma/Penpot exporter, a plugin - has to *generate JSX source text*
and let us parse it again. That is a text generator feeding a parser, with two places to be
wrong instead of one.

Measured 2026-12-31 while probing blooddesign (anything-that-has-blood/blooddesign): their export
today is HTML, React and a Godot scene, one hand-written emitter per target (`code/tsx.blood`
21 KB, `code/tailwind.blood` 35 KB), and their roadmap adds Unity next. Their design tree maps
cleanly onto our IR, but the only way to hand it over is to string-build `.lite.tsx`.

## Scope

- `--from-ir <file>` (and `-` for stdin): deserialize `ir::Component` (already derives
  Deserialize), then run the same codegen path `-t <target>` uses for source input.
- Same flags compose: `--from-ir ... -t vue --out-dir ...`, and `--emit-types` where it applies.
- Errors name the JSON path that failed, not just `serde`'s line/column.
- The WASM component exposes the same entry, so browser and plugin hosts can use it.
- A `version` field in `--emit-ir` output, so a consumer can refuse IR it does not understand
  instead of mis-reading a newer shape.

## Acceptance (the strict one)

Round-trip for every fixture in `testdata`: `--emit-ir` then `--from-ir -t X` must produce output
**byte-identical** to `-t X` from the source, for all 21 targets. A difference is a finding:
either the IR does not carry what the parser produced, or the codegen reads something else.

- A malformed IR file fails with a message naming the offending field, exit code non-zero.
- `docs/content/CLI.md` documents the pair `--emit-ir` / `--from-ir` and names the version field.
- `./scripts/check.sh` green; recorded goldens byte-identical.

## Non-goals

Not a second IR: no translation layer, no normalisation pass. The contract is our own IR, the
same one `--emit-ir` already prints.

## Summary of Changes

Closed in lane from-ir-9c05 (merged into main as efffc50; verdict pass in reviews/9c05-from-ir-9c05.md; gate 7/7 green, docs build 15 pages). Added --from-ir file/stdin deserialising typed ir::Component then reusing -t codegen path (out-dir --emit-types), JSON-path errors, numeric version 1 in standard --emit-ir with compat omission preserving goldens, regression test 65 fixtures x 21 targets = 1365 cases 0 mismatches; WIT compile-ir export + docs/content/CLI.md and ADAPTERS update; bundled Python wasm refreshed on main. P3 follow-ups ev4b/ew5o created.
