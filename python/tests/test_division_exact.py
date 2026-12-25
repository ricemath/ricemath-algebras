# Copyright (c) 2026 Kevin J. Rice
"""Given the exact division, determinant and uncertain quotient, when replayed, then results match."""

from fractions import Fraction
from pathlib import Path

import pyrmathalgebras as algebra
import pytest

FIXTURES = Path(__file__).resolve().parents[2] / "tests" / "fixtures"
ROWS = [
    line.split("\t")
    for line in (FIXTURES / "coefficients.tsv").read_text().splitlines()
    if not line.startswith("#")
][1:]
SEDENION = [
    line.split("\t")
    for line in (FIXTURES / "sedenion.tsv").read_text().splitlines()
    if not line.startswith("#")
][1:]


def _vec(text: str) -> list[Fraction]:
    return [Fraction(part.split(",")[0]) for part in text.split(";")]


def test_coefficient_rows_replay() -> None:
    """Given the fraction rows, when the exact inverse and quotients run, then results are equal."""
    functions = {
        "inverse_exact": lambda sig, a, b: algebra.inverse_exact(sig, b),
        "div_right_exact": algebra.div_right_exact,
        "div_left_exact": algebra.div_left_exact,
    }
    count = 0
    for row in ROWS:
        if row[1] != "0" or row[0] not in functions:
            continue
        sig = [] if row[2] == "-" else [int(g) for g in row[2].split(",")]
        a, b = _vec(row[3]), _vec(row[4])
        if row[5] == "NoValue":
            with pytest.raises(algebra.NoValueError):
                functions[row[0]](sig, a, b)
        else:
            assert functions[row[0]](sig, a, b) == _vec(row[5]), row
        count += 1
    assert count > 20


def test_sedenion_rows_replay() -> None:
    """Given the sedenion rows, when quartic and determinant run, then results are equal."""
    count = 0
    for row in SEDENION:
        if row[0] not in ("zero_divisor_quartic", "left_determinant"):
            continue
        v = [int(x) for x in row[3].split(";")]
        assert getattr(algebra, row[0])(v) == int(row[5]), row
        count += 1
    assert count > 10


def test_associator_and_bad_input() -> None:
    """Given a commutative algebra, when the associator runs, then it is zero; bad input raises."""
    assert algebra.associator_exact([-1], [1, 2], [3, 4], [5, 6]) == [0, 0]
    with pytest.raises(algebra.InvalidInputError):
        algebra.left_determinant([1, 2, 3])
    with pytest.raises(algebra.InvalidInputError):
        algebra.zero_divisor_quartic([1])
    with pytest.raises(algebra.NoValueError):
        algebra.inverse_exact([-1], [0, 0])


def test_uncertain_quotients_and_expression() -> None:
    """Given zero covariance, when quotients run, then covariance is zero; x*x has variance 4."""
    sig, a, b = [-1, -1], [1.0, 2.0, 3.0, 4.0], [0.5, -1.0, 2.0, 0.25]
    zero = [0.0] * 16
    for function in (algebra.div_right_std_dev, algebra.div_left_std_dev):
        value, cov = function(sig, a, b, (zero, zero))
        assert all(c == 0.0 for c in cov)
        assert value == function(sig, a, b)
    value, cov = algebra.evaluate_std_dev([], [0, 0, -1], [[2.0]], [[0.25]])
    assert value == (4.0,)
    assert cov[0] == pytest.approx(4.0)
    with pytest.raises(algebra.InvalidInputError):
        algebra.evaluate_std_dev([], [-1], [[2.0]])
    with pytest.raises(ValueError, match="needs"):
        algebra.div_right_std_dev(sig, a, [1.0])
