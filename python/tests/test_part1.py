"""Contract tests for the first Python binding group."""

import ricemath_algebras as algebra


def test_package() -> None:
    """Given the package, importing exposes the scoped functions."""
    assert callable(algebra.mul)
