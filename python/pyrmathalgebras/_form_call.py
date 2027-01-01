# Copyright (c) 2026 Kevin J. Rice
"""Choose the form of a function from the types of its real arguments.

All `float`: the plain function. `numpy.float32` in all of them: the `f32` function of the C
library. `int` or `fractions.Fraction` in all of them: the ratio function. An `int` beside a
`float` is checked and goes to the plain function: an `int` that a float cannot hold is an error.
`bool` is refused. numpy is never imported here: it is used only when the caller imported it.
"""

import ctypes as ct
import functools
import math
import sys
from collections.abc import Callable, MutableSequence, Sequence
from fractions import Fraction
from inspect import Signature, signature
from typing import Any

from ._errors import AlgebrasError, InvalidInputError, check
from ._forms import FORMS
from ._native import LIB, ErrorDetail

Loose = Any  # a value of a user type that is checked at run time
Real = float | int | Fraction
F32_MAX = 3.4028234663852886e38
EXACT_F64 = 2**53
EXACT_F32 = 2**24
INT64 = 2**63


class Ratio(ct.Structure):
    """The C structure rm_ratio: a numerator and a denominator."""

    _fields_ = [("num", ct.c_int64), ("den", ct.c_int64)]


def _refuse(field: str, reason: str) -> InvalidInputError:
    """Build the error of a value that the form cannot carry."""
    detail = ErrorDetail()
    detail.field = field.encode()[:31]
    detail.reason = reason.encode()[:127]
    return InvalidInputError(1, detail)


def _is_buffer(value: Loose) -> bool:
    """Tell a raw buffer (bytes, bytearray, memoryview, array.array) from a list of numbers."""
    return isinstance(value, bytes | bytearray | memoryview) or type(value).__name__ == "array"


def _tagged(value: Loose) -> list[tuple[str, object]]:
    """Flatten one real argument to (tag, value) pairs; the tag is f32, f64, int or frac."""
    if hasattr(value, "dtype") and hasattr(value, "ravel"):
        tag = "f32" if str(value.dtype) == "float32" else "f64"
        return [(tag, item) for item in value.ravel().tolist()]
    if isinstance(value, Sequence) and not isinstance(value, str | bytes):
        return [pair for item in value for pair in _tagged(item)]
    if isinstance(value, bool) or type(value).__name__ == "bool_":
        message = "a bool is not a number here"
        raise TypeError(message)
    if isinstance(value, Fraction):
        return [("frac", value)]
    if isinstance(value, int) or type(value).__name__.startswith(("int", "uint")):
        return [("int", int(value))]
    if type(value).__name__ == "float32":
        return [("f32", float(value))]
    if isinstance(value, float) or hasattr(value, "__float__"):
        return [("f64", float(value))]
    message = f"{type(value).__name__} is not a real number"
    raise TypeError(message)


def convert(value: Loose, limit: int, field: str) -> object:
    """Rebuild a real argument with each int and Fraction checked and turned into a float."""

    def one(item: Loose) -> float:
        if isinstance(item, int) and not isinstance(item, bool):
            if abs(item) > limit:
                raise _refuse(field, "the integer is not exact in the float form")
            return float(item)
        return float(item)

    if _is_buffer(value):
        return value
    if isinstance(value, Sequence) and not isinstance(value, str | bytes):
        return [convert(item, limit, field) for item in value]
    if hasattr(value, "dtype") and hasattr(value, "tolist"):
        return value
    return one(value)


def _flat(value: object) -> list[object]:
    """Return the numbers of a real argument in order."""
    return [item for _, item in _tagged(value)]


def _ratio(item: Loose, field: str) -> Ratio:
    """Make the C ratio of an int or Fraction."""
    number = Fraction(item)
    if abs(number.numerator) >= INT64 or number.denominator >= INT64:
        raise _refuse(field, "the value does not fit the ratio of the C library")
    return Ratio(number.numerator, number.denominator)


def real_for(item: Loose, form: str, field: str) -> object:
    """Convert one number for the C form."""
    if form == "ratio":
        return _ratio(item, field)
    number = float(item)
    if form == "f32":
        if math.isfinite(number) and abs(number) > F32_MAX:
            raise _refuse(field, "the value is above the range of f32")
        if isinstance(item, int) and abs(item) > EXACT_F32:
            raise _refuse(field, "the integer is not exact in f32")
    return number


def _input_args(name: str, kind: str, form: str, value: Loose) -> list:
    """C arguments of one input parameter."""
    scalar = {"f32": ct.c_float, "ratio": Ratio}[form]
    if kind == "S":
        data = list(value)
        return [(ct.c_int8 * len(data))(*data), ct.c_size_t(len(data))]
    if kind == "R":
        one = _flat(value)[0]
        return [_ratio(one, name) if form == "ratio" else scalar(real_for(one, form, name))]
    data = [real_for(item, form, name) for item in _flat(value)]
    if kind[0] == "F" and len(data) != int(kind[1:]):
        message = f"{name} must hold exactly {kind[1:]} numbers"
        raise ValueError(message)
    args: list = [(scalar * len(data))(*data)]
    if kind == "A":
        args.append(ct.c_size_t(len(data)))
    return args


