# Copyright (c) 2026 Kevin J. Rice
"""Given the exact, interval and fast functions, when called, then results match known values."""

from fractions import Fraction
from pathlib import Path

import pyrmathalgebras as algebra
import pytest

QUATERNION = [-1, -1]


def test_ratio_new_and_inverse_are_exact() -> None:
    """Given 6/-4, when normalized and inverted, then the fractions are exact."""
    assert algebra.ratio_new(6, -4) == Fraction(-3, 2)
    assert algebra.ratio_inverse(Fraction(-3, 2)) == Fraction(-2, 3)
    with pytest.raises(algebra.NoValueError):
        algebra.ratio_inverse(0)
    with pytest.raises(algebra.InvalidInputError):
        algebra.ratio_new(1, 0)


def test_exact_quaternion_inverse_by_product() -> None:
    """Given a quaternion q, when multiplied by conj(q)/norm, then the result is one."""
    q = [Fraction(1, 3), 2, Fraction(-1, 5), 1]
    norm = algebra.exact_norm(QUATERNION, q)
    assert norm == sum(Fraction(c) ** 2 for c in q)
    inverse = [c / norm for c in algebra.exact_conj(QUATERNION, q)]
    assert algebra.exact_mul(QUATERNION, q, inverse) == [1, 0, 0, 0]


def test_big_fractions() -> None:
    """Given texts beyond 128 bits, when divided, then the quotient is exact."""
    big = "1" + "0" * 60
    assert algebra.big_ratio_normalize("4/6") == Fraction(2, 3)
    assert algebra.big_ratio_quotient(big, big + "/3") == 3
    with pytest.raises(algebra.NoValueError):
        algebra.big_ratio_quotient("1", "0")


def test_interval_bounds_contain_the_exact_value() -> None:
    """Given point intervals widened, when multiplied, then the exact product is inside."""
    a, b = [1.0, 2.0, 0.5, -1.0], [0.25, 1.0, 1.5, 2.0]
    ia = [(x - 0.01, x + 0.01) for x in a]
    ib = [(x - 0.01, x + 0.01) for x in b]
    exact = algebra.exact_mul(QUATERNION, [Fraction(x) for x in a], [Fraction(x) for x in b])
    for (lo, hi), value in zip(algebra.interval_mul(QUATERNION, ia, ib), exact, strict=True):
        assert lo <= value <= hi
    lo, hi = algebra.interval_norm(QUATERNION, ia)
    assert lo <= algebra.exact_norm(QUATERNION, [Fraction(x) for x in a]) <= hi
    with pytest.raises(algebra.NoValueError):
        algebra.interval_inverse(QUATERNION, [(-1.0, 1.0)] * 4)


def test_fast_products_agree_with_generic_mul() -> None:
    """Given small-integer inputs, when multiplied, then fast products equal the generic one."""
    a, b = [1.0, 2.0, 3.0, 4.0], [0.5, -1.0, 2.0, 0.25]
    fa, fb = [Fraction(x) for x in a], [Fraction(x) for x in b]
    assert algebra.quaternion_mul(a, b) == tuple(
        float(v) for v in algebra.exact_mul(QUATERNION, fa, fb)
    )
    a8, b8 = [float(i) for i in range(8)], [float(8 - i) for i in range(8)]
    out = [0.0] * 8
    algebra.mul([-1, -1, -1], a8, b8, out)
    assert algebra.octonion_mul(a8, b8) == tuple(out)
    assert len(algebra.split_octonion_mul(a8, b8)) == 8


def _integral_rows(name: str) -> list[tuple[list[str], str]]:
    """Read the rows of one function from the integral fixture, in place."""
    root = Path(__file__).resolve().parents[2]
    rows = []
    for line in (root / "tests/fixtures/integral.tsv").read_text().splitlines():
        parts = line.split("\t")
        if len(parts) == 4 and parts[1] == name:
            rows.append((parts[2].split("|"), parts[3]))
    return rows


def _ints(text: str) -> list[int]:
    return [int(v) for v in text.split(";")]


@pytest.mark.parametrize("side", ["right", "left"])
@pytest.mark.parametrize("kind", ["hurwitz", "octonion"])
def test_div_rem_replays_the_fixture(kind: str, side: str) -> None:
    """Given integral fixture rows, when divided with remainder, then q and r are equal."""
    name = f"{kind}_div_rem_{side}"
    function = getattr(algebra, name)
    rows = _integral_rows(name)
    assert rows
    for args, result in rows:
        order = [int(args[0])] if kind == "octonion" else []
        got = function(*order, _ints(args[1]), _ints(args[2]))
        quotient, remainder = result.split("|")
        assert got == (_ints(quotient), _ints(remainder)), (name, args)


@pytest.mark.parametrize("kind", ["hurwitz", "octonion"])
def test_div_rem_by_zero_is_an_error(kind: str) -> None:
    """Given a zero divisor, when dividing with remainder, then an error is raised."""
    size = 4 if kind == "hurwitz" else 8
    order = [1] if kind == "octonion" else []
    one = [2] + [0] * (size - 1)
    for side in ("right", "left"):
        with pytest.raises(algebra.InvalidInputError):
            getattr(algebra, f"{kind}_div_rem_{side}")(*order, one, [0] * size)


def test_nearest_exact_rounds_to_an_integral_point() -> None:
    """Given exact points, when rounded, then the nearest integral point is returned."""
    half = Fraction(1, 2)
    assert algebra.hurwitz_nearest_exact([half] * 4) == [1, 1, 1, 1]
    assert algebra.octonion_nearest_exact(1, [0] * 8) == [0] * 8
    with pytest.raises(algebra.InvalidInputError):
        algebra.hurwitz_nearest_exact([half] * 3)
    with pytest.raises(algebra.InvalidInputError):
        algebra.octonion_nearest_exact(9, [0] * 8)
