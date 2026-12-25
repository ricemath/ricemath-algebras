# Copyright (c) 2026 Kevin J. Rice
"""Given integral elements, zero divisors and symmetries, when called, then results are exact."""

import sys
from pathlib import Path

import pyrmathalgebras as algebra
import pytest

ROOT = Path(__file__).resolve().parents[2]
A = [6, 2, 0, 0, 0, 0, 0, 0]
B = [4, 2, 0, 0, 0, 0, 0, 0]
STD5 = [-1] * 5
FLOAT_BOUND = 64 * sys.float_info.epsilon


def test_octonion_division_with_remainder_is_exact_and_smaller() -> None:
    """Given a and b of the maximal order, when divided, then a = q b + r and 2 N(r) <= N(b)."""
    q, r = algebra.octonion_div_rem_right(1, A, B)
    product = algebra.integral_octonion_mul(1, q, B)
    assert [p + s for p, s in zip(product, r, strict=True)] == A
    assert 2 * algebra.octonion_norm(1, r) <= algebra.octonion_norm(1, B)
    q, r = algebra.octonion_div_rem_left(1, A, B)
    product = algebra.integral_octonion_mul(1, B, q)
    assert [p + s for p, s in zip(product, r, strict=True)] == A


def test_hurwitz_functions() -> None:
    """Given Hurwitz quaternions, when used, then flags, norms, counts and units agree."""
    h = [1, 1, 1, 1]
    assert algebra.is_hurwitz(h)
    assert not algebra.is_hurwitz([1, 0, 0, 0])
    assert algebra.hurwitz_norm(h) == 1
    assert algebra.hurwitz_count(1) == 24 == len(algebra.hurwitz_for_each(1))
    assert algebra.hurwitz_unit(0) in algebra.hurwitz_for_each(1)
    q, r = algebra.hurwitz_div_rem_right(h, [2, 0, 0, 0])
    assert len(q) == len(r) == 4
    assert algebra.hurwitz_mul(h, [4, 0, 0, 0]) == (2, 2, 2, 2)
    assert algebra.hurwitz_nearest([1.9, 0.1, 0.0, 0.0]) == (4, 0, 0, 0)
    assert algebra.hurwitz_nearest_exact([2, 0, 0, 0]) == (4, 0, 0, 0)
    assert len(algebra.hurwitz_div_rem_left(h, [2, 0, 0, 0])) == 2


def test_octonion_counts_units_nearest() -> None:
    """Given the maximal order, when counted, then the units match the count of norm 1."""
    assert algebra.is_integral_octonion(1, B)
    assert algebra.octonion_count(1) == len(algebra.octonion_for_each(1, 1)) == 240
    assert algebra.octonion_unit(1, 0) in algebra.octonion_for_each(1, 1)
    assert algebra.octonion_nearest(1, [float(x) / 2 for x in B]) == tuple(B)
    assert algebra.octonion_nearest_exact(1, [x // 2 for x in B]) == tuple(B)


def test_zero_divisors_of_dimension_32() -> None:
    """Given e1 + e10 of dimension 32, when tested, then it is a zero divisor with annihilator."""
    v = [0] * 32
    v[1] = v[10] = 1
    assert algebra.zero_divisor_work_len(5) == 1024
    assert algebra.is_zero_divisor_in(STD5, v)
    assert algebra.is_zero_divisor_float_in(STD5, [float(x) for x in v]) == 1
    basis = algebra.annihilator_in(STD5, v)
    assert basis
    assert all(len(w) == 32 for w in basis)
    assert algebra.annihilator_float_in(STD5, [float(x) for x in v])
    one = [1] + [0] * 31
    assert not algebra.is_zero_divisor_in(STD5, one)
    with pytest.raises(ValueError, match="side"):
        algebra.is_zero_divisor_in(STD5, v, "up")


def test_two_term_zero_divisors_and_octonion_pairs() -> None:
    """Given 4 levels, when counted, then the planes agree with the count."""
    elements, planes = algebra.two_term_zero_divisor_count(4)
    assert elements > 0
    assert len(algebra.two_term_zero_divisor_planes(4)) == planes
    a, b = [1.0, 0, 0, 0, 0, 0, 0], [0, 1.0, 0, 0, 0, 0, 0]
    z = algebra.zero_divisor_from_octonions(a, b)
    assert len(z) == 16
    assert algebra.is_zero_divisor_float_in([-1] * 4, list(z)) == 1


def test_annihilator_angles_replay_fixture() -> None:
    """Given the fixture rows, when replayed, then each angle is within 64 eps of the oracle."""
    text = (ROOT / "tests/fixtures/annihilator_angles.tsv").read_text()
    rows = [r.split("\t") for r in text.splitlines() if r[:1] != "#" and not r.startswith("case")]
    assert len(rows) == 1000
    for _, v, u, want in rows:
        got = algebra.annihilator_angles(
            [float(x) for x in v.split(";")], [float(x) for x in u.split(";")]
        )
        for g, w in zip(got, want.split(";"), strict=True):
            assert abs(g - float(w)) < FLOAT_BOUND


def test_symmetries_float_and_exact_agree() -> None:
    """Given the basis derivations, when tested, then both forms say derivation."""
    basis = algebra.derivation_basis()
    ibasis = algebra.derivation_basis_i64()
    assert len(basis) == len(ibasis) == 896
    first = basis[:64]
    assert algebra.is_derivation(first)
    assert algebra.is_derivation_i64(ibasis[:64])
    assert algebra.derivation_defect(first) < 1e-12
    e1, e2 = [0, 1, 0, 0, 0, 0, 0, 0], [0, 0, 1, 0, 0, 0, 0, 0]
    matrix = algebra.derivation_matrix_i64(e1, e2)
    assert algebra.is_derivation_i64(matrix)
    exp, defect = algebra.exp_derivation([float(x) for x in matrix])
    assert defect < 1e-9
    assert algebra.automorphism_defect(exp) < 1e-9
    one = [1, 0, 0, 0, 0, 0, 0, 0]
    assert len(algebra.triality_matrices_i64(one)) == 192
    assert algebra.triality_identity_holds_i64(one, e1, e2)
    assert len(algebra.triality_matrices(one)) == 192
    assert algebra.triality_identity_holds(one, e1, e2)
    triple = [*e1, *e2, 0, 0, 0, 0, 1, 0, 0, 0]
    assert algebra.is_automorphism(algebra.automorphism_from_triple_float(triple, 1e-9))
    assert len(algebra.derivation_matrix([0.0, 1, 0, 0, 0, 0, 0, 0], [float(x) for x in e2])) == 64
    assert algebra.is_automorphism_i64([int(i == j) for i in range(8) for j in range(8)])
    assert algebra.is_automorphism_i64(algebra.automorphism_from_triple_i64(triple))
    assert algebra.is_automorphism(algebra.automorphism_from_triple([float(x) for x in triple]))


def test_errors_and_lengths() -> None:
    """Given bad inputs, when called, then the package errors or ValueError are raised."""
    with pytest.raises(ValueError, match="needs 4"):
        algebra.hurwitz_norm([1, 2])
    with pytest.raises(OverflowError):
        algebra.hurwitz_norm([1 << 70, 0, 0, 0])
    with pytest.raises(algebra.AlgebrasError):
        algebra.octonion_unit(1, 10_000)
    with pytest.raises(algebra.AlgebrasError):
        algebra.two_term_zero_divisor_count(7)
