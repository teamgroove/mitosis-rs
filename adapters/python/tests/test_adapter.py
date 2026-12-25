import json
from pathlib import Path

import pytest

from mitosis_rs import MitosisError, compile, compile_project, emit_ir, targets

ROOT = Path(__file__).resolve().parents[3]
COUNTER = ROOT / "testdata" / "components" / "counter.lite.tsx"


@pytest.fixture(scope="module")
def counter_source() -> str:
    return COUNTER.read_text(encoding="utf-8")


def test_t1_targets(counter_source):
    result = targets()
    assert len(result) == 21
    assert "react" in result
    assert "svelte" in result
    assert "webcomponent" in result


def test_t2_compile_react(counter_source):
    code = compile(counter_source, "react", path="counter.lite.tsx")
    assert isinstance(code, str)
    assert "function Counter" in code
    assert "useState" in code


def test_t3_compile_svelte(counter_source):
    code = compile(counter_source, "svelte")
    assert isinstance(code, str)
    assert "<script>" in code
    assert "{#if count > 0}" in code


def test_t4_compile_unknown_target(counter_source):
    with pytest.raises(MitosisError, match="gibtsnicht"):
        compile(counter_source, "gibtsnicht")


def test_t5_compile_invalid_source():
    with pytest.raises(MitosisError) as excinfo:
        compile("export default function (", "react")
    assert str(excinfo.value)


def test_t6_emit_ir(counter_source):
    ir = emit_ir(counter_source)
    data = json.loads(ir)
    assert data["@type"] == "@builder.io/mitosis/component"
    assert data["name"] == "Counter"


def test_t7_compile_project(counter_source):
    files = {
        "App.lite.tsx": counter_source,
        "Header.lite.tsx": counter_source.replace("Counter", "Header"),
    }
    result = compile_project(files, "App.lite.tsx", "react")
    assert set(result) == {"App.jsx", "Header.jsx"}
    assert "function Counter" in result["App.jsx"]
    assert "function Header" in result["Header.jsx"]


def test_t8_compile_project_error(counter_source):
    with pytest.raises(MitosisError, match="gibtsnicht"):
        compile_project({"App.lite.tsx": counter_source}, "App.lite.tsx", "gibtsnicht")


def _first_diff_hint(expected: str, actual: str) -> str:
    exp_lines = expected.split("\n")
    act_lines = actual.split("\n")
    for i in range(max(len(exp_lines), len(act_lines))):
        e = exp_lines[i] if i < len(exp_lines) else "<missing>"
        a = act_lines[i] if i < len(act_lines) else "<missing>"
        if e != a:
            return (
                f"first differing line {i + 1}: "
                f"expected {e[:120]!r}, got {a[:120]!r}"
            )
    return f"bytes differ (expected {len(expected.encode())}, got {len(actual.encode())})"


def test_t9_all_targets_parity(counter_source):
    golden_dir = ROOT / "testdata" / "golden" / "targets" / "counter"
    target_list = targets()
    assert len(target_list) == 21
    for target in target_list:
        golden_path = golden_dir / f"{target}.txt"
        assert golden_path.is_file(), f"target {target}: missing golden {golden_path}"
        expected = golden_path.read_bytes()
        actual = compile(counter_source, target, "counter.lite.tsx").encode("utf-8")
        if actual != expected:
            hint = _first_diff_hint(
                expected.decode("utf-8", errors="replace"),
                actual.decode("utf-8", errors="replace"),
            )
            pytest.fail(f"target {target}: {hint}")
