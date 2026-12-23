# Copyright (c) 2026 Kevin J. Rice
"""Rotations, products with uncertainty and octonion tables over the C library.

A rotation is a unit quaternion `(w, x, y, z)`. The optional argument `std_dev` holds the
covariances of the inputs: each is a row-by-row sequence (3x3 for vectors and rotations,
dim x dim for products), in the squared unit of its input. With `std_dev` a function returns
`(result, covariance)`; without it, the plain result.
"""

import ctypes as ct
from collections.abc import Sequence

from ._exact import _DBL, _DETAIL, _SIG, _Z, _run, _sig
from ._native import LIB

_I8 = ct.POINTER(ct.c_int8)
_PROTOTYPES = {
    "rotate": [_DBL, _DBL, _DBL, _DETAIL],
    "rotation_to_matrix": [_DBL, _DBL, _DETAIL],
    "from_axis_angle": [_DBL, ct.c_double, _DBL, _DETAIL],
    "angle_between": [_DBL, _DBL, _DBL, _DETAIL],
    "slerp": [_DBL, _DBL, ct.c_double, _DBL, _DETAIL],
    "rotate_u": [_DBL, _DBL, _DBL, _DBL, _DBL, _DBL, _DETAIL],
    "compose_u": [_DBL, _DBL, _DBL, _DBL, _DBL, _DBL, _DETAIL],
    "inverse_rotation_u": [_DBL, _DBL, _DBL, _DBL, _DETAIL],
    "mul_u": [_SIG, _Z, _DBL, _DBL, _DBL, _DBL, _DBL, _DBL, _DETAIL],
    "octonion_table_product": [ct.c_int32, _Z, _Z, _I8, ct.POINTER(_Z), _DETAIL],
}
for _name, _args in _PROTOTYPES.items():
    _fn = getattr(LIB, "rm_algebras_" + _name)
    setattr(_fn, "argtypes", _args)
    setattr(_fn, "restype", ct.c_int32)


def _arr(values: Sequence[float]) -> ct.Array:
    return (ct.c_double * len(values))(*values)


def _need(values: Sequence[float], count: int, what: str) -> None:
    if len(values) != count:
        message = f"{what} needs {count} numbers, got {len(values)}"
        raise ValueError(message)


def _cov(std_dev: Sequence[float] | None, dim: int) -> Sequence[float]:
    if std_dev is None:
        return [0.0] * (dim * dim)
    _need(std_dev, dim * dim, "std_dev entry")
    return std_dev


def _pair(std_dev: tuple | None) -> tuple:
    return std_dev if std_dev is not None else (None, None)


def rotate(q: Sequence[float], v: Sequence[float], std_dev: tuple | None = None) -> tuple:
    """Rotate the 3-vector v by the unit quaternion q; std_dev is None or a pair.

    std_dev is an optional pair (cov_q, cov_v) of 3x3 covariances; the result is then
    `(vector, 3x3 covariance)`.
    """
    _need(q, 4, "q")
    _need(v, 3, "v")
    out, cov = (ct.c_double * 3)(), (ct.c_double * 9)()
    if std_dev is None:
        _run("rotate", _arr(q), _arr(v), out)
        return tuple(out)
    cq, cv = std_dev
    _run("rotate_u", _arr(q), _arr(_cov(cq, 3)), _arr(v), _arr(_cov(cv, 3)), out, cov)
    return tuple(out), tuple(cov)


def rotation_to_matrix(q: Sequence[float]) -> tuple[float, ...]:
    """Row-by-row 3x3 matrix (9 numbers) of the rotation q."""
    _need(q, 4, "q")
    out = (ct.c_double * 9)()
    _run("rotation_to_matrix", _arr(q), out)
    return tuple(out)


def from_axis_angle(axis: Sequence[float], angle: float) -> tuple[float, ...]:
    """Return the unit quaternion of a rotation by angle (radians) about axis."""
    _need(axis, 3, "axis")
    out = (ct.c_double * 4)()
    _run("from_axis_angle", _arr(axis), angle, out)
    return tuple(out)


def angle_between(a: Sequence[float], b: Sequence[float]) -> float:
    """Angle in radians between two rotations."""
    _need(a, 4, "a")
    _need(b, 4, "b")
    out = (ct.c_double * 1)()
    _run("angle_between", _arr(a), _arr(b), out)
    return out[0]


def slerp(a: Sequence[float], b: Sequence[float], t: float) -> tuple[float, ...]:
    """Spherical interpolation between rotations a and b at t."""
    _need(a, 4, "a")
    _need(b, 4, "b")
    out = (ct.c_double * 4)()
    _run("slerp", _arr(a), _arr(b), t, out)
    return tuple(out)


def compose(a: Sequence[float], b: Sequence[float], std_dev: tuple | None = None) -> tuple:
    """Compose rotations a and b; std_dev is an optional pair of 3x3 covariances."""
    _need(a, 4, "a")
    _need(b, 4, "b")
    out, cov = (ct.c_double * 4)(), (ct.c_double * 9)()
    ca, cb = _pair(std_dev)
    _run("compose_u", _arr(a), _arr(_cov(ca, 3)), _arr(b), _arr(_cov(cb, 3)), out, cov)
    return (tuple(out), tuple(cov)) if std_dev is not None else tuple(out)


def inverse_rotation(q: Sequence[float], std_dev: Sequence[float] | None = None) -> tuple:
    """Inverse of the rotation q; std_dev is an optional 3x3 covariance."""
    _need(q, 4, "q")
    out, cov = (ct.c_double * 4)(), (ct.c_double * 9)()
    _run("inverse_rotation_u", _arr(q), _arr(_cov(std_dev, 3)), out, cov)
    return (tuple(out), tuple(cov)) if std_dev is not None else tuple(out)


def mul_std_dev(
    sig: Sequence[int], a: Sequence[float], b: Sequence[float], std_dev: tuple | None = None
) -> tuple:
    """Product in the algebra sig; std_dev is an optional pair of dim x dim covariances."""
    gammas, count = _sig(sig)
    dim = len(a)
    _need(b, dim, "b")
    out, cov = (ct.c_double * dim)(), (ct.c_double * (dim * dim))()
    ca, cb = _pair(std_dev)
    _run(
        "mul_u",
        gammas,
        count,
        _arr(a),
        _arr(_cov(ca, dim)),
        _arr(b),
        _arr(_cov(cb, dim)),
        out,
        cov,
    )
    return (tuple(out), tuple(cov)) if std_dev is not None else tuple(out)


def octonion_table_product(table: int, i: int, j: int) -> tuple[int, int]:
    """Sign and index of e_i e_j in the table 0 (doubling) or 1 (cycling); i, j in 0..7."""
    sign, index = ct.c_int8(), _Z()
    _run("octonion_table_product", table, i, j, ct.byref(sign), ct.byref(index))
    return sign.value, index.value


NAMES = (
    "rotate",
    "rotation_to_matrix",
    "from_axis_angle",
    "angle_between",
    "slerp",
    "compose",
    "inverse_rotation",
    "mul_std_dev",
    "octonion_table_product",
)
