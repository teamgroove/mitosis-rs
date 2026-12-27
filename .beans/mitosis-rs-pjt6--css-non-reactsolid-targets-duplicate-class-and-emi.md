---
# mitosis-rs-pjt6
title: 'css: non-React/Solid targets duplicate class and emit dynamic CSS literals'
status: in-progress
type: task
priority: low
created_at: 2026-12-27T01:19:59Z
updated_at: 2026-12-27T01:29:52Z
---

Review finding P3 for mitosis-rs-ulv4, svelte.rs:217, vue.rs:196, html.rs:189 and others. Pre-existing collectors duplicate class attributes when css plus dynamic class are combined and emit literal color: props.color; in stylesheets for dynamic css values. Track cleanup for non-React/Solid targets.
