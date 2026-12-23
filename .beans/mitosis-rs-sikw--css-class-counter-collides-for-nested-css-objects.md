---
# mitosis-rs-sikw
title: CSS class counter collides for nested css objects (vue, svelte)
status: todo
type: task
priority: critical
created_at: 2026-12-23T23:44:41Z
updated_at: 2026-12-23T23:44:41Z
---

The first child (vue) and all children (svelte) reuse the root class name, so their style rules are missing from the <style> block. Original Mitosis emits div, div-2, div-3. Repro: /tmp/repro.lite.tsx. Lane feat/css-classes is working on this.
