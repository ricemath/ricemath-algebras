# Copyright (c) 2026 Kevin J. Rice
"""Rotations, products with uncertainty and octonion tables over the C library.

A rotation is a unit quaternion `(w, x, y, z)`. The optional argument `std_dev` holds the
covariances of the inputs: each is a row-by-row sequence (3x3 for vectors and rotations,
dim x dim for products), in the squared unit of its input. With `std_dev` a function returns
`(result, covariance)`; without it, the plain result.
"""

import ctypes as ct
from collections.abc import Sequence
from itertools import chain

from ._exact import _DBL, _DETAIL, _SIG, _Z, _run, _sig
from ._native import LIB

_I8 = ct.POINTER(ct.c_int8)
_PROTOTYPES = {
    "rotate": [_DBL, _DBL, _DBL, _DETAIL],
    "rotation_to_matrix": [_DBL, _DBL, _DETAIL],
    "from_axis_angle": [_DBL, ct.c_double, _DBL, _DETAIL],
    "angle_between": [_DBL, _DBL, _DBL, _DETAIL],
    "slerp": [_DBL, _DBL, ct.c_double, _DBL, _DETAIL],
    "rotation_from_matrix": [_DBL, _DBL, _DETAIL],
    "to_axis_angle": [_DBL, _DBL, _DBL, _DETAIL],
    "from_rotation_vector": [_DBL, _DBL, _DETAIL],
    "to_rotation_vector": [_DBL, _DBL, _DETAIL],
    "from_euler": [_DBL, ct.c_int32, _DBL, _DETAIL],
    "to_euler": [_DBL, ct.c_int32, _DBL, ct.POINTER(ct.c_int32), _DETAIL],
    "mean_rotation": [_DBL, _DBL, _Z, _DBL, _DETAIL],
    "rotate_u": [_DBL, _DBL, _DBL, _DBL, _DBL, _DBL, _DETAIL],
    "compose_u": [_DBL, _DBL, _DBL, _DBL, _DBL, _DBL, _DETAIL],
    "inverse_rotation_u": [_DBL, _DBL, _DBL, _DBL, _DETAIL],
    "mul_u": [_SIG, _Z, _DBL, _DBL, _DBL, _DBL, _DBL, _DBL, _DETAIL],
    "div_right_u": [_SIG, _Z, _DBL, _DBL, _DBL, _DBL, _DBL, _DBL, _DETAIL],
    "div_left_u": [_SIG, _Z, _DBL, _DBL, _DBL, _DBL, _DBL, _DBL, _DETAIL],
    "evaluate_u": [_SIG, _Z, ct.POINTER(ct.c_int32), _Z, _DBL, _DBL, _Z, _DBL, _DBL, _DETAIL],
    "octonion_table_product": [ct.c_int32, _Z, _Z, _I8, ct.POINTER(_Z), _DETAIL],
}
for _name, _args in _PROTOTYPES.items():
    _fn = getattr(LIB, "rm_algebras_" + _name)
    _fn.argtypes = _args
    _fn.restype = ct.c_int32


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


def _convert(
    name: str, values: Sequence[float], sizes: tuple[int, int], *middle: int
) -> tuple[float, ...]:
    """Call the conversion `name`: `values` has sizes[0] numbers, the result sizes[1]."""
    _need(values, sizes[0], "input")
    out = (ct.c_double * sizes[1])()
    _run(name, _arr(values), *middle, out)
    return tuple(out)


def rotation_to_matrix(q: Sequence[float]) -> tuple[float, ...]:
    """Row-by-row 3x3 matrix (9 numbers) of the rotation q."""
    return _convert("rotation_to_matrix", q, (4, 9))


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


EULER_ORDERS = ("xyz", "xzy", "yxz", "yzx", "zxy", "zyx", "xyx", "xzx", "yxy", "yzy", "zxz", "zyz")


def _order(order: str) -> int:
    try:
        return EULER_ORDERS.index(order)
    except ValueError:
        message = f"order must be one of {', '.join(EULER_ORDERS)}, got {order!r}"
        raise ValueError(message) from None


def rotation_from_matrix(matrix: Sequence[float]) -> tuple[float, ...]:
    """Return the unit quaternion of a row-by-row 3x3 rotation matrix (9 numbers)."""
    return _convert("rotation_from_matrix", matrix, (9, 4))


def to_axis_angle(q: Sequence[float]) -> tuple[tuple[float, ...], float]:
    """Return `(axis, angle)` of the unit quaternion q; the angle is in radians."""
    _need(q, 4, "q")
    axis, angle = (ct.c_double * 3)(), (ct.c_double * 1)()
    _run("to_axis_angle", _arr(q), axis, angle)
    return tuple(axis), angle[0]


