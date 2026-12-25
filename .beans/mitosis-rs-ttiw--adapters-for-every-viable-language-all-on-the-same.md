---
# mitosis-rs-ttiw
title: Adapters for every viable language, all on the same eight-case matrix
status: completed
type: epic
priority: high
tags:
    - adapters
    - tests
created_at: 2026-12-25T12:07:18Z
updated_at: 2026-12-25T12:13:16Z
---

docs/ADAPTERS.md lists the viable hosts: Rust, Go, TypeScript/JS, C#, Python, C stable. Today only python, javascript and c exist and pass t1..t8.

The C adapter is the shared foundation for every host without its own component-model hosting (PHP FFI, Ruby Fiddle, Lua C module, C# P/Invoke, JNI). libmitosis.so was added on main for the dlopen-based ones; PHP FFI verified against it before the fan-out.

This round: php, ruby, lua, go — four lanes, disjoint directories, adapters/c read-only for all of them.
Next round: c# and java (toolchains not installed yet; apt has dotnet-sdk-8.0 and openjdk-21-jdk-headless).

Done when scripts/adapters-test.sh lists every adapter green at 8/8 and docs/ADAPTER-TESTS.md carries one row per language.
