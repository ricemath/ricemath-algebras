# Copyright (c) 2026 Kevin J. Rice
"""Given the ctypes package and the pyo3 module, then their functions are equal."""

import ast
import inspect
import itertools
import math
import threading
import time
from array import array
from collections.abc import Callable
from pathlib import Path
from types import ModuleType
from unittest import TestCase

import pyrmathalgebras as ctypes_layer
import pytest
from pyrmathalgebras import _errors, _form_call, _functions, _large, _oct
from test_pyo3_errors import build

verify = TestCase().assertTrue
same = TestCase().assertEqual
NAMES = sorted({**_functions.FUNCTIONS, **_functions.PART2})
STUB = Path(__file__).resolve().parents[1] / "pyrmathalgebras" / "_native_pyo3.pyi"
NAN = math.nan
SIGS = ([-1, -1], [1, -1], [], [2], [-1, -1, -1], [-1, 5])
FIXED = {"cross7": 7, "q": 4, "m": 4}
SHORTEST = 0.02


@pytest.fixture(scope="module")
def native() -> ModuleType:
    """Return the pyo3 module, built once by the shared build of test_pyo3_errors."""
    return build()


def vectors(size: int) -> list[list[float]]:
    """Return good and bad float inputs around one length."""
    good = [0.5 + k / 4 for k in range(size)]
    return [good, [0.0] * size, [NAN, *good[1:]], good[:-1], [*good, 1.0], [], [2.0] * size]


def candidates(name: str, parameter: str) -> list[object]:
    """Return the inputs of one parameter: the first is good, the others give errors."""
    size = FIXED.get(parameter, 7 if name == "cross7" else 4 if "quaternion" in name else 2)
    table = {
        "sig": list(SIGS),
        "i": [1, 0, 3, 64, -1, 100],
        "j": [2, 0, 3, 64, -1, 100],
        "p": [0.5, -1.0, 0.0, NAN, 3.0],
        "rho": [1.0, -1.0, 0.0, NAN],
        "phi": [0.5, 0.0, NAN, 1e308],
    }
    if name == "from_null_basis" and parameter == "p":
        return vectors(2)
    if name == "two_term_zero_divisors" and parameter == "out":
        return [[(0,) * 6] * 3, [], [(1, 2, 3, 4, 5, 6)] * 200]
    if parameter in table:
        return table[parameter]
    sized = "sig" in inspect.signature(getattr(ctypes_layer, name)).parameters
    return vectors(4 if sized else size)


def outcome(function: Callable[..., object], arguments: list[object]) -> tuple[object, ...]:
    """Return the result or the exception of a call, with the outputs that it wrote."""
    copies = [list(a) if isinstance(a, list) else a for a in arguments]
    errors = (
        _errors.AlgebrasError,
        build().AlgebrasError,
        ArithmeticError,
        AttributeError,
        BufferError,
        LookupError,
        OSError,
        RuntimeError,
        ValueError,
    )
    try:
        result = function(*copies)
    except TypeError:
        return ("TypeError",)
    except errors as error:
        return ("error", type(error).__name__, error.args, sorted(vars(error).items()))
    return ("ok", repr(result), repr(copies))


def calls(name: str) -> list[list[object]]:
    """Return the good call and each call that changes one parameter."""
    names = list(inspect.signature(getattr(ctypes_layer, name)).parameters)
    choices = [candidates(name, key) for key in names]
    good = [choice[0] for choice in choices]
    rows = [good]
    for position, choice in enumerate(choices):
        rows += [[*good[:position], other, *good[position + 1 :]] for other in choice[1:]]
    return rows


def test_the_public_names_and_signatures_are_equal(native: ModuleType) -> None:
    """Given both layers, when the public names are compared, then each signature is equal."""
    for name in NAMES:
        mine = inspect.signature(getattr(native, name))
        theirs = inspect.signature(getattr(ctypes_layer, name))
        shape = [(p.name, p.kind, p.default) for p in theirs.parameters.values()]
        same([(p.name, p.kind, p.default) for p in mine.parameters.values()], shape, name)


def test_the_error_classes_are_equal_per_function(native: ModuleType) -> None:
    """Given inputs for each documented C status, then both layers give the same outcome."""
    seen = set()
    for name in NAMES:
        for arguments in calls(name):
            mine = outcome(getattr(native, name), arguments)
            theirs = outcome(getattr(ctypes_layer, name), arguments)
            same(mine, theirs, (name, arguments))
            seen.add(mine[1] if mine[0] == "error" else mine[0])
    verify({"ok", "InvalidInputError", "NoValueError", "ValueError"} <= seen, seen)


def test_the_f64_and_f32_forms_are_equal(native: ModuleType) -> None:
    """Given the ctypes forms, then the pyo3 module has the same f64 forms and no other form."""
    public = {n for n in dir(native) if not n.startswith("_") and callable(getattr(native, n))}
    extra = {"error_class", "raise_status", "raise_core_error"}
    classes = {n for n in public if isinstance(getattr(native, n), type)}
    same(public - extra - classes, set(NAMES) | set(_oct.NAMES) | set(_large.NAMES))
    same([n for n in public if n.endswith(("_f32", "_f64")) and n not in _large.NAMES], [])


