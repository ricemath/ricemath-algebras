#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given the part-2 surface, when imported, then every binding exists."""

import ast
import inspect
import os
import struct
from itertools import chain
from pathlib import Path
from typing import TYPE_CHECKING
from unittest import TestCase
from unittest.mock import patch

import pytest
import ricemath_algebras as algebra
from ricemath_algebras import _native
from ricemath_algebras._errors import check

if TYPE_CHECKING:
    from collections.abc import Sequence

verify = TestCase().assertTrue
NAMES = [
    "exp",
    "ln",
    "powf",
    "sin",
    "cos",
    "sinh",
    "cosh",
    "left_mul_matrix",
    "right_mul_matrix",
    "cross7",
    "two_term_zero_divisors",
    "is_zero_divisor_pair",
    "is_commutative",
    "is_associative",
    "is_alternative",
    "is_flexible",
    "is_composition",
    "split_polar",
    "split_from_polar",
    "to_null_basis",
    "from_null_basis",
    "split_sqrt",
    "split_sin",
    "split_cos",
    "split_quaternion_to_matrix",
    "split_quaternion_from_matrix",
    "split_quaternion_kind",
]


@pytest.mark.parametrize("name", NAMES)
def test_surface(name: str) -> None:
    """Given a part-2 function name, then the package exposes a callable."""
    verify(callable(getattr(algebra, name)))


# Hex results are written by one native Rust-core replay in the gate, not by Python.
# f32 rows additionally compare their bits through struct.pack("<f", v).
RESULTS = Path(os.environ["RICEMATH_ALGEBRAS_RESULTS"]).read_text().splitlines()
ROWS = [
    row
    for row in (line.split("\t") for line in RESULTS)
    if row[0] == "R" and row[3] in NAMES and row[7] == "0"
]


def arguments(row: list[str]) -> list:
    """Decode native wire slots into the Rust function's Python arguments."""
    slots = [struct.unpack(">d", bytes.fromhex(v))[0] for v in row[5].split(",")]
    name = row[3]
    if name == "cross7":
        return [slots[:7], slots[7:]]
    if "sig" not in inspect.signature(getattr(algebra, name)).parameters:
        return slots if name == "split_from_polar" else [slots]
    count = int(slots.pop(0))
    sig = [int(v) for v in slots[:count]]
    slots = slots[count:]
    dim = 1 << len(sig)
    if name.startswith("is_") and name != "is_zero_divisor_pair":
        return [sig]
    if name == "two_term_zero_divisors":
        return [sig, [(0,) * 6] * int(slots[0])]
    if name in {"powf", "is_zero_divisor_pair"}:
        count = int(slots.pop(0))
        a, rest = slots[:count], slots[count:]
        return [sig, a, rest] if name == "is_zero_divisor_pair" else [sig, a, rest[0], [0.0] * dim]
    return [
        sig,
        slots,
        [0.0] * (dim * dim if name in {"left_mul_matrix", "right_mul_matrix"} else dim),
    ]


@pytest.mark.parametrize("row", ROWS, ids=lambda row: "-".join(row[1:5]))
def test_core_bits(row: list[str]) -> None:
    """Given Rust hex, when a part-2 function runs, then every result bit agrees."""
    args = arguments(row)
    result = getattr(algebra, row[3])(*args)
    if row[3] == "two_term_zero_divisors":
        result = [result, *chain.from_iterable(args[-1][:result])]
    elif result is None:
        result = args[-1]
    elif isinstance(result, (bool, int)):
        result = [result]
    expected = [struct.unpack(">d", bytes.fromhex(v))[0] for v in row[6].split(",")]
    verify([struct.pack("<d", v) for v in result] == [struct.pack("<d", v) for v in expected])
    if "f32" in row[1] and all(abs(v) <= float.fromhex("0x1.fffffep127") for v in expected):
        verify([struct.pack("<f", v) for v in result] == [struct.pack("<f", v) for v in expected])


@pytest.mark.parametrize("name", NAMES)
def test_signatures_and_coverage(name: str) -> None:
    """Given stubs, then named imports have matching signatures and two native inputs."""
    stub = Path(algebra.__file__).with_suffix(".pyi")
    functions = [n for n in ast.parse(stub.read_text()).body if isinstance(n, ast.FunctionDef)]
    params = {n.name: [v.arg for v in n.args.args] for n in functions}
    function = getattr(algebra, name)
    verify(list(inspect.signature(function).parameters) == params[name])
    verify(set(function.__annotations__) == {*params[name], "return"})
    verify(function.__name__ == name and name in function.__doc__)
    verify(len({row[5] for row in ROWS if row[3] == name}) > 1)


@pytest.mark.parametrize(
    ("name", "args"),
    [
        ("exp", ([], [float("nan")], [17.0])),
        ("cross7", ([float("nan")] * 7, [0.0] * 7)),
        ("is_commutative", ([2],)),
        ("split_polar", ([float("nan"), 0.0],)),
        ("split_quaternion_kind", ([float("nan")] * 4,)),
    ],
)
def test_c_error_details(name: str, args: tuple) -> None:
    """Given invalid inputs in each module, then retain that call's C error detail."""
    with (
        patch("ricemath_algebras._functions.check", wraps=check) as native,
        pytest.raises(algebra.InvalidInputError) as caught,
    ):
        getattr(algebra, name)(*args)
    code, detail = native.call_args.args
    failure = caught.value
    expected = (code, detail.field.decode(), detail.reason.decode())
    verify((failure.status, failure.name, failure.reason) == expected)
    verify(failure.position == ((code >> 8) - 1 if code >> 8 else None))
    verify(failure.kind_name == _native.LIB.rm_algebras_error_kind_name(code).decode())
    for bit, field in enumerate(("expected", "found", "index", "expected_value", "found_value")):
        if detail.set & 1 << bit:
            verify(getattr(failure, field) == getattr(detail, field))


@pytest.mark.parametrize(
    ("name", "args"),
    [
        ("cross7", ([0.0] * 6, [0.0] * 7)),
        ("split_sqrt", ([1.0],)),
        ("split_quaternion_to_matrix", ([0.0] * 5,)),
    ],
)
def test_fixed_lengths(name: str, args: tuple) -> None:
    """Given a wrong fixed-array length, then reject it before C can read the buffer."""
    with pytest.raises(ValueError, match="must hold exactly"):
        getattr(algebra, name)(*args)


def test_output_semantics() -> None:
    """Given oversized or failed outputs, then preserve trailing slots and failed buffers."""
    out = [0.0, 19.0]
    verify(algebra.exp([], [0.0], out) is None)
    verify([v.hex() for v in out] == [(1.0).hex(), (19.0).hex()])
    with pytest.raises(algebra.NoValueError):
        algebra.ln([], [0.0], out)
    verify([v.hex() for v in out] == [(1.0).hex(), (19.0).hex()])
    matrix = [0.0, 23.0]
    algebra.left_mul_matrix([], [2.0], matrix)
    verify([v.hex() for v in matrix] == [(2.0).hex(), (23.0).hex()])
    pairs: list[Sequence[int]] = [(9,) * 6]
    verify(algebra.two_term_zero_divisors([], pairs) == 0)
    verify(pairs == [(9,) * 6])
    verify(algebra.two_term_zero_divisors([1], []) > 0)
