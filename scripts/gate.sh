#!/usr/bin/env bash
# Baut den Port, hält die app-Aufzeichnung aktuell, spielt sie ab und schreibt den Bericht.
# Exit 0 nur wenn alle aufgezeichneten Fälle exakt übereinstimmen.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

mkdir -p testdata/gate
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT

find_rust_anything() {
    if [ -n "${RUST_ANYTHING:-}" ]; then
        printf '%s\n' "$RUST_ANYTHING"
        return 0
    fi
    if command -v rust-anything >/dev/null 2>&1; then
        command -v rust-anything
        return 0
    fi
    shopt -s nullglob
    local candidate
    for candidate in "$HOME"/.nvm/versions/node/*/bin/rust-anything; do
        if [ -x "$candidate" ]; then
            printf '%s\n' "$candidate"
            return 0
        fi
    done
    return 1
}

write_error_report() {
    local message="$1"
    local log="${2:-}"
    python3 - "$message" "$log" > testdata/gate/report.json <<'PY'
import json, sys
message = sys.argv[1]
log_path = sys.argv[2]
log = ""
if log_path:
    try:
        with open(log_path, encoding="utf-8", errors="replace") as f:
            log = f.read()
    except OSError:
        pass
report = {
    "form": "app",
    "green": False,
    "status": "red",
    "error": message,
}
if log:
    report["log"] = log
json.dump(report, sys.stdout, ensure_ascii=False, indent=2, sort_keys=True)
sys.stdout.write("\n")
PY
    {
        echo "# Gate-Bericht"
        echo
        echo "Status: rot"
        echo
        echo "Fehler: $message"
        if [ -n "$log" ] && [ -s "$log" ]; then
            echo
            echo '```text'
            cat "$log"
            echo '```'
        fi
    } > testdata/gate/REPORT.md
    echo "gate: rot ($message)" >&2
}

echo "[gate] rust-anything suchen" >&2
if ! RA="$(find_rust_anything)"; then
    write_error_report "rust-anything nicht gefunden"
    exit 1
fi

echo "[gate] Port bauen" >&2
if ! cargo build --workspace >"$TMP/build.log" 2>&1; then
    write_error_report "cargo build fehlgeschlagen" "$TMP/build.log"
    exit 1
fi

INPUT_HASH="$(sha256sum testdata/gate/inputs.jsonl | awk '{print $1}')"
NEED_RECORD=0
if [ ! -f rust/app-cases/rust-anything.json ] || [ ! -f rust/app-cases/rust-anything.cases.json ]; then
    NEED_RECORD=1
elif [ ! -f rust/gate-inputs.sha256 ] || [ "$(cat rust/gate-inputs.sha256)" != "$INPUT_HASH" ]; then
    NEED_RECORD=1
elif [ ! -f rust/app-cases/rust-anything.json ]; then
    NEED_RECORD=1
fi

DRIFT_STATUS="nicht geprüft"
if [ "$NEED_RECORD" -eq 0 ]; then
    echo "[gate] Aufzeichnung auf Drift prüfen" >&2
    DRIFT_EXIT=0
    "$RA" app drift "$ROOT" --build scripts/mine.sh --timeout 60 --json \
        >"$TMP/drift.json" 2>"$TMP/drift.err" || DRIFT_EXIT=$?
    if python3 - "$TMP/drift.json" <<'PY'
import json, sys
try:
    with open(sys.argv[1], encoding="utf-8") as f:
        data = json.load(f)
except Exception:
    sys.exit(2)
stale = any(data.get(k) for k in ("changed", "recording", "new"))
sys.exit(1 if stale else 0)
PY
    then
        DRIFT_STATUS="aktuell"
    else
        status=$?
        if [ "$status" -eq 1 ]; then
            echo "[gate] Drift erkannt, neu aufzeichnen" >&2
            NEED_RECORD=1
            DRIFT_STATUS="veraltet"
        else
            echo "[gate] Drift-Prüfung unbrauchbar, neu aufzeichnen" >&2
            NEED_RECORD=1
            DRIFT_STATUS="unklar"
        fi
    fi
fi

RECORD_MODE="wiederverwendet"
if [ "$NEED_RECORD" -eq 1 ]; then
    echo "[gate] Original aufzeichnen" >&2
    rm -rf rust/app-cases
    if ! "$RA" app record "$ROOT" \
        --inputs testdata/gate/inputs.jsonl \
        --name mitosis \
        --timeout 60 \
        --json \
        -- scripts/orig.sh >"$TMP/record.json" 2>"$TMP/record.err"; then
        cat "$TMP/record.err" >&2 || true
        write_error_report "app record fehlgeschlagen" "$TMP/record.err"
        exit 1
    fi
    if ! python3 - "$TMP/record.json" <<'PY'
import json, sys
try:
    with open(sys.argv[1], encoding="utf-8") as f:
        data = json.load(f)
except Exception:
    sys.exit(1)
sys.exit(0 if data.get("cases", 0) > 0 and data.get("timed_out") == [] else 1)
PY
    then
        write_error_report "app record lieferte keine gültige Aufzeichnung" "$TMP/record.json"
        exit 1
    fi
    printf '%s\n' "$INPUT_HASH" > rust/gate-inputs.sha256
    RECORD_MODE="neu"
fi

echo "[gate] Port gegen Aufzeichnung abspielen" >&2
REPLAY_EXIT=0
"$RA" app replay "$ROOT" --build scripts/mine.sh --timeout 60 --json \
    >"$TMP/replay.json" 2>"$TMP/replay.err" || REPLAY_EXIT=$?

if ! python3 - "$TMP/replay.json" "$TMP/record.json" "$RECORD_MODE" "$REPLAY_EXIT" "$ROOT" <<'PY' > testdata/gate/report.json
import json, os, sys

replay_path, record_path, record_mode, replay_exit, root = sys.argv[1:6]
try:
    with open(replay_path, encoding="utf-8") as f:
        replay = json.load(f)
except Exception as exc:
    json.dump({
        "form": "app",
        "green": False,
        "status": "red",
        "error": f"app replay lieferte kein gültiges JSON: {exc}",
        "exitCode": int(replay_exit),
    }, sys.stdout, ensure_ascii=False, indent=2, sort_keys=True)
    sys.stdout.write("\n")
    sys.exit(1)

manifest_path = os.path.join(root, "rust/app-cases/rust-anything.json")
try:
    with open(manifest_path, encoding="utf-8") as f:
        manifest = json.load(f)
    recorded = list(manifest.get("recorded", []))
except Exception:
    recorded = []

passed = int(replay.get("passed", 0))
total = int(replay.get("total", 0))
skipped = int(replay.get("skipped", 0))
failures_raw = replay.get("failures") or []
green = int(replay_exit) == 0 and total > 0 and passed == total and skipped == 0

failures = []
failed_names = set()
for fail in failures_raw:
    case = fail.get("case", "")
    failed_names.add(case)
    problems = []
    for problem in fail.get("problems") or []:
        at = problem.get("at") or {}
        entry = {
            "field": problem.get("field"),
            "channel": at.get("channel"),
            "kind": at.get("kind"),
        }
        if at.get("cause") is not None:
            entry["cause"] = at.get("cause")
        problems.append(entry)
    failures.append({
        "case": case,
        "args": fail.get("args", []),
        "problems": problems,
    })

groups = []
for group in replay.get("groups") or []:
    entry = {
        "channel": group.get("channel"),
        "kind": group.get("kind"),
        "cases": group.get("cases"),
        "example": group.get("example"),
    }
    if group.get("cause") is not None:
        entry["cause"] = group.get("cause")
    groups.append(entry)

all_cases = list(recorded) if recorded else sorted(
    {case for case in []} | {f["case"] for f in failures}
)
traps = sum(1 for name in all_cases if name.startswith("trap-"))
inputs = max(total - traps, 0)

react_names = sorted(
    {name for name in all_cases if name.endswith("-react")}
    | {f["case"] for f in failures if len(f.get("args", [])) >= 2 and f["args"][1] == "react"}
)
react_failures = [f for f in failures if f["case"] in set(react_names)]

report = {
    "form": "app",
    "green": green,
    "status": "green" if green else "red",
    "original": "scripts/orig.sh",
    "port": "scripts/mine.sh",
    "recording": record_mode,
    "cases": total,
    "inputs": inputs,
    "traps": traps,
    "passed": passed,
    "failed": total - passed,
    "skipped": skipped,
    "exitCode": int(replay_exit),
    "groups": groups,
    "passedCases": sorted(name for name in all_cases if name not in failed_names),
    "failures": failures,
    "react": {
        "total": len(react_names),
        "passed": len(react_names) - len(react_failures),
        "failed": len(react_failures),
        "failures": react_failures,
    },
}
json.dump(report, sys.stdout, ensure_ascii=False, indent=2, sort_keys=True)
sys.stdout.write("\n")
PY
then
    # Bericht konnte nicht geschrieben werden (z.B. Replay-JSON ungültig).
    python3 - "$TMP/replay.err" "$TMP/replay.json" <<'PY' > testdata/gate/REPORT.md
import sys
parts = ["# Gate-Bericht\n\nStatus: rot\n\napp replay lieferte kein gültiges JSON.\n"]
for label, path in (("stderr", sys.argv[1]), ("stdout", sys.argv[2])):
    try:
        text = open(path, encoding="utf-8", errors="replace").read()
    except OSError:
        text = ""
    if text:
        parts.append(f"\n## {label}\n\n```text\n{text}\n```\n")
sys.stdout.write("".join(parts))
PY
    echo "gate: rot (app replay unlesbar)" >&2
    exit 1
fi

if [ -f rust/app-cases/replay-report.md ]; then
    cp rust/app-cases/replay-report.md testdata/gate/REPORT.md
else
    {
        echo "# Gate-Bericht"
        echo
        echo "Status: rot"
        echo
        echo "app replay hat keinen Bericht geschrieben."
        if [ -s "$TMP/replay.err" ]; then
            echo
            echo '```text'
            cat "$TMP/replay.err"
            echo '```'
        fi
    } > testdata/gate/REPORT.md
fi

SUMMARY="$(python3 - <<'PY'
import json
with open("testdata/gate/report.json", encoding="utf-8") as f:
    r = json.load(f)
print(f"{'grün' if r.get('green') else 'rot'} ({r.get('passed', 0)}/{r.get('cases', 0)})")
PY
)"
echo "gate: $SUMMARY" >&2
if python3 -c 'import json,sys; sys.exit(0 if json.load(open("testdata/gate/report.json")).get("green") else 1)'; then
    exit 0
fi
exit 1
