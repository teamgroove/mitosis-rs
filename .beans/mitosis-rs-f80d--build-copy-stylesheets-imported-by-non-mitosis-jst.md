---
# mitosis-rs-f80d
title: 'build: copy stylesheets imported by non-Mitosis JS/TS files'
status: in-progress
type: task
priority: low
created_at: 2026-12-27T15:32:42Z
updated_at: 2026-12-27T15:52:07Z
---

Review finding P3 from fyzb project-css-fyzb, crates/build/src/build.rs:649-684. build.rs copies local stylesheet imports only in component branch; non-Mitosis js/ts transpile branch emits imports but does not copy existing relative css. Invoke copy_for_component for non-component sources or shared pass.
