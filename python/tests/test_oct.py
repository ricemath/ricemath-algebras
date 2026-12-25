# Copyright (c) 2026 Kevin J. Rice
"""Given the fixture of the integral, zero-divisor and symmetry functions, then both forms replay it.

The fixture is tests/fixtures/oct_wasm.tsv (generator tools/oracle/gen_oct_wasm.py). A row holds a
function, a case number, the argument numbers and the oracle result: `-` means no oracle (the
forms must still agree bit for bit), `~` marks a float oracle within 64 eps. The ctypes form is
`pyrmathalgebras._oct`; the compiled form is the pyo3 module built from python/pyo3/src/lib.rs.
"""

import inspect
import math
import re
import struct
from collections.abc import Callable
from fractions import Fraction
from pathlib import Path
from types import ModuleType

import pytest
from pyrmathalgebras import _oct as ctypes_form
from test_pyo3_errors import build

FIXTURE = Path(__file__).resolve().parents[2] / "tests" / "fixtures" / "oct_wasm.tsv"
EPS = 2.0**-52
# The names of the three modules that the Python test pending list holds: none.
PENDING: tuple[str, ...] = ()
INTEGER = re.compile(r"-?\d+")


def number(token: str) -> int | float:
    """Return an int for an integer token, else a float."""
    return int(token) if INTEGER.fullmatch(token) else float(token)


def args_of(name: str, a: list) -> tuple:
    """Return the call arguments of one fixture row (the layout of docs/wasm.md)."""
    if name.startswith("hurwitz") and name.split("_")[1] in {"mul", "div"}:
        return (a[:4], a[4:8])
    if name == "hurwitz_nearest_exact":
        return ([Fraction(n, d) for n, d in zip(a[:4], a[4:8], strict=True)],)
    if name == "octonion_nearest_exact":
        return (a[0], [Fraction(n, d) for n, d in zip(a[1:9], a[9:17], strict=True)])
    if name in {"integral_octonion_mul", "octonion_div_rem_right", "octonion_div_rem_left"}:
        return (a[0], a[1:9], a[9:17])
    if name in {"is_integral_octonion", "octonion_norm", "octonion_nearest"}:
        return (a[0], a[1:9])
    if name in {"octonion_for_each", "octonion_unit"}:
        return (a[0], a[1])
    if name.endswith(("zero_divisor_in", "annihilator_in", "zero_divisor_float_in")) or (
        name == "annihilator_float_in"
    ):
        k = a[0]
        return (a[1 : 1 + k], a[1 + k], a[2 + k :])
    if name == "annihilator_angles":
        return (a[:16], a[16:32])
    if name == "zero_divisor_from_octonions":
        return (a[:7], a[7:14])
    if name.startswith("derivation_matrix"):
        return (a[:8], a[8:16])
    if name.startswith("triality_identity_holds"):
        return (a[:8], a[8:16], a[16:24])
    if name == "automorphism_from_triple_float":
        return (a[:24], a[24])
    if name.startswith("derivation_basis"):
        return ()
    if name in {"hurwitz_count", "octonion_count", "hurwitz_for_each", "hurwitz_unit"} or (
        name.startswith(("zero_divisor_work", "two_term"))
    ):
        return (a[0],)
    return (a,)


def flatten(value: object) -> list:
    """Return the numbers of a result in one list (a flag is 0 or 1)."""
    if isinstance(value, (tuple, list)):
        return [x for item in value for x in flatten(item)]
    return [int(value) if isinstance(value, bool) else value]


def bits(values: list) -> list:
    """Return values comparable bit for bit (floats by their 64 bits)."""
    return [struct.pack("<d", v) if isinstance(v, float) else v for v in values]


def outcome(function: Callable, arguments: tuple) -> tuple:
    """Return `("ok", bits)` or `("error", class name, status, name)` of one call."""
    try:
        return ("ok", bits(flatten(function(*arguments))))
    except Exception as error:  # noqa: BLE001 - every kind of failure is compared
        return ("error", type(error).__name__, getattr(error, "status", None), error.args)


def rows() -> list[tuple[str, str, list, str]]:
    """Return the fixture rows: name, case, arguments, oracle result."""
    found = []
    for line in FIXTURE.read_text().splitlines():
        if not line or line.startswith(("#", "function\t")):
            continue
        name, case, args, want = line.split("\t")
        values = [] if args == "-" else [number(t) for t in args.split(",")]
        found.append((name, case, values, want))
    return found


