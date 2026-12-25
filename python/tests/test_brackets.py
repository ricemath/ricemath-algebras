# Copyright (c) 2026 Kevin J. Rice
"""Given the bracketing and interval-bound functions, when called, then results match known values."""

import pyrmathalgebras as algebra
import pytest

COMPLEX = [-1]
CATALAN = [1, 1, 2, 5, 14, 42, 132, 429]


def test_bracketing_words_and_counts() -> None:
    """Given n factors, when the words are built, then the counts are Catalan numbers."""
    assert [algebra.bracketing_count(n) for n in range(1, 9)] == CATALAN
    assert algebra.bracketing_length(4) == 7
    assert algebra.left_bracketing(3) == [0, 1, -1, 2, -1]
    assert algebra.right_bracketing(3) == [0, 1, 2, -1, -1]
    word, walked = algebra.right_bracketing(4), 1
    while (word := algebra.next_bracketing(word)) is not None:
        assert algebra.check_expression(word, 4) >= 1
        walked += 1
    assert walked == 5
    assert algebra.check_expression(algebra.balanced_bracketing(4), 4) == 3


def test_interval_functions_contain_exact_values() -> None:
    """Given point intervals, when evaluated, then the exact complex values are inside."""
    a = [(1.0, 1.0), (2.0, 2.0)]
    b = [(3.0, 3.0), (-4.0, -4.0)]

    def inside(got: list[tuple[float, float]], want: list[float]) -> bool:
        return all(lo <= w <= hi for (lo, hi), w in zip(got, want, strict=True))

    assert inside(algebra.conj_interval(COMPLEX, a), [1.0, -2.0])
    assert inside(algebra.evaluate_interval(COMPLEX, [0, 1, -1], [a, b]), [11.0, 2.0])
    assert inside(algebra.product_all_orders_interval(COMPLEX, [a, b]), [11.0, 2.0])
    assert inside(algebra.associator_interval(COMPLEX, a, b, a), [0.0, 0.0])


def test_invalid_inputs_raise_the_usual_errors() -> None:
    """Given a bad input, when a function is called, then the usual error is raised."""
    with pytest.raises(algebra.NoValueError):
        algebra.bracketing_count(0)
    with pytest.raises(algebra.InvalidInputError):
        algebra.left_bracketing(0)
    with pytest.raises(algebra.InvalidInputError):
        algebra.check_expression([0, 0, -7], 2)
    with pytest.raises(algebra.NoValueError):
        algebra.evaluate_interval(COMPLEX, [0, -6], [[(0.0, 0.0), (0.0, 0.0)]])
    with pytest.raises(algebra.InvalidInputError):
        algebra.evaluate_interval(COMPLEX, [0, 1, -1], [[(1.0, 1.0), (2.0, 2.0)]])
