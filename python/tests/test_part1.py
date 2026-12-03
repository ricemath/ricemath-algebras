#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given the C build, prove Python signatures, bit parity, and per-call errors."""

import ast
import inspect
import os
import re
import struct
import subprocess
import sys
from collections.abc import Sequence
from pathlib import Path
from unittest.mock import patch

import pytest
import ricemath_algebras as algebra
from ricemath_algebras import _native
from ricemath_algebras._errors import check

F32_MAX = float.fromhex("0x1.fffffep127")
ROOT = Path(__file__).resolve().parents[2]
# Expected hex comes from one native Rust-core replay, never Python results.
RESULTS = Path(os.environ["RICEMATH_ALGEBRAS_RESULTS"]).read_text().splitlines()
ROWS = [
    r
    for r in (line.split("\t") for line in RESULTS)
    if r[0] == "R" and r[3] in algebra.__all__ and r[7] == "0"
]


def verify(condition: object) -> None:
    """Fail a contract check without a removable Python assert statement."""
    if not condition:
        pytest.fail("Contract comparison failed")


def arguments(row: list[str]) -> list[object]:
    """Decode the native replay's wire slots into the public Rust parameter order."""
    slots = [struct.unpack(">d", bytes.fromhex(v))[0] for v in row[5].split(",")]
    name = row[3]
    if name.startswith("dual_"):
        return [slots[:2], *slots[2:]]
    count = int(slots.pop(0))
    sig = [int(v) for v in slots[:count]]
    result: list[Sequence[float]] = [sig]
    slots = slots[count:]
    if name == "basis_product":
        return [*result, *map(int, slots)]
    if name == "norm":
        return [*result, slots]
    for _ in range(len(inspect.signature(getattr(algebra, name)).parameters) - 3):
        count = int(slots.pop(0))
        result.append(slots[:count])
        slots = slots[count:]
    return [*result, slots, [0.0] * (1 << len(sig))]


@pytest.mark.parametrize("row", ROWS, ids=lambda row: "-".join(row[1:5]))
def test_core_bits(row: list[str]) -> None:
    """Given Rust hex results, when called, then Python returns identical bits."""
    args = arguments(row)
    result = getattr(algebra, row[3])(*args)
    result = args[-1] if result is None else result
    result = (result,) if isinstance(result, float) else result
    if not isinstance(result, (tuple, list)):
        pytest.fail("Expected a scalar, tuple, or output buffer")
    expected = [struct.unpack(">d", bytes.fromhex(v))[0] for v in row[6].split(",")]
    verify([struct.pack("<d", v) for v in result] == [struct.pack("<d", v) for v in expected])
    # Additionally compare representable f32 bits with struct.pack('<f', v).
    if "f32" in row[1] and all(abs(v) <= F32_MAX for v in expected):
        verify([struct.pack("<f", v) for v in result] == [struct.pack("<f", v) for v in expected])


def test_surface() -> None:
    """Given stubs and Rust metadata, then signatures, coverage and version agree."""
    stub = ROOT / "python/ricemath_algebras/__init__.pyi"
    functions = [n for n in ast.parse(stub.read_text()).body if isinstance(n, ast.FunctionDef)]
    stubs = {n.name: [v.arg for v in n.args.args] for n in functions}
    for name in algebra.__all__:
        function = getattr(algebra, name)
        verify(function.__name__ == name)
        verify(name in function.__doc__)
        verify(function.__signature__ == inspect.signature(function))
        verify(set(function.__annotations__) == {*stubs[name], "return"})
        verify(list(inspect.signature(function).parameters) == stubs[name])
        verify(len({row[5] for row in ROWS if row[3] == name}) > 1)
    version = re.search(r'^version = "([^"]+)"', (ROOT / "Cargo.toml").read_text(), re.MULTILINE)
    if version is None:
        pytest.fail("Cargo package version is missing")
    verify(algebra.__version__ == version[1])
    header = (ROOT / "capi/include/ricemath_algebras.h").read_text()
    known = ["rm_algebras_" + row[0] for row in _native.PROTOTYPES]
    declared = re.findall(r"^.*?\b(rm_algebras_\w+)\(", header, re.MULTILINE)
    verify([name for name in declared if name in known] == known)
    for name, arguments, result in _native.PROTOTYPES:
        function = getattr(_native.LIB, "rm_algebras_" + name)
        verify(function.argtypes == [_native.KINDS[k] for k in arguments if k != "-"])
        verify(function.restype is _native.KINDS[result])


@pytest.mark.parametrize("name", ["norm", "inverse", "dual_sin"])
def test_error(name: str) -> None:
    """Given an error per module, then preserve C status, field, reason and position."""
    cases = {"norm": ([], [float("nan")]), "inverse": ([], [0.0], [17.0]), "dual_sin": ([0.0],)}
    args = cases[name]
    error = algebra.NoValueError if name == "inverse" else algebra.InvalidInputError
    with (
        patch("ricemath_algebras._functions.check", wraps=check) as native,
        pytest.raises(error) as caught,
    ):
        getattr(algebra, name)(*args)
    code, detail = native.call_args.args
    failure = caught.value
    verify(
        (failure.status, failure.kind, failure.name, failure.reason)
        == (code, code & 255, detail.field.decode(), detail.reason.decode()),
    )
    verify(failure.position == ((code >> 8) - 1 if code >> 8 else None))
    verify(failure.kind_name == _native.LIB.rm_algebras_error_kind_name(code).decode())
    verify(failure.kind == algebra.ErrorKind(code & 255))


def test_missing_library(tmp_path: Path) -> None:
    """Given an absent explicit path, then importing reports both search places."""
    missing = str(tmp_path / "absent-library")
    environment = os.environ | {"RICEMATH_ALGEBRAS_LIB": missing}
    run = subprocess.run(
        [sys.executable, "-c", "import ricemath_algebras"],
        env=environment,
        capture_output=True,
        text=True,
        check=False,
    )
    verify(run.returncode != 0)
    verify("LibraryNotFoundError" in run.stderr and missing in run.stderr)
    verify(str(ROOT / "target/release") in run.stderr)
