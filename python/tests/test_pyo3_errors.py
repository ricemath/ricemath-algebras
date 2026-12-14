# Copyright (c) 2026 Kevin J. Rice
"""Given the pyo3 package python/pyo3, then its error classes equal those of the ctypes layer."""

import importlib.machinery
import importlib.util
import os
import re
import shutil
import subprocess
import sys
import tomllib
from pathlib import Path
from types import ModuleType
from unittest import TestCase

import pytest
from pyrmathalgebras import _errors as ctypes_errors
from pyrmathalgebras._native import ErrorDetail

verify = TestCase().assertTrue
same = TestCase().assertEqual
ROOT = Path(__file__).resolve().parents[2]
PACKAGE = ROOT / "python" / "pyo3"
TARGET = ROOT / "target" / "pyo3"
NAME = "pyrmathalgebras._native_pyo3"
CLASSES = (
    "AlgebrasError",
    "InvalidInputError",
    "NoValueError",
    "NullPointerError",
    "PanicError",
    "UnknownError",
)
STATUSES = (1, 2, 3, 4, 5, 6, 255, 0x101, 0x302, 0x203, 0x104, 0x105)


@pytest.fixture(scope="module")
def native() -> ModuleType:
    """Build the cdylib offline (debug, two jobs) and import it as pyrmathalgebras._native_pyo3."""
    return build()


def build() -> ModuleType:
    """Build and import the module once per process; skip when cargo is not installed."""
    if NAME in sys.modules:
        return sys.modules[NAME]
    if shutil.which("cargo") is None:
        pytest.skip("cargo is not installed")
    # These tests import the cdylib; generating debugger symbols only slows a cold build.
    env = dict(
        os.environ,
        CARGO_TARGET_DIR=str(TARGET),
        CARGO_PROFILE_DEV_DEBUG="0",
        PYO3_PYTHON=sys.executable,
    )
    subprocess.run(
        ["/usr/bin/env", "cargo", "build", "--offline", "--locked", "-j2", "-q"],
        cwd=PACKAGE,
        check=True,
        env=env,
        timeout=55,
    )
    library = TARGET / "debug" / "lib_native_pyo3.so"
    loader = importlib.machinery.ExtensionFileLoader(NAME, str(library))
    spec = importlib.util.spec_from_file_location(NAME, library, loader=loader)
    verify(spec is not None)
    module = importlib.util.module_from_spec(spec)
    loader.exec_module(module)
    sys.modules[NAME] = module
    return module


def ctypes_error(status: int, name: str, reason: str) -> Exception:
    """Return the exception that the ctypes check raises for a status and the detail texts."""
    detail = ErrorDetail()
    detail.code = status
    detail.field = name.encode()
    detail.reason = reason.encode()
    with pytest.raises(ctypes_errors.AlgebrasError) as caught:
        ctypes_errors.check(status, detail)
    return caught.value


def identity(error: BaseException) -> tuple[object, ...]:
    """Return the class name, the arguments and the fields of an exception."""
    return type(error).__name__, error.args, vars(error)


def test_the_pyo3_module_imports(native: ModuleType) -> None:
    """Given the head, when the cdylib builds, then Python imports it as the module name."""
    verify(sys.modules[NAME] is native)
    for name in (*CLASSES, "KINDS", "error_class", "raise_status", "raise_core_error"):
        verify(hasattr(native, name), name)


def test_the_workspace_excludes_the_pyo3_package() -> None:
    """Given the root Cargo.toml, then python/pyo3 is excluded and the members are unchanged."""
    workspace = tomllib.loads((ROOT / "Cargo.toml").read_text())["workspace"]
    same(workspace["exclude"], ["python/pyo3"])
    same(workspace["members"], ["capi", "wasm"])
    same(sorted(workspace), ["exclude", "lints", "members"])


def test_the_pyo3_package_is_pinned_and_linted() -> None:
    """Given python/pyo3/Cargo.toml, then pyo3 is pinned, abi3 and linted, with its own lock."""
    root = tomllib.loads((ROOT / "Cargo.toml").read_text())
    package = tomllib.loads((PACKAGE / "Cargo.toml").read_text())
    pyo3 = package["dependencies"]["pyo3"]
    verify(re.fullmatch(r"=\d+\.\d+\.\d+", pyo3["version"]), pyo3["version"])
    same(sorted(pyo3["features"]), ["abi3-py311", "extension-module"])
    same(package["lib"]["crate-type"], ["cdylib"])
    same(package["lints"], {"workspace": True})
    same(package["workspace"]["lints"], root["workspace"]["lints"])
    lock = (PACKAGE / "Cargo.lock").read_text()
    same(re.findall(r'name = "pyo3"\nversion = "([^"]+)"', lock), [pyo3["version"][1:]])


def test_the_error_classes_are_equal(native: ModuleType) -> None:
    """Given the ctypes classes, then each pyo3 class has the same name, bases and fields."""
    for name in CLASSES:
        mine, theirs = getattr(native, name), getattr(ctypes_errors, name)
        same(mine.__name__, theirs.__name__)
        same(mine.__module__, NAME)
        same([base.__name__ for base in mine.__bases__], [b.__name__ for b in theirs.__bases__])
        builtin = [base for base in theirs.__bases__ if base.__module__ == "builtins"]
        verify(all(base in mine.__bases__ for base in builtin), name)
    same(native.KINDS, ctypes_errors.KINDS)
    for status in STATUSES:
        with pytest.raises(native.AlgebrasError) as caught:
            native.raise_status(status, "a", "must be finite")
        same(identity(caught.value), identity(ctypes_error(status, "a", "must be finite")))


def test_each_status_maps_to_the_same_class(native: ModuleType) -> None:
    """Given each C status, when the pyo3 module raises it, then the ctypes class name is equal."""
    for status in STATUSES:
        same(native.error_class(status).__name__, type(ctypes_error(status, "", "")).__name__)
    for status in (1, 2):
        with pytest.raises(native.AlgebrasError) as caught:
            native.raise_core_error(status)
        mine = caught.value
        verify(mine.reason, "the core error has a reason")
        same(identity(mine), identity(ctypes_error(status, mine.name, mine.reason)))


def test_no_unsafe_and_no_numpy() -> None:
    """Given the source of python/pyo3, then it has no unsafe block and no numpy crate."""
    for path in sorted((PACKAGE / "src").rglob("*.rs")):
        verify(not re.search(r"\bunsafe\b", path.read_text()), path)
    for name in ("Cargo.toml", "Cargo.lock"):
        verify("numpy" not in (PACKAGE / name).read_text(), name)