def test_slice_inputs_use_the_buffer_protocol(native: ModuleType) -> None:
    """Given buffers, array.array and memoryview inputs, then both layers give equal results."""
    values = [0.5, -1.25, 2.0, 0.75]
    doubles = array("d", values)
    forms = [doubles, memoryview(doubles), memoryview(doubles.tobytes()).cast("d")]
    forms += [bytearray(b"\x01\x02\x03\x04"), b"\x01\x00\x02\x03", tuple(values)]
    for form in forms:
        for name, extra in (("norm", ()), ("mul", (form,)), ("exp", ())):
            arguments = [[-1, -1], form, *extra]
            if name != "norm":
                arguments.append([0.0] * 4)
            mine = outcome(getattr(native, name), arguments)
            same(mine, outcome(getattr(ctypes_layer, name), arguments), (name, form))
            same(mine[0], "ok")
            wrapped = _form_call.dispatch(name, getattr(native, name))
            same(mine, outcome(wrapped, arguments), ("wrapped", name, form))
        pair = array("d", values[:2])
        for name in ("dual_sin", "split_polar", "to_null_basis"):
            mine = outcome(getattr(native, name), [memoryview(pair)])
            same(mine[:2], outcome(getattr(ctypes_layer, name), [pair])[:2], name)


@pytest.mark.parametrize("values", [[2**53 + 1, 1.5], [2**53 + 1, 1]])
def test_form_errors_use_the_native_exception_classes(native: ModuleType, values: list) -> None:
    """Given native dispatch, when conversion fails, then its public error retains every field."""
    plain = inspect.unwrap(ctypes_layer.norm)
    wrapped = _form_call.dispatch("norm", native.norm)
    with pytest.raises(_errors.AlgebrasError) as expected:
        _form_call.dispatch("norm", plain)([-1], values)
    with pytest.raises(native.AlgebrasError) as actual:
        wrapped([-1], values)
    same(type(actual.value).__name__, type(expected.value).__name__)
    same(actual.value.args, expected.value.args)
    same(vars(actual.value), vars(expected.value))


def test_bad_buffers_raise_the_same_errors(native: ModuleType) -> None:
    """Given empty, wrongly typed and non-contiguous buffers, then the outcomes are equal."""
    eight = array("d", [0.5 + k for k in range(8)])
    bad = [array("d"), memoryview(b""), array("i", [1, 2, 3, 4]), array("f", [1, 2, 3, 4])]
    bad += [memoryview(eight)[::2], memoryview(eight)[1::2], memoryview(eight)[::-2]]
    bad += [memoryview(eight.tobytes()).cast("d", (2, 4)), ["a", "b"]]
    for buffer, name in itertools.product(bad, ("norm", "mul", "dual_sin", "cross7", "split_sin")):
        arguments = {
            "norm": [[-1, -1], buffer],
            "mul": [[-1, -1], buffer, buffer, [0.0] * 4],
            "dual_sin": [buffer],
            "cross7": [buffer, [1.0] * 7],
            "split_sin": [buffer],
        }[name]
        mine = outcome(getattr(native, name), arguments)
        same(mine, outcome(getattr(ctypes_layer, name), arguments), (name, buffer))


def test_pure_math_releases_the_gil(native: ModuleType) -> None:
    """Given a long pure-math call in one thread, then a second Python thread continues to run."""
    sig = [-1] * 5
    start = time.perf_counter()
    native.is_flexible(sig)
    single = time.perf_counter() - start
    if single < SHORTEST:
        pytest.skip(f"the call is too short to measure ({single:.4f} s)")
    ticks: list[float] = []
    done = threading.Event()

    def count() -> None:
        while not done.wait(0.001):
            ticks.append(time.perf_counter())

    worker = threading.Thread(target=count)
    worker.start()
    try:
        start = time.perf_counter()
        native.is_flexible(sig)
        end = time.perf_counter()
    finally:
        done.set()
        worker.join()
    # Progress inside the call proves GIL release without bounding scheduler delays.
    margin = (end - start) / 4
    verify(any(start + margin < tick < end - margin for tick in ticks), (len(ticks), start, end))


def test_the_stubs_agree_with_the_module(native: ModuleType) -> None:
    """Given the .pyi stubs, then each public name has a stub with the same parameters."""
    tree = ast.parse(STUB.read_text())
    stubs = {
        n.name: [a.arg for a in n.args.args] for n in tree.body if isinstance(n, ast.FunctionDef)
    }
    classes = {n.name for n in tree.body if isinstance(n, ast.ClassDef)}
    for name in dir(native):
        value = getattr(native, name)
        if name.startswith("_") or not callable(value):
            continue
        if isinstance(value, type):
            verify(name in classes, name)
            continue
        same(stubs.get(name), list(inspect.signature(value).parameters), name)
    same(set(stubs) - set(dir(native)), set())
