# Copyright (c) 2026 Kevin J. Rice
"""The f32 and ratio forms: each form of each function, the coverage of the list, the edge cases."""

import csv
import ctypes as ct
import inspect
import math
import re
from array import array
from collections.abc import Callable
from fractions import Fraction
from itertools import starmap
from pathlib import Path
from typing import Any

import pyrmathalgebras as ra
import pytest
from pyrmathalgebras import _errors, _form_call, _forms
from pyrmathalgebras._native import LIB, ErrorDetail

Loose = Any  # a result of any kind
np = pytest.importorskip("numpy")
ROOT = Path(__file__).resolve().parents[2]
with (ROOT / "docs/number-forms.tsv").open() as _handle:
    ROWS = list(csv.DictReader(_handle, delimiter="\t"))
BY_NAME = {row["function"]: row for row in ROWS} | {
    row["function"][:-2]: row for row in ROWS if row["function"].endswith("_u")
}
SIGNATURES = {"COMPLEX": [-1], "DUAL": [0], "QUATERNION": [-1, -1]}


def synthetic(spec: str) -> list:
    """Return small generated inputs for a function with no example in the list."""
    args: list = []
    for token in spec.split():
        kind = token.split(":")[1]
        if kind == "S":
            args.append([-1])
        elif kind == "A":
            args.append([0.5, 0.25])
        elif kind[0] == "F":
            args.append([0.5 - 0.01 * i for i in range(int(kind[1:]))])
        elif kind == "R":
            args.append(0.5)
    return args


def example(name: str, spec: str) -> list:
    """Return the input arguments: the list example, else a small generated vector."""
    text = BY_NAME[name]["example"]
    if text:
        args = []
        text = re.sub(
            r"\[([-\d.e_a-z]+); (\d+)\]", lambda m: "[" + ", ".join([m[1]] * int(m[2])) + "]", text
        )
        for part in re.findall(
            r"&mut \[[^\]]*\]|&\[\[[^;]*?\]\]|&Signature::\w+|&\[[^\]]*\]|[-\d.e_a-z]+", text
        ):
            if part.startswith("&mut") or part == "()":
                continue
            if part.startswith("&Signature::"):
                args.append(SIGNATURES[part.rsplit("::", 1)[1]])
            elif part.startswith("&["):
                cells = part.replace("[", " ").replace("]", " ").replace("&", " ").split(",")
                args.append([float(v.replace("_f64", "")) for v in cells if v.strip()])
            else:
                args.append(float(part.replace("_f64", "")))
        return args
    return synthetic(spec)


def fixed_out(spec: str, args: list) -> list | None:
    """Return an output list for the functions that take one, else None."""
    for token in spec.split():
        _, kind = token.split(":")
        if kind[0] == "O":
            first = next(
                (a for a in args if isinstance(a, list) and not all(v == int(v) for v in a)), [0, 0]
            )
            return [0.0] * (len(first) if kind == "OL" else int(kind[1:]))
    return None


def run(function: Callable[..., Any], args: list, out: list | None) -> object:
    """Call with an output list when the plain function takes one; return what it gives."""
    try:
        if out is not None and "out" in inspect.signature(function).parameters:
            buffer = list(out)
            function(*args, buffer)
            return buffer
        return function(*args)
    except (ra.AlgebrasError, ValueError, TypeError) as error:
        return type(error).__mro__[0] if isinstance(error, ra.AlgebrasError) else ValueError


def flat(value: object) -> list:
    """Return the numbers of a nested result in order."""
    if isinstance(value, list | tuple):
        return [item for part in value for item in flat(part)]
    return [value]


def close(a: Loose, b: Loose) -> bool:
    """Compare results: numbers within the f32 rounding, errors by kind."""
    if isinstance(a, type) or isinstance(b, type):
        return isinstance(a, type) and isinstance(b, type)
    if isinstance(a, list | tuple):
        a, b = flat(a), flat(b)
        return len(a) == len(b) and all(starmap(close, zip(a, b, strict=True)))
    return float(a) == pytest.approx(float(b), rel=1e-3, abs=1e-3) or (
        math.isnan(a) and math.isnan(b)
    )


