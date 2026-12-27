#!/usr/bin/env bash
# Install the repository hooks (currently: no merge into main without a review artifact).
# Run once per checkout; worktrees share core.hooksPath, so one call in the main repo covers all.
set -euo pipefail
cd "$(dirname "$0")/.."
chmod +x scripts/hooks/*
git config core.hooksPath scripts/hooks
echo "hooks installed: $(git config core.hooksPath) ($(ls scripts/hooks | tr '\n' ' '))"
