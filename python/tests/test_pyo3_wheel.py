# Copyright (c) 2026 Kevin J. Rice
"""Given the pyo3 wheel, then the package uses the compiled module and falls back to ctypes.

The tests marked `wheel` run only in the wheel step of tools/gate.sh
(PYRMATHALGEBRAS_WHEEL=1), where `pyrmathalgebras` is the wheel installed in a fresh
virtual environment. The other tests run in both places.
"""

import importlib.metadata
import inspect
import json
import os
import re
import subprocess
import sys
import tomllib
from pathlib import Path
from types import ModuleType
from unittest import TestCase

import pyrmathalgebras
import pytest
import test_replay
from pyrmathalgebras import _functions

verify = TestCase().assertTrue
same = TestCase().assertEqual
ROOT = Path(__file__).resolve().parents[2]
NAME = "pyrmathalgebras._native_pyo3"
IN_WHEEL = os.environ.get("PYRMATHALGEBRAS_WHEEL") == "1"
wheel = pytest.mark.skipif(not IN_WHEEL, reason="runs in the wheel step of tools/gate.sh")
NAMES = sorted({**_functions.FUNCTIONS, **_functions.PART2})
PINNED = re.compile(r"^\s*-?\s*uses: [\w./-]+@[0-9a-f]{40} # (?:v[\d.]+|stable)$")
PLATFORMS = {
    "ubuntu-24.04",
    "ubuntu-24.04-arm",
    "macos-15-intel",
    "macos-15",
    "windows-2025",
    "windows-11-arm",
}


def surface(*, block: bool) -> list[object]:
    """Return the layer and the public surface of `pyrmathalgebras` in a new interpreter."""
    run = subprocess.run(
        # The script prints the layer and the public surface of the package;
        # PYRMATHALGEBRAS_SURFACE=block hides the pyo3 module first.
        [
            sys.executable,
            "-c",
            """
import inspect, json, os, sys
if os.environ.get("PYRMATHALGEBRAS_SURFACE") == "block":
    sys.modules["pyrmathalgebras._native_pyo3"] = None  # the import now raises ImportError
import pyrmathalgebras as p
names = sorted(n for n in vars(p) if not n.startswith("_"))
shapes = {}
for n in names:
    value = getattr(p, n)
    if callable(value) and not isinstance(value, type):
        shapes[n] = [(q.name, q.kind.name, repr(q.default))
                     for q in inspect.signature(value).parameters.values()]
    elif isinstance(value, type):
        shapes[n] = [b.__name__ for b in value.__mro__]
print(json.dumps([p._backend, names, shapes, p.__all__, p.__version__]))
""",
        ],
        env=os.environ | {"PYRMATHALGEBRAS_SURFACE": "block" if block else "keep"},
        capture_output=True,
        check=True,
        text=True,
        timeout=50,
    )
    return json.loads(run.stdout)


def compiled() -> ModuleType:
    """Return the pyo3 module: the installed one in the wheel step, else the shared debug build."""
    if IN_WHEEL:
        return importlib.import_module(NAME)
    # Builds the cdylib only when needed (a lazy import of the shared debug build).
    return importlib.import_module("test_pyo3_errors").build()


@wheel
def test_the_installed_wheel_uses_the_pyo3_module() -> None:
    """Given the installed wheel, when pyrmathalgebras is imported, then _native_pyo3 is in use."""
    native = importlib.import_module(NAME)
    same(vars(pyrmathalgebras)["_backend"], "pyo3")
    verify(Path(native.__file__).name.startswith("_native_pyo3."), native.__file__)
    verify(Path(native.__file__).parent == Path(pyrmathalgebras.__file__).parent, native.__file__)
    verify("site-packages" in Path(native.__file__).parts, native.__file__)
    for name in NAMES:
        verify(inspect.unwrap(getattr(pyrmathalgebras, name)) is getattr(native, name), name)
    verify(pyrmathalgebras.AlgebrasError is native.AlgebrasError)
    verify(test_replay.algebra is pyrmathalgebras)


@wheel
def test_the_wheel_holds_both_layers() -> None:
    """Given the installed wheel, then its files hold the pyo3 module and the ctypes layer."""
    files = [str(f) for f in importlib.metadata.files("pyrmathalgebras") or []]
    for pattern in (
        r"pyrmathalgebras/_native_pyo3(\.abi3)?\.(so|pyd)",
        r"pyrmathalgebras/_native\.py",
        r"pyrmathalgebras/_functions\.py",
        r"pyrmathalgebras/assistant\.json",
        r"pyrmathalgebras/_lib/(lib)?ricemath_algebras_capi\.(so|dylib|dll)",
    ):
        verify(any(re.fullmatch(pattern, f) for f in files), (pattern, files))


