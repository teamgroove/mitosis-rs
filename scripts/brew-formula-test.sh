#!/usr/bin/env bash
# Local verification for scripts/brew-formula.mjs and the committed Homebrew template.
set -euo pipefail
cd "$(dirname "$0")/.."

node --check scripts/brew-formula.mjs
ruby -c packaging/homebrew/mitosis-rs.rb

grep -q '^  version "0\.0\.3"$' packaging/homebrew/mitosis-rs.rb
for placeholder in \
  __SHA256_AARCH64_APPLE_DARWIN__ \
  __SHA256_X86_64_APPLE_DARWIN__ \
  __SHA256_AARCH64_UNKNOWN_LINUX_GNU__ \
  __SHA256_X86_64_UNKNOWN_LINUX_GNU__; do
  [ "$(grep -c "$placeholder" packaging/homebrew/mitosis-rs.rb)" -eq 1 ]
done

tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

hashes=(
  aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
  bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
  cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc
  dddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddd
)
triples=(
  aarch64-apple-darwin
  x86_64-apple-darwin
  aarch64-unknown-linux-gnu
  x86_64-unknown-linux-gnu
)
: > "$tmp/SHA256SUMS"
for i in 0 1 2 3; do
  printf '%s  mitosis-rs-v0.0.3-%s.tar.gz\n' "${hashes[$i]}" "${triples[$i]}" >> "$tmp/SHA256SUMS"
done

node scripts/brew-formula.mjs "$tmp/SHA256SUMS" --version v0.0.3 --out "$tmp/Formula.rb"
grep -q '^  version "0\.0\.3"$' "$tmp/Formula.rb"
if grep -q '__SHA256_' "$tmp/Formula.rb"; then
  echo "placeholder left in generated formula" >&2
  exit 1
fi
for hash in "${hashes[@]}"; do
  grep -q "sha256 \"$hash\"" "$tmp/Formula.rb"
done
ruby -c "$tmp/Formula.rb"

# Version inferred from SHA256SUMS filenames (no --version).
node scripts/brew-formula.mjs "$tmp/SHA256SUMS" --out "$tmp/Inferred.rb"
cmp "$tmp/Formula.rb" "$tmp/Inferred.rb"

# Missing entry must fail.
head -n 1 "$tmp/SHA256SUMS" > "$tmp/PARTIAL"
if node scripts/brew-formula.mjs "$tmp/PARTIAL" --version v0.0.3 --out "$tmp/Bad.rb" 2>/dev/null; then
  echo "expected failure for incomplete SHA256SUMS" >&2
  exit 1
fi

echo "brew-formula test ok"
