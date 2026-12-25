---
title: "Adapter test matrix"
description: "The nine cases every language integration has to prove, and why they are checked mechanically."
group: Guide
order: 3
---
# Adapter test matrix

Every language integration in `adapters/` proves the same nine behaviours against the
WebAssembly component (`wit/compiler.wit`). One matrix, one set of assertions per case —
the languages differ in syntax, not in coverage.

A language counts as covered when `scripts/adapters-test.sh` reports it green **and** the
suite names all nine case ids.

## Contract

1. **Case ids are literal.** Each test carries `t1` … `t9` in its name (`test_t3_compile_svelte`,
   `test('t3 compile svelte')`, `run_case("t3", …)`), so the runner can check coverage
   mechanically instead of trusting a success message.
2. **Input is the shared fixture** `testdata/components/counter.lite.tsx`, read from the repo.
   No adapter invents its own component.
3. **A case passes only on a real assertion** — an error message that merely mentions the case
   is not a pass. Every assertion below is observable in the adapter's public API.
4. **Exit code** of the suite is 0 only when all nine cases pass.

## The nine cases

| id | case | assertion on `counter.lite.tsx` |
|----|------|-------------------------------|
| t1 | `targets` | exactly 21 entries; contains `react`, `svelte`, `webcomponent` |
| t2 | `compile react` | output contains `function Counter` and `useState` |
| t3 | `compile svelte` | output contains `<script>` and `{#if count > 0}` |
| t4 | `compile unknown target` | error, non-empty, mentioning the offending target name `gibtsnicht` |
| t5 | `compile invalid source` | error for `export default function (` — message must be non-empty |
| t6 | `emit ir` | parses as JSON; `@type` = `@builder.io/mitosis/component`; `name` = `Counter` |
| t7 | `compile project` | two files `App.lite.tsx`/`Header.lite.tsx` → keys `App.jsx`/`Header.jsx`; bodies contain `function Counter` / `function Header` |
| t8 | `compile project unknown target` | error, non-empty, mentioning `gibtsnicht` |
| t9 | `all-targets parity` | all 21 target outputs equal `testdata/golden/targets/counter/<target>.txt` byte for byte |

**The message wording is not the contract — the identifier is.** The core emits English
(`unknown target: gibtsnicht (known: …)`); asserting a fixed phrase ties a test to the message
language and breaks on every copy edit. Assert that the failure names the offending target, and
assert the message is non-empty.

`t7` and `t8` need the host binding to expose `compile-project`. A binding that does not is
**not covered** — the case counts as missing, not as skipped.

## Entry points

| language | command | source |
|----------|---------|--------|
| python | `cd adapters/python && uv run --with wasmtime --with pytest --python 3.13 pytest -q tests` | `tests/test_adapter.py` |
| javascript | `cd adapters/js && node --test test/` | `test/adapter.test.mjs` |
| c | `cd adapters/c && ./build.sh && ./test` | `test.c` |
| php | `cd adapters/php && php -d ffi.enable=1 test/adapter_test.php` | `test/adapter_test.php` |
| ruby | `cd adapters/ruby && ruby test/adapter_test.rb` | `test/adapter_test.rb` |
| lua | `cd adapters/lua && make && lua5.4 test/adapter_test.lua` | `test/adapter_test.lua` |
| go | `cd adapters/go && go test ./...` | `mitosis_test.go` |
| csharp | `cd adapters/csharp && dotnet run --project MitosisRs.csproj` | `Program.cs` |
| java | `cd adapters/java && ./run.sh` | `src/Main.java` |

PHP, Ruby, Lua, Go, C# and Java reach the component through the C library (`adapters/c`,
`libmitosis.so` / `libmitosis.a`), so `cd adapters/c && ./build.sh` has to run once before their
suites.

All nine at once: `scripts/adapters-test.sh` (builds the component and the C base, transpiles it
for Node, then runs each suite and prints one line per language).

`t9` reads the CLI-produced goldens in `testdata/golden/targets/counter/` (regenerate them with
`scripts/golden-targets.sh` after a deliberate codegen change) and compares each `compile` result
byte for byte without normalisation; a failure names the offending target and the first differing line.

## Adding a language

Write the suite against this table, run `scripts/adapters-test.sh`, and add the entry point to
the table above. A new adapter without `t1`–`t9` is a claim, not an integration.
