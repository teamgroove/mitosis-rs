---
# mitosis-rs-vw4k
title: Example CLIs use three different argument conventions
status: completed
type: task
priority: normal
created_at: 2026-12-23T23:44:41Z
updated_at: 2026-12-23T23:52:54Z
---

python: compile_dir.py <src> <out> -t vue | c: ./compile <file> <target> | node: node compile.mjs <file> <target>. A user moving between examples trips every time. Unify before the collection becomes documentation.

## Todo
- [x] Unify python CLI to `<input> -t <target> [-o <outdir>]`
- [x] Unify C CLI to `<input> -t <target> [-o <outdir>]`
- [x] Unify Node CLI to `<input> -t <target> [-o <outdir>]`
- [x] Align -h/--help usage across all three
- [x] Verify gradio does not shell out
- [x] Update READMEs
- [x] Build and run each example

## Summary of Changes

Unified the Python, C, and Node example CLIs on `<input> -t <target> [-o <outdir>]`, with required target, optional outdir writing files (stdout otherwise), matching `-h/--help` usage lines, and updated READMEs. Verified builds/runs and matching `-o` output; Gradio does not shell out, so it is unchanged.
