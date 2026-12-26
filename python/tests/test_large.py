# Copyright (c) 2026 Kevin J. Rice
"""Tests for the large-dimension product functions (replay of tests/fixtures/large.tsv)."""

from __future__ import annotations

import importlib
from pathlib import Path
from typing import TYPE_CHECKING

import pytest

if TYPE_CHECKING:
    from types import ModuleType

alg = importlib.import_module("pyrmathalgebras")

FIXTURE = Path(__file__).resolve().parents[2] / "tests" / "fixtures" / "large.tsv"


def _parse_floats(field: str) -> list[float]:
    return [float(v) for v in field.split()]


def _assert_close(got: object, want: list[float], tol: float) -> None:
    vals = [float(v) for v in got]  # type: ignore[union-attr]
    assert len(vals) == len(want)
    for o, w in zip(vals, want, strict=True):
        assert abs(o - w) <= tol


def test_replay_large_fixture() -> None:
    """Replay every row of tests/fixtures/large.tsv for f64 and f32."""
    rows = 0
    for line in FIXTURE.read_text(encoding="utf-8").splitlines():
        if not line or line.startswith(("#", "function\t")):
            continue
        f = line.split("\t")
        fn = f[0]
        if fn == "large_work_len":
            assert alg.large_work_len(1 << int(f[1])) == int(f[6])
        else:
            g = [int(v) for v in f[3].split()]
            if fn == "large_fast_multiplication_count":
                assert alg.large_fast_multiplication_count(g) == int(f[6])
            elif fn == "large_multiplication_count":
                assert alg.large_multiplication_count(g) == int(f[6])
            elif fn == "norm_large":
                a = _parse_floats(f[4])
                want = float(f[6])
                assert abs(alg.norm_large(g, a) - want) <= 1e-9
                assert abs(alg.norm_large_f32(g, a) - want) <= 1e-3
            elif fn == "conj_large":
                a = _parse_floats(f[4])
                want = _parse_floats(f[6])
                _assert_close(alg.conj_large(g, a), want, 1e-9)
                _assert_close(alg.conj_large_f32(g, a), want, 1e-3)
            else:
                a = _parse_floats(f[4])
                b = _parse_floats(f[5])
                want = _parse_floats(f[6])
                f64_fn = getattr(alg, fn)
                f32_fn = getattr(alg, fn + "_f32")
                _assert_close(f64_fn(g, a, b), want, 1e-9)
                _assert_close(f32_fn(g, a, b), want, 1e-3)
        rows += 1
    assert rows == 162


def _numpy_or_none() -> ModuleType | None:
    try:
        return importlib.import_module("numpy")
    except ImportError:
        return None


def test_numpy_or_list_output() -> None:
    """Accept NumPy arrays and return NumPy arrays when NumPy is installed, else list."""
    g = [-1, -1, -1]
    a = [1.0, 2.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]
    b = [1.0, -2.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]
    np = _numpy_or_none()
    if np is None:
        out = alg.mul_large(g, a, b)
        assert isinstance(out, list)
    else:
        out = alg.mul_large(np.array(g, dtype=np.int8), np.array(a), np.array(b))
        assert isinstance(out, np.ndarray)
        assert out.dtype == np.float64
        out32 = alg.mul_large_f32(
            np.array(g, dtype=np.int8), np.array(a, dtype=np.float32), np.array(b, dtype=np.float32)
        )
        assert isinstance(out32, np.ndarray)
        assert out32.dtype == np.float32


def test_invalid_inputs() -> None:
    """Invalid gammas raise InvalidInputError."""
    with pytest.raises(alg.InvalidInputError):
        alg.mul_large([0], [1.0, 2.0], [3.0, 4.0])
    with pytest.raises(alg.InvalidInputError):
        alg.large_multiplication_count([])