def test_the_package_falls_back_to_ctypes() -> None:
    """Given no pyo3 module, when pyrmathalgebras is imported, then ctypes is used, same names."""
    blocked = surface(block=True)
    same(blocked[0], "ctypes")
    kept = surface(block=False)
    same(kept[0], "pyo3" if IN_WHEEL else "ctypes")
    same(kept[1:], blocked[1:])
    verify(set(NAMES) <= set(blocked[1]))  # type: ignore[arg-type]


def test_the_replay_passes_through_pyo3_with_equal_bits(monkeypatch: pytest.MonkeyPatch) -> None:
    """Given the pyo3 module, when every fixture line replays through it, then the bits agree."""
    native = compiled()
    monkeypatch.setattr(test_replay, "algebra", native)
    caught = (native.AlgebrasError, ValueError, TypeError, OverflowError)
    monkeypatch.setattr(test_replay, "CAUGHT", caught)
    lines, end = test_replay.read_lines(test_replay.results_text())
    same(len(lines), end)
    # The f32 kinds end in `_f32` (for example `values_f32`); the other kinds are f64.
    kinds = {line.kind for line in lines}
    verify(any(kind.endswith("_f32") for kind in kinds), kinds)
    verify(any(not kind.endswith("_f32") for kind in kinds), kinds)
    differences = [d for line in lines if (d := test_replay.compare(line)) is not None]
    same(differences[: test_replay.MAX_SHOWN], [])


def test_the_pyproject_builds_with_maturin() -> None:
    """Given python/pyproject.toml, maturin builds the abi3 pyo3 module and the C library."""
    project = tomllib.loads((ROOT / "python/pyproject.toml").read_text())
    same(project["build-system"]["build-backend"], "maturin")
    maturin = project["tool"]["maturin"]
    same(maturin["bindings"], "pyo3")
    same(maturin["module-name"], NAME)
    same(maturin["python-packages"], ["pyrmathalgebras"])
    same(
        maturin["include"],
        [
            {"path": "pyrmathalgebras/_lib/*", "format": "wheel"},
            {"path": "pyrmathalgebras/assistant.json", "format": ["sdist", "wheel"]},
        ],
    )
    crate = tomllib.loads((ROOT / "python" / maturin["manifest-path"]).read_text())
    same(crate["features"]["default"], ["abi3"])
    same(crate["features"]["abi3"], ["pyo3/abi3-py311"])


def test_the_workflow_builds_and_publishes_only_by_oidc() -> None:
    """Given wheels.yml, then maturin builds five platforms; publish uses OIDC, no secret."""
    text = (ROOT / ".github/workflows/wheels.yml").read_text()
    verify("maturin build --release --locked" in text)
    lowered = text.lower()
    for word in ("secrets.", "twine", "upload_url", "pypi_token", "password"):
        verify(word not in lowered, word)
    # The wheels job builds only; the publish job (tools/check_wheels_workflow.py) uploads.
    build, _, publish = text.partition("\n  publish:\n")
    build = build.partition("\n  # The artifacts of sdist")[0]
    verify("pypa/gh-action-pypi-publish@" not in build)
    verify("python/pyrmathalgebras/_lib" not in build)
    same(build.count('mkdir -p "python/${LIB_PYTHON_PACKAGE}/_lib"'), 2)
    verify("pypa/gh-action-pypi-publish@" in publish)
    verify("startsWith(github.ref, 'refs/tags/py-v')" in publish)
    found = set(re.findall(r"\{ name: [\w-]+, os: ([\w.-]+)", text))
    same(found, PLATFORMS)
    lines = [line for line in text.splitlines() if not line.strip().startswith("#")]
    uses = [line for line in lines if "uses:" in line]
    verify(uses)
    for line in uses:
        verify(PINNED.match(line), line)


def test_the_docs_describe_the_compiled_module() -> None:
    """Given docs/python.md, then it states the wheel uses the compiled module and the overhead."""
    text = (ROOT / "docs/python.md").read_text()
    verify("pyrmathalgebras._native_pyo3" in text)
    verify("the wheel uses the compiled module" in text.lower())
    verify("call overhead" in text.lower())
