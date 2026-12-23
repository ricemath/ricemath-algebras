# Copyright (c) 2026 Kevin J. Rice
"""Given rotations, std_dev products and octonion tables, when called, then results are known."""

import math

import pyrmathalgebras as algebra
import pytest

IDENTITY = [1.0, 0.0, 0.0, 0.0]
ZERO3 = [0.0] * 9
ZERO4 = [0.0] * 16


def test_rotation_about_z_turns_x_to_y() -> None:
    """Given a quarter turn about z, when x is rotated, then the result is y."""
    q = algebra.from_axis_angle([0.0, 0.0, 1.0], math.pi / 2)
    out = algebra.rotate(q, [1.0, 0.0, 0.0])
    assert out == pytest.approx([0.0, 1.0, 0.0], abs=1e-12)
    matrix = algebra.rotation_to_matrix(q)
    assert matrix[0] == pytest.approx(0.0, abs=1e-12)
    assert matrix[3] == pytest.approx(1.0)


def test_rotation_with_std_dev_and_zero_input_covariance() -> None:
    """Given zero input covariances, when std_dev is given, then the covariance is zero."""
    vector, cov = algebra.rotate(IDENTITY, [1.0, 2.0, 3.0], std_dev=(ZERO3, ZERO3))
    assert vector == pytest.approx([1.0, 2.0, 3.0])
    assert all(abs(c) < 1e-15 for c in cov)
    composed, cov4 = algebra.compose(IDENTITY, IDENTITY, std_dev=(ZERO4, ZERO4))
    assert composed == pytest.approx(IDENTITY)
    assert len(cov4) == 16
    assert algebra.inverse_rotation(IDENTITY) == pytest.approx(IDENTITY)


def test_angle_and_slerp() -> None:
    """Given identity and a half turn, when interpolated at 1/2, then the angle halves."""
    half = algebra.from_axis_angle([0.0, 0.0, 1.0], math.pi)
    assert algebra.angle_between(IDENTITY, half) == pytest.approx(math.pi)
    mid = algebra.slerp(IDENTITY, half, 0.5)
    assert algebra.angle_between(IDENTITY, mid) == pytest.approx(math.pi / 2)


def test_mul_std_dev_matches_quaternion_product() -> None:
    """Given quaternions i and j, when multiplied with std_dev, then the product is k."""
    i, j = [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0]
    plain = algebra.mul_std_dev([-1, -1], i, j)
    assert plain == (0.0, 0.0, 0.0, 1.0)
    out, cov = algebra.mul_std_dev([-1, -1], i, j, std_dev=(ZERO4, ZERO4))
    assert out == plain
    assert len(cov) == 16


def test_octonion_table_product_and_errors() -> None:
    """Given the tables, when e1 e1 is read, then it is -1; a bad input is an error."""
    for table in (0, 1):
        assert algebra.octonion_table_product(table, 1, 1) == (-1, 0)
        assert algebra.octonion_table_product(table, 0, 5) == (1, 5)
    with pytest.raises(algebra.InvalidInputError):
        algebra.octonion_table_product(0, 8, 0)
    with pytest.raises(ValueError, match="std_dev"):
        algebra.compose(IDENTITY, IDENTITY, std_dev=([0.0], ZERO4))
