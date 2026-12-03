#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given the part-2 surface, when imported, then every binding exists."""

from unittest import TestCase

import pytest
import ricemath_algebras as algebra

verify = TestCase().assertTrue
NAMES = [
    "exp",
    "ln",
    "powf",
    "sin",
    "cos",
    "sinh",
    "cosh",
    "left_mul_matrix",
    "right_mul_matrix",
    "cross7",
    "two_term_zero_divisors",
    "is_zero_divisor_pair",
    "is_commutative",
    "is_associative",
    "is_alternative",
    "is_flexible",
    "is_composition",
    "split_polar",
    "split_from_polar",
    "to_null_basis",
    "from_null_basis",
    "split_sqrt",
    "split_sin",
    "split_cos",
    "split_quaternion_to_matrix",
    "split_quaternion_from_matrix",
    "split_quaternion_kind",
]


@pytest.mark.parametrize("name", NAMES)
def test_surface(name: str) -> None:
    """Given a part-2 function name, then the package exposes a callable."""
    verify(callable(getattr(algebra, name)))
