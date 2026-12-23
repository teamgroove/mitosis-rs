"""Bindet die WebAssembly-Component ``mitosis_rs_component.wasm`` an Python an.

Der Adapter nutzt direkt die Component-API von ``wasmtime`` (kein bindgen)
und laesst die Typen von der Bibliothek konvertieren. Die Component wird
einmalig instanziiert und ueber einen RLock synchronisiert.
"""

from __future__ import annotations

import threading
from pathlib import Path
from typing import Iterable, Mapping

import wasmtime
import wasmtime.component as component

_WASM_PATH = Path(__file__).with_name("mitosis_rs_component.wasm")

_LOCK = threading.RLock()
_ENGINE: wasmtime.Engine | None = None
_COMPONENT: component.Component | None = None
_STORE: wasmtime.Store | None = None
_INSTANCE: component.Instance | None = None
_EXPORT_ROOT: component.ExportIndex | None = None
_FUNCS: dict[str, component.Func] = {}


class MitosisError(Exception):
    """Fehler der Mitosis-Component; die Nachricht ist die Originalmeldung."""


def _ensure_loaded() -> tuple[wasmtime.Store, dict[str, component.Func]]:
    global _ENGINE, _COMPONENT, _STORE, _INSTANCE, _EXPORT_ROOT
    if _STORE is None or _INSTANCE is None or not _FUNCS:
        if not _WASM_PATH.is_file():
            raise MitosisError(f"Component nicht gefunden: {_WASM_PATH}")

        engine = wasmtime.Engine()
        wasm_component = component.Component.from_file(engine, _WASM_PATH)

        store = wasmtime.Store(engine)
        # Die Component importiert WASI-p2-Funktionen (u. a. random/insecure-seed);
        # ohne WasiConfig im Store wuerde der WASI-Host im Store-Data panicken.
        store.set_wasi(wasmtime.WasiConfig())

        linker = component.Linker(engine)
        linker.add_wasip2()
        instance = linker.instantiate(store, wasm_component)

        export_root = wasm_component.get_export_index("mitosis:compiler/compile")
        if export_root is None:
            raise MitosisError("Export 'mitosis:compiler/compile' nicht gefunden")

        funcs: dict[str, component.Func] = {}
        for name in ("compile", "compile-project", "emit-ir", "targets"):
            index = instance.get_export_index(store, name, export_root)
            func = instance.get_func(store, index) if index is not None else None
            if func is None:
                raise MitosisError(f"Export-Funktion '{name}' nicht gefunden")
            funcs[name] = func

        _ENGINE = engine
        _COMPONENT = wasm_component
        _STORE = store
        _INSTANCE = instance
        _EXPORT_ROOT = export_root
        _FUNCS.clear()
        _FUNCS.update(funcs)

    return _STORE, _FUNCS


def _unwrap_result(f: component.Func, store: wasmtime.Store, result_type, value):
    """Entpackt ``result<ok, err>`` je nachdem, ob wasmtime es taggt oder nicht.

    ``wasmtime-py`` liefert ein ``Variant(tag, payload)`` wenn ok- und err-Typ
    dieselbe Python-Klasse haben (z. B. string/string), sonst direkt den Wert.
    """
    if isinstance(result_type, component.ResultType):
        if isinstance(value, component.Variant):
            if value.tag == "ok":
                return value.payload
            raise MitosisError(str(value.payload))

        ok_type = result_type.ok
        if ok_type is None:
            if value is None:
                return None
            raise MitosisError(str(value))

        ok_classes: set[type] = set()
        ok_type.add_classes(ok_classes)
        if isinstance(value, tuple(ok_classes)):
            return value
        raise MitosisError(str(value))

    return value


def _call(name: str, *args):
    with _LOCK:
        store, funcs = _ensure_loaded()
        func = funcs[name]
        result_type = func.type(store).result
        try:
            value = func(store, *args)
        except wasmtime.WasmtimeError as exc:
            raise MitosisError(str(exc)) from exc
        try:
            return _unwrap_result(func, store, result_type, value)
        finally:
            func.post_return(store)


def targets() -> list[str]:
    """Liefert die Liste der unterstützten Zielsprachen."""
    with _LOCK:
        store, funcs = _ensure_loaded()
        func = funcs["targets"]
        try:
            return list(func(store))
        finally:
            func.post_return(store)


def compile(source: str, target: str, path: str = "component.lite.tsx") -> str:
    """Kompiliert eine einzelne Mitosis-Komponente zu ``target``.

    Args:
        source: Quelltext der ``*.lite.tsx``-Komponente.
        target: Zielsprache, z. B. ``"react"`` oder ``"svelte"``.
        path: Dateiname/Pfad der Quelle (für Importe/Fehlermeldungen).
    """
    return _call("compile", source, path, target)


def compile_project(
    files: Mapping[str, str] | Iterable[tuple[str, str]],
    entry: str,
    target: str,
) -> dict[str, str]:
    """Kompiliert ein Projekt (Datei -> Quelltext) ab ``entry`` zu ``target``."""
    items = list(files.items()) if isinstance(files, Mapping) else list(files)
    pairs = [(str(name), str(content)) for name, content in items]
    result = _call("compile-project", pairs, entry, target)
    return {str(name): str(content) for name, content in result}


def emit_ir(source: str) -> str:
    """Gibt die Mitosis-IR der Komponente als JSON-String zurück."""
    return _call("emit-ir", source)