def from_rotation_vector(vector: Sequence[float]) -> tuple[float, ...]:
    """Return the unit quaternion of a rotation vector (length = angle in radians)."""
    return _convert("from_rotation_vector", vector, (3, 4))


def to_rotation_vector(q: Sequence[float]) -> tuple[float, ...]:
    """Return the rotation vector (3 numbers) of the unit quaternion q."""
    return _convert("to_rotation_vector", q, (4, 3))


def from_euler(angles: Sequence[float], order: str = "xyz") -> tuple[float, ...]:
    """Return the unit quaternion of 3 Euler angles (radians) in the named order."""
    return _convert("from_euler", angles, (3, 4), _order(order))


def to_euler(q: Sequence[float], order: str = "xyz") -> tuple[tuple[float, ...], bool]:
    """Return `(angles, gimbal_lock)` of the unit quaternion q for the given order."""
    _need(q, 4, "q")
    angles, gimbal = (ct.c_double * 3)(), ct.c_int32()
    _run("to_euler", _arr(q), _order(order), angles, ct.byref(gimbal))
    return tuple(angles), bool(gimbal.value)


def mean_rotation(
    quaternions: Sequence[Sequence[float]], weights: Sequence[float]
) -> tuple[float, ...]:
    """Weighted mean of up to 64 rotations; one weight per quaternion."""
    for q in quaternions:
        _need(q, 4, "each quaternion")
    _need(weights, len(quaternions), "weights")
    out = (ct.c_double * 4)()
    flat = list(chain.from_iterable(quaternions))
    _run("mean_rotation", _arr(flat), _arr(weights), len(quaternions), out)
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


def _quotient_std_dev(
    function: str,
    sig: Sequence[int],
    a: Sequence[float],
    b: Sequence[float],
    std_dev: tuple | None,
) -> tuple:
    gammas, count = _sig(sig)
    dim = len(a)
    _need(b, dim, "b")
    out, cov = (ct.c_double * dim)(), (ct.c_double * (dim * dim))()
    ca, cb = _pair(std_dev)
    args = (gammas, count, _arr(a), _arr(_cov(ca, dim)), _arr(b), _arr(_cov(cb, dim)), out, cov)
    _run(function, *args)
    return (tuple(out), tuple(cov)) if std_dev is not None else tuple(out)


def div_right_std_dev(
    sig: Sequence[int], a: Sequence[float], b: Sequence[float], std_dev: tuple | None = None
) -> tuple:
    """Right quotient a inverse(b); std_dev is an optional pair of dim x dim covariances."""
    return _quotient_std_dev("div_right_u", sig, a, b, std_dev)


def div_left_std_dev(
    sig: Sequence[int], a: Sequence[float], b: Sequence[float], std_dev: tuple | None = None
) -> tuple:
    """Left quotient inverse(b) a; std_dev is an optional pair of dim x dim covariances."""
    return _quotient_std_dev("div_left_u", sig, a, b, std_dev)


def evaluate_std_dev(
    sig: Sequence[int],
    steps: Sequence[int],
    inputs: Sequence[Sequence[float]],
    std_dev: Sequence[Sequence[float] | None] | None = None,
) -> tuple:
    """Evaluate postfix steps (k >= 0 is input k; -1 Mul, -2 Add, -3 Sub, -4 Neg, -5 Conj, -6 Inv).

    std_dev is an optional list with one dim x dim covariance (or None) for each input.
    Return the value, and the covariance when std_dev is given.
    """
    gammas, count = _sig(sig)
    dim = 1 << len(sig)
    for x in inputs:
        _need(x, dim, "input")
    if std_dev is not None:
        if len(std_dev) != len(inputs):
            message = "std_dev list needs one entry for each input"
            raise ValueError(message)
    covs = [_cov(None if std_dev is None else std_dev[i], dim) for i in range(len(inputs))]
    flat = list(chain.from_iterable(inputs))
    flat_cov = list(chain.from_iterable(covs))
    codes = (ct.c_int32 * len(steps))(*steps)
    out, cov = (ct.c_double * dim)(), (ct.c_double * (dim * dim))()
    args = (gammas, count, codes, len(steps), _arr(flat), _arr(flat_cov), len(inputs), out, cov)
    _run("evaluate_u", *args)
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
    "rotation_from_matrix",
    "to_axis_angle",
    "from_rotation_vector",
    "to_rotation_vector",
    "from_euler",
    "to_euler",
    "mean_rotation",
    "compose",
    "inverse_rotation",
    "mul_std_dev",
    "div_right_std_dev",
    "div_left_std_dev",
    "evaluate_std_dev",
    "octonion_table_product",
)
