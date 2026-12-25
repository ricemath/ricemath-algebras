# Copyright (c) 2026 Kevin J. Rice
"""Given the fixture of the integral, zero-divisor and symmetry calls, then both forms replay it.

The fixture is tests/fixtures/oct_wasm.tsv (generator tools/oracle/gen_oct_wasm.py). A row holds a
function, a case number, the argument numbers and the oracle result: `-` means no oracle (the
forms must still agree bit for bit), `~` marks a float oracle within 64 eps. The ctypes form is
`pyrmathalgebras._oct`; the compiled form is the pyo3 module built from python/pyo3/src/lib.rs.
"""

import contextlib
import inspect
import io
import itertools
import math
import operator
import re
import struct
import types
from collections.abc import Callable
from fractions import Fraction
from pathlib import Path
from types import ModuleType

import pytest
from pyrmathalgebras import _oct as ctypes_form
from pyrmathalgebras._errors import AlgebrasError
from test_pyo3_errors import build

FIXTURE = Path(__file__).resolve().parents[2] / "tests" / "fixtures" / "oct_wasm.tsv"
EPS = 2.0**-52
# The names of the three modules that the Python test pending list holds: none.
PENDING: tuple[str, ...] = ()
INTEGER = re.compile(r"-?\d+")


def number(token: str) -> int | float:
    """Return an int for an integer token, else a float."""
    return int(token) if INTEGER.fullmatch(token) else float(token)


def _zero_divisor(a: list) -> tuple:
    """Return `(sig, side, v)` of a row: a signature count and gammas, the side, then the vector."""
    k = a[0]
    return (a[1 : 1 + k], a[1 + k], a[2 + k :])


def _exact(a: list, first: int) -> list:
    """Return the fractions of a row: numerators then denominators, from slot `first`."""
    half = (len(a) - first) // 2
    nums, dens = a[first : first + half], a[first + half :]
    return list(itertools.starmap(Fraction, zip(nums, dens, strict=True)))


# Name -> the call arguments of a row, as the layout of docs/wasm.md.
LAYOUT: dict[str, Callable[[list], tuple]] = {
    "hurwitz_mul": operator.itemgetter(slice(None, 4), slice(4, 8)),
    "hurwitz_div_rem_right": operator.itemgetter(slice(None, 4), slice(4, 8)),
    "hurwitz_div_rem_left": operator.itemgetter(slice(None, 4), slice(4, 8)),
    "hurwitz_nearest_exact": lambda a: (_exact(a, 0),),
    "octonion_nearest_exact": lambda a: (a[0], _exact(a, 1)),
    "integral_octonion_mul": operator.itemgetter(0, slice(1, 9), slice(9, 17)),
    "octonion_div_rem_right": operator.itemgetter(0, slice(1, 9), slice(9, 17)),
    "octonion_div_rem_left": operator.itemgetter(0, slice(1, 9), slice(9, 17)),
    "is_integral_octonion": operator.itemgetter(0, slice(1, 9)),
    "octonion_norm": operator.itemgetter(0, slice(1, 9)),
    "octonion_nearest": operator.itemgetter(0, slice(1, 9)),
    "octonion_for_each": operator.itemgetter(0, 1),
    "octonion_unit": operator.itemgetter(0, 1),
    "is_zero_divisor_in": _zero_divisor,
    "is_zero_divisor_float_in": _zero_divisor,
    "annihilator_in": _zero_divisor,
    "annihilator_float_in": _zero_divisor,
    "annihilator_angles": operator.itemgetter(slice(None, 16), slice(16, 32)),
    "zero_divisor_from_octonions": operator.itemgetter(slice(None, 7), slice(7, 14)),
    "derivation_matrix": operator.itemgetter(slice(None, 8), slice(8, 16)),
    "derivation_matrix_i64": operator.itemgetter(slice(None, 8), slice(8, 16)),
    "triality_identity_holds": operator.itemgetter(slice(None, 8), slice(8, 16), slice(16, 24)),
    "triality_identity_holds_i64": operator.itemgetter(slice(None, 8), slice(8, 16), slice(16, 24)),
    "automorphism_from_triple_float": operator.itemgetter(slice(None, 24), 24),
    "derivation_basis": lambda _a: (),
    "derivation_basis_i64": lambda _a: (),
}
# These take one number.
SCALAR = {
    "hurwitz_count",
    "octonion_count",
    "hurwitz_for_each",
    "hurwitz_unit",
    "zero_divisor_work_len",
    "two_term_zero_divisor_count",
    "two_term_zero_divisor_planes",
}


def args_of(name: str, a: list) -> tuple:
    """Return the call arguments of one fixture row."""
    if name in SCALAR:
        return (a[0],)
    return LAYOUT.get(name, lambda row: (row,))(a)


def flatten(value: object) -> list:
    """Return the numbers of a result in one list (a flag is 0 or 1)."""
    if isinstance(value, (tuple, list)):
        return [x for item in value for x in flatten(item)]
    return [int(value) if isinstance(value, bool) else value]


FAILURES = (AlgebrasError, ValueError, ArithmeticError)


def runpy_run(code: str) -> None:
    """Run one page example as a module body, as a user would."""
    namespace = compile(code, "<page>", "exec")
    types.FunctionType(namespace, {})()


def bits(values: list) -> list:
    """Return values comparable bit for bit (floats by their 64 bits)."""
    return [struct.pack("<d", v) if isinstance(v, float) else v for v in values]


def outcome(function: Callable, arguments: tuple) -> tuple:
    """Return `("ok", bits)` or `("error", class name, status, name)` of one call."""
    try:
        return ("ok", bits(flatten(function(*arguments))))
    except FAILURES as error:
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
    assert not PENDING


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


def test_the_python_page_documents_every_new_function_with_two_examples() -> None:
    """Given the Python page, when read, then it lists each function and holds both examples."""
    page = (FIXTURE.parents[2] / "docs" / "python.md").read_text(encoding="utf-8")
    section = page.split("## Integral octonions, zero divisors and octonion symmetries\n", 1)[1]
    listed = set(re.findall(r"`([a-z_0-9]+)\(", section))
    assert set(ctypes_form.NAMES) <= listed
    blocks = re.findall(r"```python\n(.*?)```\n\n```text\n(.*?)```", section, re.DOTALL)
    assert len(blocks) == 2
    assert "hurwitz_div_rem_right" in blocks[0][0]
    assert "two_term_zero_divisor_count(5)" in blocks[1][0]
    for code, expected in blocks:
        shown = io.StringIO()
        with contextlib.redirect_stdout(shown):
            runpy_run(code)
        assert shown.getvalue() == expected