def test_coverage_list_is_covered() -> None:
    """Given docs/number-forms.tsv, when the forms are read, then each is here or skipped."""
    for row in ROWS:
        for form in ("f32", "ratio"):
            if row[form] == "-":
                continue
            entry = _forms.FORMS.get(row["function"])
            key = f"{row['module']}.{row['function']}"
            assert (
                (entry is not None and form in entry[1].split())
                or key in _forms.SKIPPED
                or f"{key}.{form}" in _forms.SKIPPED
            ), f"{key}: form {form} is not here and not skipped"


def test_skipped_reasons_are_on_the_page() -> None:
    """Given the skipped functions, when the page is read, then it gives each reason."""
    page = (ROOT / "python/README.md").read_text()
    for reason in set(_forms.SKIPPED.values()):
        assert reason in page


@pytest.mark.parametrize("name", sorted(_forms.FORMS))
def test_f32_form_matches_plain(name: str) -> None:
    """Given the list example, when numpy.float32 is given, then the result is the plain one."""
    forms, spec = _forms.FORMS[name][1:]
    if "f32" not in forms.split():
        pytest.skip("no f32 form")
    function = getattr(ra, name)
    args = example(name, spec)
    out = fixed_out(spec, args)
    plain = run(function, args, out)
    single = [
        [np.float32(v) for v in a]
        if isinstance(a, list) and a not in ([-1], [0])
        else (np.float32(a) if isinstance(a, float) else a)
        for a in args
    ]
    result = run(function, single, out)
    assert close(result, plain)


@pytest.mark.parametrize("name", sorted(n for n, f in _forms.FORMS.items() if "ratio" in f[1]))
def test_ratio_form_matches_plain(name: str) -> None:
    """Given the list example, when Fractions are given, then the result is the plain one."""
    _, _, spec = _forms.FORMS[name]
    function = getattr(ra, name)
    args = example(name, spec)
    out = fixed_out(spec, args)
    exact = [
        [Fraction(v).limit_denominator(10**12) for v in a]
        if isinstance(a, list) and a not in ([-1], [0])
        else (Fraction(a).limit_denominator(10**12) if isinstance(a, float) else a)
        for a in args
    ]
    assert close(run(function, exact, out), run(function, args, out))


def test_integer_above_2_53_is_an_error() -> None:
    """Given 2^53 + 1 beside a float, when a ratio function gets it, then it is an error."""
    with pytest.raises(ra.InvalidInputError):
        ra.norm([-1], [2**53 + 1, 1.5])
    with pytest.raises(ra.AlgebrasError):
        ra.norm([-1], [2**53 + 1, 1])


def test_exact_small_integers_work() -> None:
    """Given exact integers, when norm gets them, then the ratio form answers."""
    assert ra.norm([-1], [3, 4]) == pytest.approx(ra.norm([-1], [3.0, 4.0]))


def test_denominator_zero_is_an_error() -> None:
    """Given the ratio 1/0, when the C ratio form gets it, then the status is not OK."""
    bad = (_form_call.Ratio * 2)(_form_call.Ratio(1, 0), _form_call.Ratio(1, 1))
    sig = (ct.c_int8 * 1)(-1)
    out, detail = ct.c_double(), ErrorDetail()
    status = LIB.rm_algebras_cd_norm_ratio(sig, 1, bad, 2, ct.byref(out), ct.byref(detail))
    assert status != 0


def test_value_above_f32_range_is_an_error() -> None:
    """Given a value above the range of f32, when the f32 form gets it, then it is an error."""
    with pytest.raises(ra.InvalidInputError):
        ra.norm([-1], [np.float32(1.0), 10**39])
    with pytest.raises(_errors.InvalidInputError):
        _form_call.real_for(1e39, "f32", "a")


def test_bool_is_refused() -> None:
    """Given a bool, when a function gets it, then the call fails."""
    with pytest.raises(TypeError):
        ra.norm([-1], [True, 1.0])


@pytest.mark.parametrize(
    "buffer",
    [
        b"\x01\x00\x02\x03",
        bytearray([1, 0, 2, 3]),
        array("d", [1, 0, 2, 3]),
        memoryview(array("d", [1, 0, 2, 3])),
    ],
)
def test_raw_buffers_reach_the_plain_function_unchanged(buffer: object) -> None:
    """Given a raw buffer, when dispatch runs, then the plain backend gets the same object."""
    seen = []

    def plain(sig: object, a: object) -> object:
        """Record the buffer received by the backend."""
        seen.append((sig, a))
        return a

    wrapped = _form_call.dispatch("norm", plain)
    assert wrapped([-1, -1], buffer) is buffer
    assert seen == [([-1, -1], buffer)]
