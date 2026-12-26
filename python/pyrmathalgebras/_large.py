# Copyright (c) 2026 Kevin J. Rice
"""Large-dimension Cayley-Dickson products, conjugate, norm and counts (N = 2..4096)."""

from __future__ import annotations

import ctypes as ct
from typing import TYPE_CHECKING

from ._exact import _run
from ._native import LIB

if TYPE_CHECKING:
    from collections.abc import Sequence

try:
    import numpy as np
except ImportError:  # optional dependency
    np = None

_KINDS = {
    "S": ct.POINTER(ct.c_int8),
    "D": ct.POINTER(ct.c_double),
    "F": ct.POINTER(ct.c_float),
    "Z": ct.c_size_t,
    "z": ct.POINTER(ct.c_size_t),
    "u": ct.POINTER(ct.c_uint64),
}
_PROTOTYPES = (
    "large_work_len Zz;"
    "mul_large SZDZDZDZDZ;"
    "mul_large_f32 SZFZFZFZFZ;"
    "mul_large_fast SZDZDZDZDZ;"
    "mul_large_fast_f32 SZFZFZFZFZ;"
    "mul_large_direct SZDZDZDZ;"
    "mul_large_direct_f32 SZFZFZFZ;"
    "conj_large SZDZDZ;"
    "conj_large_f32 SZFZFZ;"
    "norm_large SZDZD;"
    "norm_large_f32 SZFZF;"
    "large_fast_multiplication_count SZu;"
    "large_multiplication_count SZu"
)
for _row in _PROTOTYPES.split(";"):
    _name, _kinds = _row.split()
    _fn = getattr(LIB, "rm_algebras_" + _name)
    _fn.argtypes = [_KINDS[k] for k in _kinds] + [ct.c_void_p]
    _fn.restype = ct.c_int32

NAMES = (
    "large_work_len",
    "mul_large",
    "mul_large_f32",
    "mul_large_fast",
    "mul_large_fast_f32",
    "mul_large_direct",
    "mul_large_direct_f32",
    "conj_large",
    "conj_large_f32",
    "norm_large",
    "norm_large_f32",
    "large_fast_multiplication_count",
    "large_multiplication_count",
)


def _g_buf(gammas: Sequence[int]) -> tuple[ct.Array, int]:
    vals = [int(v) for v in gammas]
    n = len(vals)
    return ((ct.c_int8 * max(1, n))(*vals), n)


def _f64_buf(values: Sequence[float]) -> tuple[ct.Array, int]:
    vals = [float(v) for v in values]
    n = len(vals)
    return ((ct.c_double * max(1, n))(*vals), n)


def _f32_buf(values: Sequence[float]) -> tuple[ct.Array, int]:
    vals = [float(v) for v in values]
    n = len(vals)
    return ((ct.c_float * max(1, n))(*vals), n)


def _dim(gammas_len: int) -> int:
    return (1 << gammas_len) if 1 <= gammas_len <= 12 else 1


def _as_out(values: list[float], *, f32: bool = False) -> object:
    if np is not None:
        return np.array(values, dtype=np.float32 if f32 else np.float64)
    return values


def large_work_len(n: int) -> int:
    """Return the work-buffer length for `mul_large` at dimension `n` (0 if invalid)."""
    if n < 0:
        return 0
    out = ct.c_size_t()
    _run("large_work_len", ct.c_size_t(n), ct.byref(out))
    return int(out.value)


def _mul_f64(
    fn: str, gammas: Sequence[int], a: Sequence[float], b: Sequence[float], *, with_work: bool
) -> object:
    gb, gn = _g_buf(gammas)
    ab, an = _f64_buf(a)
    bb, bn = _f64_buf(b)
    n = _dim(gn)
    out = (ct.c_double * n)()
    if with_work:
        wlen = max(1, large_work_len(n))
        work = (ct.c_double * wlen)()
        _run(fn, gb, gn, ab, an, bb, bn, out, n, work, wlen)
    else:
        _run(fn, gb, gn, ab, an, bb, bn, out, n)
    return _as_out(list(out), f32=False)


