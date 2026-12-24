---
# mitosis-rs-sikw
title: CSS class counter collides for nested css objects (vue, svelte)
status: completed
type: task
priority: critical
created_at: 2026-12-23T23:44:41Z
updated_at: 2026-12-24T00:39:57Z
---

The first child (vue) and all children (svelte) reuse the root class name, so their style rules are missing from the <style> block. Original Mitosis emits div, div-2, div-3. Repro: /tmp/repro.lite.tsx. Lane feat/css-classes is working on this.

## Summary of Changes

Verified the branch already contains the compat-path uniqueness fix for Vue and Svelte (inherited from the merged CSS classes work): nested styled elements emit `div`, `div-2`, `div-3` in `--compat` mode. Reproduced both cases as identical to the upstream CLI, `python3 scripts/compare.py` is GREEN (0 mismatches), `cargo test --workspace` passes (74 passed, 0 failed), and `cargo clippy --workspace --all-targets -- -D warnings` is clean. No source or golden changes were needed.
