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
    _fn.argtypes = [_KINDS[k] for k in _kinds] + [ct.c_void_p]  # vulture: ignore
    _fn.restype = ct.c_int32  # vulture: ignore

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
    vals = list(gammas)
    return ((ct.c_int8 * max(1, len(vals)))(*vals), len(vals))


def _buf(ctype: type, values: Sequence[float]) -> tuple[ct.Array, int]:
    vals = list(values)
    return ((ctype * max(1, len(vals)))(*vals), len(vals))


def _dim(gammas_len: int) -> int:
    return (1 << gammas_len) if 1 <= gammas_len <= 12 else 1


def large_work_len(n: int) -> int:
    """Return the work-buffer length for `mul_large` at dimension `n` (0 if invalid)."""
    if n < 0:
        return 0
    out = ct.c_size_t()
    _run("large_work_len", ct.c_size_t(n), ct.byref(out))
    return int(out.value)


def _make_mul(fn: str, ctype: type, *, with_work: bool) -> object:
    def mul(gammas: Sequence[int], a: Sequence[float], b: Sequence[float]) -> object:
        gb, gn = _g_buf(gammas)
        ab, an = _buf(ctype, a)
        bb, bn = _buf(ctype, b)
        n = _dim(gn)
        out = (ctype * n)()
        if with_work:
            wlen = max(1, large_work_len(n))
            _run(fn, gb, gn, ab, an, bb, bn, out, n, (ctype * wlen)(), wlen)
        else:
            _run(fn, gb, gn, ab, an, bb, bn, out, n)
        if np is not None:
            return np.array(list(out), dtype=np.float32 if ctype is ct.c_float else np.float64)
        return list(out)

    mul.__name__ = fn
    mul.__doc__ = f"Multiply two large-dimension elements with `{fn}`."
    return mul


def _make_conj(fn: str, ctype: type) -> object:
    def conj(gammas: Sequence[int], a: Sequence[float]) -> object:
        gb, gn = _g_buf(gammas)
        ab, an = _buf(ctype, a)
        n = _dim(gn)
        out = (ctype * n)()
        _run(fn, gb, gn, ab, an, out, n)
        if np is not None:
            return np.array(list(out), dtype=np.float32 if ctype is ct.c_float else np.float64)
        return list(out)

    conj.__name__ = fn
    conj.__doc__ = f"Conjugate of a large-dimension element with `{fn}`."
    return conj


def _make_norm(fn: str, ctype: type) -> object:
    def norm(gammas: Sequence[int], a: Sequence[float]) -> float:
        gb, gn = _g_buf(gammas)
        ab, an = _buf(ctype, a)
        out = ctype()
        _run(fn, gb, gn, ab, an, ct.byref(out))
        return float(out.value)

    norm.__name__ = fn
    norm.__doc__ = f"Norm of a large-dimension element with `{fn}`."
    return norm


def _make_count(fn: str) -> object:
    def count(gammas: Sequence[int]) -> int:
        gb, gn = _g_buf(gammas)
        out = ct.c_uint64()
        _run(fn, gb, gn, ct.byref(out))
        return int(out.value)

    count.__name__ = fn
    count.__doc__ = f"Scalar multiplication count: `{fn}`."
    return count


for _name in NAMES[1:]:
    _ctype = ct.c_float if _name.endswith("_f32") else ct.c_double
    if _name.endswith("count"):
        globals()[_name] = _make_count(_name)
    elif _name.startswith("mul_"):
        globals()[_name] = _make_mul(_name, _ctype, with_work="direct" not in _name)
    elif _name.startswith("conj_"):
        globals()[_name] = _make_conj(_name, _ctype)
    else:
        globals()[_name] = _make_norm(_name, _ctype)