def _mul_f32(
    fn: str, gammas: Sequence[int], a: Sequence[float], b: Sequence[float], *, with_work: bool
) -> object:
    gb, gn = _g_buf(gammas)
    ab, an = _f32_buf(a)
    bb, bn = _f32_buf(b)
    n = _dim(gn)
    out = (ct.c_float * n)()
    if with_work:
        wlen = max(1, large_work_len(n))
        work = (ct.c_float * wlen)()
        _run(fn, gb, gn, ab, an, bb, bn, out, n, work, wlen)
    else:
        _run(fn, gb, gn, ab, an, bb, bn, out, n)
    return _as_out(list(out), f32=True)


def mul_large(gammas: Sequence[int], a: Sequence[float], b: Sequence[float]) -> object:
    """Multiply two large-dimension elements (`float64`), using the fast method above N = 4."""
    return _mul_f64("mul_large", gammas, a, b, with_work=True)


def mul_large_f32(gammas: Sequence[int], a: Sequence[float], b: Sequence[float]) -> object:
    """Multiply two large-dimension elements (`float32`), using the fast method above N = 4."""
    return _mul_f32("mul_large_f32", gammas, a, b, with_work=True)


def mul_large_fast(gammas: Sequence[int], a: Sequence[float], b: Sequence[float]) -> object:
    """Multiply two large-dimension elements (`float64`) using the fast O(N log N) method."""
    return _mul_f64("mul_large_fast", gammas, a, b, with_work=True)


def mul_large_fast_f32(gammas: Sequence[int], a: Sequence[float], b: Sequence[float]) -> object:
    """Multiply two large-dimension elements (`float32`) using the fast O(N log N) method."""
    return _mul_f32("mul_large_fast_f32", gammas, a, b, with_work=True)


def mul_large_direct(gammas: Sequence[int], a: Sequence[float], b: Sequence[float]) -> object:
    """Multiply two large-dimension elements (`float64`) using the direct O(N^2) method."""
    return _mul_f64("mul_large_direct", gammas, a, b, with_work=False)


def mul_large_direct_f32(gammas: Sequence[int], a: Sequence[float], b: Sequence[float]) -> object:
    """Multiply two large-dimension elements (`float32`) using the direct O(N^2) method."""
    return _mul_f32("mul_large_direct_f32", gammas, a, b, with_work=False)


def conj_large(gammas: Sequence[int], a: Sequence[float]) -> object:
    """Conjugate of a large-dimension element (`float64`)."""
    gb, gn = _g_buf(gammas)
    ab, an = _f64_buf(a)
    n = _dim(gn)
    out = (ct.c_double * n)()
    _run("conj_large", gb, gn, ab, an, out, n)
    return _as_out(list(out), f32=False)


def conj_large_f32(gammas: Sequence[int], a: Sequence[float]) -> object:
    """Conjugate of a large-dimension element (`float32`)."""
    gb, gn = _g_buf(gammas)
    ab, an = _f32_buf(a)
    n = _dim(gn)
    out = (ct.c_float * n)()
    _run("conj_large_f32", gb, gn, ab, an, out, n)
    return _as_out(list(out), f32=True)


def norm_large(gammas: Sequence[int], a: Sequence[float]) -> float:
    """Norm of a large-dimension element (`float64`)."""
    gb, gn = _g_buf(gammas)
    ab, an = _f64_buf(a)
    out = ct.c_double()
    _run("norm_large", gb, gn, ab, an, ct.byref(out))
    return float(out.value)


def norm_large_f32(gammas: Sequence[int], a: Sequence[float]) -> float:
    """Norm of a large-dimension element (`float32`)."""
    gb, gn = _g_buf(gammas)
    ab, an = _f32_buf(a)
    out = ct.c_float()
    _run("norm_large_f32", gb, gn, ab, an, ct.byref(out))
    return float(out.value)


def large_fast_multiplication_count(gammas: Sequence[int]) -> int:
    """Scalar multiplication count of `mul_large_fast` for `gammas`."""
    gb, gn = _g_buf(gammas)
    out = ct.c_uint64()
    _run("large_fast_multiplication_count", gb, gn, ct.byref(out))
    return int(out.value)


def large_multiplication_count(gammas: Sequence[int]) -> int:
    """Scalar multiplication count of `mul_large` for `gammas`."""
    gb, gn = _g_buf(gammas)
    out = ct.c_uint64()
    _run("large_multiplication_count", gb, gn, ct.byref(out))
    return int(out.value)
