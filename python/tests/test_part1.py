#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given the C build, prove Python signatures, bit parity, and per-call errors."""

import ast
import ctypes as ct
import inspect
import os
import re
import struct
import subprocess
import sys
from pathlib import Path

import pytest
import ricemath_algebras as algebra
from ricemath_algebras import _native
from ricemath_algebras._errors import check

ROOT = Path(__file__).resolve().parents[2]
# Hex bits come from one Rust-core replay, never from the Python code under test.
ROWS = [
    line.split("\t")
    for line in Path(os.environ["RICEMATH_ALGEBRAS_RESULTS"]).read_text().splitlines()
    if line.startswith("R\t")
    and line.split("\t")[3] in algebra.__all__
    and line.split("\t")[7] == "0"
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
    result = [[int(v) for v in slots[:count]]]
    slots = slots[count:]
    if name == "basis_product":
        return [*result, *map(int, slots)]
    arity = len(inspect.signature(getattr(algebra, name)).parameters) - 2
    if name == "norm":
        return [*result, slots]
    for _ in range(arity - 1):
        count = int(slots.pop(0))
        result.append(slots[:count])
        slots = slots[count:]
    return [*result, slots, [0.0] * (1 << len(result[0]))]


@pytest.mark.parametrize("row", ROWS, ids=lambda row: "-".join(row[1:5]))
def test_core_bits(row: list[str]) -> None:
    """Given Rust hex results, when called, then Python returns identical bits."""
    args = arguments(row)
    result = getattr(algebra, row[3])(*args)
    if result is None:
        result = args[-1]
    if isinstance(result, float):
        result = (result,)
    expected = [struct.unpack(">d", bytes.fromhex(v))[0] for v in row[6].split(",")]
    # f32 rows compare with struct.pack('<f', v); other rows compare binary64.
    precision = "<d"
    verify(
        [struct.pack(precision, v) for v in result]
        == [struct.pack(precision, v) for v in expected],
    )
    if "f32" in row[1] and all(abs(v) <= 3.4028234663852886e38 for v in expected):
        verify([struct.pack("<f", v) for v in result] == [struct.pack("<f", v) for v in expected])


def test_surface() -> None:
    """Given the stubs, then every export has matching parameters and version."""
    tree = ast.parse((ROOT / "python/ricemath_algebras/__init__.pyi").read_text())
    stubs = {
        node.name: [v.arg for v in node.args.args]
        for node in tree.body
        if isinstance(node, ast.FunctionDef)
    }
    for name in algebra.__all__:
        function = getattr(algebra, name)
        verify(list(inspect.signature(function).parameters) == stubs[name])
        verify(function.__name__ == name and function.__doc__)
        verify(len({row[5] for row in ROWS if row[3] == name}) > 1)
    verify(
        algebra.__version__
        == re.search(r'^version = "([^"]+)"', (ROOT / "Cargo.toml").read_text(), re.MULTILINE)[1],
    )
    header = (ROOT / "capi/include/ricemath_algebras.h").read_text()
    verify(
        ["rm_algebras_" + row[0] for row in _native.PROTOTYPES]
        == re.findall(r"^.*?\b(rm_algebras_\w+)\(", header, re.MULTILINE),
    )


@pytest.mark.parametrize(
    ("name", "args", "native_args", "error"),
    [
        (
            "norm",
            ([], [float("nan")]),
            (ct.c_int8 * 0, [], [float("nan")]),
            algebra.InvalidInputError,
        ),
        ("inverse", ([], [0.0], [17.0]), (ct.c_int8 * 0, [], [0.0]), algebra.NoValueError),
        ("dual_sin", ([0.0],), (ct.c_double * 1, [0.0], []), algebra.InvalidInputError),
    ],
)
def test_error(name: str, args: tuple, native_args: tuple, error: type[Exception]) -> None:
    """Given one error per module, then Python preserves that C call's detail."""
    kind, sig, values = native_args
    out = (ct.c_double * 2)()
    detail = _native.ErrorDetail()
    if name == "dual_sin":
        code = _native.LIB.rm_algebras_dual_sin(kind(*sig), len(sig), out, 2, ct.byref(detail))
    else:
        function = getattr(
            _native.LIB,
            "rm_algebras_cd_norm" if name == "norm" else "rm_algebras_division_inverse",
        )
        inputs = [kind(*sig), len(sig), (ct.c_double * len(values))(*values), len(values), out]
        code = function(*inputs, *([len(out)] if name == "inverse" else []), ct.byref(detail))
    with pytest.raises(error) as caught:
        getattr(algebra, name)(*args)
    failure = caught.value
    verify(
        (failure.status, failure.kind, failure.name, failure.reason, failure.position)
        == (
            code,
            code & 255,
            detail.field.decode(),
            detail.reason.decode(),
            (code >> 8) - 1 if code >> 8 else None,
        ),
    )
    verify(failure.kind_name == _native.LIB.rm_algebras_error_kind_name(code).decode())
    if name == "inverse":
        verify(args[-1] == [17.0])


@pytest.mark.parametrize("code", [1, 2, 3, 4, 5, 255])
def test_detail_numbers(code: int) -> None:
    """Given presence bits, then only marked numeric fields appear on exceptions."""
    detail = _native.ErrorDetail(set=5, expected=7, index=9)
    with pytest.raises(algebra.AlgebrasError) as caught:
        check(code, detail)
    verify(
        (caught.value.expected, caught.value.index) == (detail.expected, detail.index),
    )
    verify(not hasattr(caught.value, "found"))


def test_missing_library(tmp_path: Path) -> None:
    """Given an absent explicit path, then importing reports both search places."""
    missing = str(tmp_path / "absent-library")
    run = subprocess.run(
        [sys.executable, "-c", "import ricemath_algebras"],
        env=os.environ | {"RICEMATH_ALGEBRAS_LIB": missing},
        capture_output=True,
        text=True,
        check=False,
    )
    verify(run.returncode != 0)
    verify("LibraryNotFoundError" in run.stderr and missing in run.stderr)
    verify(str(ROOT / "target/release") in run.stderr)