ROWS = rows()


def check_oracle(name: str, got: list, want: str) -> None:
    """Compare a result with the oracle of the fixture row."""
    if want == "-":
        return
    approx = want.startswith("~")
    expected = [number(t) for t in want.lstrip("~").split(",")]
    assert len(got) == len(expected), (name, got, expected)
    for have, need in zip(got, expected, strict=True):
        if approx:
            assert abs(have - need) <= 64 * EPS * max(1.0, abs(need)), (name, have, need)
        else:
            assert have == need, (name, have, need)


def replay(form: ModuleType) -> None:
    """Replay each row in `form`: the oracle holds and every function has a row."""
    seen = set()
    for name, case, values, want in ROWS:
        function = getattr(form, name)
        seen.add(name)
        result = outcome(function, args_of(name, values))
        if want != "-":
            assert result[0] == "ok", (name, case, result)
            check_oracle(name, flatten_result(result), want)
    assert seen == set(ctypes_form.NAMES)


def flatten_result(result: tuple) -> list:
    """Return the numbers of an `ok` outcome."""
    return [struct.unpack("<d", v)[0] if isinstance(v, bytes) else v for v in result[1]]


@pytest.fixture(scope="module")
def compiled() -> ModuleType:
    """Return the compiled form (the pyo3 module built once by test_pyo3_errors)."""
    return build()


def test_every_new_function_replays_its_fixtures_in_the_ctypes_form() -> None:
    """Given the new fixtures, when replayed on the ctypes form, then all rows pass bit for bit."""
    replay(ctypes_form)


def test_every_new_function_replays_its_fixtures_in_the_compiled_form(compiled: ModuleType) -> None:
    """Given the new fixtures, when replayed on the compiled form, then all rows pass."""
    replay(compiled)


def test_the_ctypes_and_compiled_forms_agree(compiled: ModuleType) -> None:
    """Given the same inputs, when a function is called in both forms, then results are equal."""
    for name, case, values, _ in ROWS:
        arguments = args_of(name, values)
        mine = outcome(getattr(ctypes_form, name), arguments)
        theirs = outcome(getattr(compiled, name), arguments)
        assert mine[:3] == theirs[:3], (name, case, mine, theirs)


def test_both_forms_refuse_bad_lengths_the_same_way(compiled: ModuleType) -> None:
    """Given a wrong element length, when called, then both forms raise a ValueError."""
    for form in (ctypes_form, compiled):
        with pytest.raises(ValueError, match="needs"):
            form.hurwitz_norm([1, 2, 3])
        with pytest.raises(ValueError, match="needs"):
            form.is_derivation([0.0] * 63)


def test_the_python_pending_list_holds_no_name_of_the_three_modules() -> None:
    """Given the pending list, when the tests run, then it holds no name of the three modules."""
    assert not set(PENDING) & set(ctypes_form.NAMES)
    assert PENDING == ()


def test_each_public_function_has_a_documentation_line_and_the_same_parameters(
    compiled: ModuleType,
) -> None:
    """Given the two forms, then each function has the same parameter names and a docstring."""
    for name in ctypes_form.NAMES:
        mine, theirs = getattr(ctypes_form, name), getattr(compiled, name)
        assert mine.__doc__, name
        assert list(inspect.signature(mine).parameters) == list(
            inspect.signature(theirs).parameters
        ), name


def test_division_with_remainder_and_zero_divisors_examples(compiled: ModuleType) -> None:
    """Given the examples of the user page, when run in both forms, then the results are known."""
    for form in (ctypes_form, compiled):
        q, r = form.hurwitz_div_rem_right([6, -4, 2, -2], [2, 2, 0, 0])
        product = form.hurwitz_mul(q, [2, 2, 0, 0])
        assert [x + y for x, y in zip(product, r, strict=True)] == [6, -4, 2, -2]
        assert form.hurwitz_norm(r) < form.hurwitz_norm([2, 2, 0, 0])
        elements, planes = form.two_term_zero_divisor_count(5)
        assert len(form.two_term_zero_divisor_planes(5)) == planes
        assert elements >= planes > 0
        assert math.isfinite(elements)