def _output_args(kind: str, size: int, cell: Loose) -> list:
    """C arguments of one output parameter; `cell` is the buffer."""
    if kind == "B":
        return [ct.byref(cell)]
    return [cell, ct.c_size_t(size)] if kind == "OL" else [cell]


def _native_call(
    cname: str, form: str, params: list, values: dict, probe: Callable[[], int]
) -> tuple[list, object]:
    """Call the C function of one form; return the output values and the outputs' kind."""
    function = getattr(LIB, f"rm_algebras_{cname}_{form}")
    cargs: list = []
    outputs: list = []
    for name, kind in params:
        if kind == "B" or kind[0] == "O":
            if kind == "B":
                cell: Loose = ct.c_int32()
                size = 0
            else:
                given = values.get(name)
                size = (
                    len(given)
                    if given is not None
                    else (probe() if kind == "OL" else int(kind[1:]))
                )
                cell = ((ct.c_float if form == "f32" else ct.c_double) * size)()
            outputs.append((name, kind, cell))
            cargs += _output_args(kind, size, cell)
        else:
            cargs += _input_args(name, kind, form, values[name])
    detail = ErrorDetail()
    check(function(*cargs, ct.byref(detail)), detail)
    return outputs, form


def choose(bound: dict, real: list[str]) -> str:
    """Pick plain, f32 or ratio from the types of the real arguments."""
    tags = {
        tag
        for n in real
        if n in bound
        for tag, _ in (
            [("f64", 0.0)] if _is_buffer(bound[n]) else _tagged(bound[n])  # raw buffer: plain
        )
    }
    if "f64" in tags or not tags:
        return "plain"
    if "f32" in tags and tags <= {"f32", "int"}:
        return "f32"
    return "ratio" if tags <= {"int", "frac"} else "plain"


def render(outputs: list, form: str, bound: dict) -> object:
    """Turn the C buffers into the values that the caller gets; fill a given `out` list."""
    numpy = sys.modules.get("numpy")
    cast = numpy.float32 if form == "f32" and numpy else float
    results: list = []
    for _, kind, buffer in outputs:
        if kind == "B":
            results.append(bool(buffer.value))
        elif kind == "O1":
            results.append(cast(buffer[0]))
        else:
            results.append(tuple(cast(v) for v in buffer))
    given = bound.get(outputs[0][0]) if outputs else None
    if isinstance(given, MutableSequence) and outputs[0][1] != "B":
        given[:] = results[0]
        return None
    return results[0] if len(results) == 1 else tuple(results)


def _backend_errors(
    plain: Callable[..., object], invoke: Callable[..., object]
) -> Callable[..., object]:
    """Preserve the active backend's public exception classes and every error detail."""

    @functools.wraps(plain)
    def call(*args: object, **kwargs: object) -> object:
        try:
            return invoke(*args, **kwargs)
        except AlgebrasError as error:
            backend = sys.modules.get(plain.__module__)
            error_type = getattr(backend, type(error).__name__, type(error))
            if error_type is type(error):
                raise
            translated = error_type(*error.args)
            vars(translated).update(vars(error))
            raise translated from error

    return call


def dispatch(name: str, plain: Callable[..., object]) -> Callable[..., object]:
    """Wrap the plain function `name` so that it picks the form from the argument types."""
    cname, forms, spec = FORMS[name]
    have = forms.split()
    params = [tuple(token.split(":")) for token in spec.split()]
    real = [n for n, k in params if k in ("A", "R") or k[0] == "F"]
    try:
        sig: Signature | None = signature(plain)
    except (TypeError, ValueError):
        sig = None
    names = [n for n, k in params if k[0] != "O" and k != "B"]

    def plain_call(bound: dict, limit: int) -> object:
        """Call the plain function with each int checked and turned into a float."""
        for n in real:
            if n in bound:
                bound[n] = convert(bound[n], limit, n)
        return plain(**bound) if sig else plain(*bound.values())

    def invoke(*args: object, **kwargs: object) -> object:
        """Dispatch a call, retaining the ctypes error details until the backend is known."""
        bound = (
            dict(sig.bind(*args, **kwargs).arguments)
            if sig
            else dict(zip(names, args, strict=False))
        )
        form = choose(bound, real)
        if form not in have:
            return plain_call(bound, EXACT_F32 if form == "f32" else EXACT_F64)

        def probe() -> int:
            """Give the length that the plain function gives for the output."""
            spare = {n: convert(v, EXACT_F64, n) if n in real else v for n, v in bound.items()}
            try:
                got = plain(**spare)
            except (ArithmeticError, TypeError, ValueError, OSError):
                got = None
            first = next(n for n in real if n in bound)
            return len(_flat(got if got is not None else bound[first]))

        outputs, _ = _native_call(cname, form, params, bound, probe)
        return render(outputs, form, bound)

    call = _backend_errors(plain, invoke)
    call.__annotations__ = {
        key: (
            Sequence[Real]
            if "Sequence" in str(value) and key != "sig"
            else Real
            if value is float
            else value
        )
        for key, value in getattr(plain, "__annotations__", {}).items()
    }
    return call
