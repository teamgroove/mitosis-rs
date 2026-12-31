#!/usr/bin/env bash
# Byte-compare the Blood Vue emitter against the Rust reference emitter.
set -u
PKG="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$PKG/../.." && pwd)"
BLOOD="${BLOOD:-$(command -v blood || true)}"
if [ -z "$BLOOD" ] && [ -x "$HOME/.local/bin/blood" ]; then
  BLOOD="$HOME/.local/bin/blood"
fi
if [ -z "$BLOOD" ]; then
  echo "blood not found on PATH or at ~/.local/bin/blood" >&2
  exit 2
fi
MITOSIS="$ROOT/target/debug/mitosis-rs"
if [ ! -x "$MITOSIS" ]; then
  echo "building rust CLI reference..."
  (cd "$ROOT" && env -u CARGO_TARGET_DIR cargo build --locked -p mitosis-rs-cli) || exit 2
fi
BIN="$PKG/.build/vue-emitter"
if [ ! -x "$BIN" ] || [ "$PKG/main.blood" -nt "$BIN" ] || [ "$PKG/emitter.blood" -nt "$BIN" ] || [ "$PKG/css.blood" -nt "$BIN" ] || [ "$PKG/json.blood" -nt "$BIN" ]; then
  mkdir -p "$PKG/.build"
  (cd "$PKG" && "$BLOOD" build --dev -o "$BIN") >/dev/null || exit 2
fi

TMP="$PKG/.build/tmp"
rm -rf "$TMP"
mkdir -p "$TMP"

echo "Reference: Rust CLI standard output (\`mitosis-rs -t vue <fixture>\`, i.e. modern mode)."
echo "Checked-in \`testdata/golden/<name>.vue.txt\` is the Rust --compat output (differs from standard)."
echo "Blood input IR: \`mitosis-rs --emit-ir <fixture>\` (fresh IR, not the stale checked-in .ir.json)."

identical=0
compat_identical=0
golden_identical=0
compat_golden_identical=0
for name in button counter form list repro slots; do
  fixture="$ROOT/testdata/components/$name.lite.tsx"
  golden="$ROOT/testdata/golden/$name.vue.txt"

  "$MITOSIS" --emit-ir "$fixture" > "$TMP/$name.ir.json" || exit 2
  "$MITOSIS" -t vue "$fixture" > "$TMP/$name.rust" || exit 2
  "$BIN" < "$TMP/$name.ir.json" > "$TMP/$name.blood" || exit 2
  "$MITOSIS" --compat -t vue "$fixture" > "$TMP/$name.rust.compat" || exit 2
  "$BIN" --compat < "$TMP/$name.ir.json" > "$TMP/$name.blood.compat" || exit 2

  rsize=$(wc -c < "$TMP/$name.rust" | tr -d ' ')
  bsize=$(wc -c < "$TMP/$name.blood" | tr -d ' ')
  csize=$(wc -c < "$TMP/$name.blood.compat" | tr -d ' ')
  gsize=$(wc -c < "$golden" | tr -d ' ')

  if cmp -s "$TMP/$name.rust" "$TMP/$name.blood"; then
    status="identical"
    identical=$((identical + 1))
    detail="rust=${rsize}B blood=${bsize}B"
  else
    first=$(cmp "$TMP/$name.rust" "$TMP/$name.blood" 2>&1 | head -1)
    status="DIFFER"
    detail="rust=${rsize}B blood=${bsize}B first-diff: ${first}"
  fi

  if cmp -s "$TMP/$name.rust.compat" "$TMP/$name.blood.compat"; then
    compat_status="compat-identical"
    compat_identical=$((compat_identical + 1))
  else
    compat_status="compat-DIFFER"
  fi

  if cmp -s "$TMP/$name.rust" "$golden"; then
    std_golden="std==golden"
  else
    std_golden="std!=golden(compat-golden)"
  fi
  if cmp -s "$TMP/$name.rust.compat" "$golden"; then
    golden_identical=$((golden_identical + 1))
  fi
  if cmp -s "$TMP/$name.blood.compat" "$golden"; then
    compat_golden_identical=$((compat_golden_identical + 1))
  fi

  echo "$name: $status ($detail); $compat_status (blood-compat=${csize}B); $std_golden (golden=${gsize}B)"
done

echo "Summary: standard stdout byte-identical ${identical}/6; --compat reference byte-identical ${compat_identical}/6; Rust --compat == checked-in golden ${golden_identical}/6; Blood --compat == checked-in golden ${compat_golden_identical}/6"
if [ "$identical" -eq 6 ] && [ "$compat_identical" -eq 6 ]; then
  exit 0
fi
exit 1
