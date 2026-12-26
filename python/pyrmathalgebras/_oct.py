# Copyright (c) 2026 Kevin J. Rice
"""Integral octonions, zero divisors to dimension 64 and octonion symmetries over the C library.

An integral element is a sequence of 4 (Hurwitz quaternion) or 8 (octonion) integers in doubled
coordinates: the element is `x / 2`. Norms and counts are integers with no unit. `order` is 1 to 7.
A matrix of 8 by 8 is a sequence of 64 numbers, row by row. Angles are in radians. Results are
tuples of numbers. A C failure raises the same errors as the other functions.
"""

import ctypes as ct
from collections.abc import Sequence
from fractions import Fraction

from ._exact import _length, _run, _sig
from ._native import LIB

_CALLBACK = ct.CFUNCTYPE(None, ct.POINTER(ct.c_int64), ct.c_void_p)
_KINDS = {
    "I": ct.POINTER(ct.c_int64),
    "D": ct.POINTER(ct.c_double),
    "S": ct.POINTER(ct.c_int8),
    "B": ct.POINTER(ct.c_uint8),
    "Z": ct.c_size_t,
    "z": ct.POINTER(ct.c_size_t),
    "U": ct.c_uint64,
    "u": ct.POINTER(ct.c_uint64),
    "i": ct.c_int32,
    "j": ct.POINTER(ct.c_int32),
    "d": ct.c_double,
    "C": _CALLBACK,
    "V": ct.c_void_p,
}
_PROTOTYPES = """\
is_hurwitz Ij;is_integral_octonion ZIj;hurwitz_mul III;hurwitz_norm II;integral_octonion_mul ZIII
octonion_norm ZII;hurwitz_count Uu;octonion_count Uu;hurwitz_for_each UCV;octonion_for_each ZUCV
hurwitz_unit ZI;octonion_unit ZZI;hurwitz_nearest DI;hurwitz_nearest_exact III;octonion_nearest ZDI
octonion_nearest_exact ZIII;hurwitz_div_rem_right IIII;hurwitz_div_rem_left IIII
octonion_div_rem_right ZIIII;octonion_div_rem_left ZIIII;zero_divisor_work_len Zz
is_zero_divisor_in SZiIZIZj;is_zero_divisor_float_in SZiDZDZj;annihilator_in SZiIZIZIZz
annihilator_float_in SZiDZDZDZz;two_term_zero_divisor_count Zzz;two_term_zero_divisor_planes ZBZz
annihilator_angles DZDZDZ;zero_divisor_from_octonions DZDZDZ;derivation_matrix DDD
derivation_matrix_i64 III;is_derivation Dj;is_derivation_i64 Ij;is_automorphism Dj
is_automorphism_i64 Ij;derivation_basis D;derivation_basis_i64 I;automorphism_from_triple DD
automorphism_from_triple_i64 II;triality_matrices DD;triality_matrices_i64 II
triality_identity_holds DDDj;triality_identity_holds_i64 IIIj;derivation_defect DD
automorphism_defect DD;automorphism_from_triple_float DdD;exp_derivation DDD"""
for _row in _PROTOTYPES.replace("\n", ";").split(";"):
    _name, _kinds = _row.split()
    _fn = getattr(LIB, "rm_algebras_" + _name)
    _fn.argtypes = [_KINDS[k] for k in _kinds] + [ct.c_void_p]
    _fn.restype = ct.c_int32


def _need(values: Sequence, count: int, what: str) -> None:
    if len(values) != count:
        message = f"{what} needs {count} numbers, got {len(values)}"
        raise ValueError(message)


def _ints(values: Sequence[int], count: int, what: str) -> ct.Array:
    _need(values, count, what)
    return (ct.c_int64 * count)(*values)


def _floats(values: Sequence[float], count: int, what: str) -> ct.Array:
    _need(values, count, what)
    return (ct.c_double * count)(*values)


def _call(function: str, *args: object) -> None:
    _run(function, *args)


def _flag(function: str, *args: object) -> bool:
    out = ct.c_int32()
    _call(function, *args, ct.byref(out))
    return bool(out.value)


def _int_out(function: str, count: int, *args: object) -> tuple[int, ...]:
    out = (ct.c_int64 * count)()
    _call(function, *args, out)
    return tuple(out)


def _float_out(function: str, count: int, *args: object) -> tuple[float, ...]:
    out = (ct.c_double * count)()
    _call(function, *args, out)
    return tuple(out)


def _rows(flat: Sequence, width: int, count: int) -> tuple[tuple, ...]:
    return tuple(tuple(flat[i * width : (i + 1) * width]) for i in range(count))


def is_hurwitz(x: Sequence[int]) -> bool:
    """Whether x (4 integers, doubled coordinates) is a Hurwitz quaternion."""
    return _flag("is_hurwitz", _ints(x, 4, "x"))


def is_integral_octonion(order: int, x: Sequence[int]) -> bool:
    """Whether x (8 integers, doubled coordinates) is in the maximal order `order` (1 to 7)."""
    return _flag("is_integral_octonion", order, _ints(x, 8, "x"))


def hurwitz_mul(a: Sequence[int], b: Sequence[int]) -> tuple[int, ...]:
    """Product of two Hurwitz quaternions (4 integers each, doubled coordinates)."""
    return _int_out("hurwitz_mul", 4, _ints(a, 4, "a"), _ints(b, 4, "b"))


def hurwitz_norm(a: Sequence[int]) -> int:
    """Norm of a Hurwitz quaternion (an integer, no unit)."""
    return _int_out("hurwitz_norm", 1, _ints(a, 4, "a"))[0]


def integral_octonion_mul(order: int, a: Sequence[int], b: Sequence[int]) -> tuple[int, ...]:
    """Product of two integral octonions of `order` (8 integers each, doubled coordinates)."""
    return _int_out("integral_octonion_mul", 8, order, _ints(a, 8, "a"), _ints(b, 8, "b"))


def octonion_norm(order: int, a: Sequence[int]) -> int:
    """Norm of an integral octonion of `order` (an integer, no unit)."""
    return _int_out("octonion_norm", 1, order, _ints(a, 8, "a"))[0]


def _count(function: str, n: int) -> int:
    out = ct.c_uint64()
    _call(function, n, ct.byref(out))
    return out.value


def hurwitz_count(n: int) -> int:
    """Return the number of Hurwitz quaternions of norm n."""
    return _count("hurwitz_count", n)


def octonion_count(n: int) -> int:
    """Return the number of integral octonions of norm n (the same for each order)."""
    return _count("octonion_count", n)


def _each(function: str, width: int, *args: object) -> tuple[tuple[int, ...], ...]:
    found: list[tuple[int, ...]] = []

    def collect(element: ct._Pointer[ct.c_int64], _ctx: object) -> None:
        found.append(tuple(element[i] for i in range(width)))

    callback = _CALLBACK(collect)
    _call(function, *args, callback, 1)
    return tuple(found)


def hurwitz_for_each(n: int) -> tuple[tuple[int, ...], ...]:
    """All Hurwitz quaternions of norm n, as tuples of 4 integers, in the core order."""
    return _each("hurwitz_for_each", 4, n)


def octonion_for_each(order: int, n: int) -> tuple[tuple[int, ...], ...]:
    """All integral octonions of `order` and norm n, as tuples of 8 integers."""
    return _each("octonion_for_each", 8, order, n)


def hurwitz_unit(index: int) -> tuple[int, ...]:
    """Return the unit number `index` (0 to 23) of the Hurwitz quaternions."""
    return _int_out("hurwitz_unit", 4, index)


def octonion_unit(order: int, index: int) -> tuple[int, ...]:
    """Return the unit number `index` (0 to 239) of the integral octonions of `order`."""
    return _int_out("octonion_unit", 8, order, index)


def hurwitz_nearest(p: Sequence[float]) -> tuple[int, ...]:
    """Return the Hurwitz quaternion nearest to p (4 floats, in the unit of the element)."""
    return _int_out("hurwitz_nearest", 4, _floats(p, 4, "p"))


def _split(fractions: Sequence, count: int) -> tuple[ct.Array, ct.Array]:
    _length("p", fractions, count)
    return (
        (ct.c_int64 * count)(*(f.numerator for f in fractions)),
        (ct.c_int64 * count)(*(f.denominator for f in fractions)),
    )


def hurwitz_nearest_exact(p: Sequence) -> tuple[int, ...]:
    """Return the Hurwitz quaternion nearest to p (4 `Fraction` or int values), exactly."""
    return list(_int_out("hurwitz_nearest_exact", 4, *_split([Fraction(v) for v in p], 4)))  # type: ignore[return-value]


def octonion_nearest(order: int, p: Sequence[float]) -> tuple[int, ...]:
    """Return the integral octonion of `order` nearest to p (8 floats)."""
    return _int_out("octonion_nearest", 8, order, _floats(p, 8, "p"))


def octonion_nearest_exact(order: int, p: Sequence) -> tuple[int, ...]:
    """Return the integral octonion of `order` nearest to p (8 `Fraction` or int)."""
    return list(_int_out("octonion_nearest_exact", 8, order, *_split([Fraction(v) for v in p], 8)))  # type: ignore[return-value]


def _div_rem(function: str, width: int, *args: object) -> tuple[tuple[int, ...], tuple[int, ...]]:
    quotient, remainder = (ct.c_int64 * width)(), (ct.c_int64 * width)()
    _call(function, *args, quotient, remainder)
    return list(quotient), list(remainder)  # type: ignore[return-value]


def hurwitz_div_rem_right(a: Sequence[int], b: Sequence[int]) -> tuple[tuple, tuple]:
    """Division with remainder `a = q b + r` of Hurwitz quaternions; returns `(q, r)`."""
    return _div_rem("hurwitz_div_rem_right", 4, _ints(a, 4, "a"), _ints(b, 4, "b"))


def hurwitz_div_rem_left(a: Sequence[int], b: Sequence[int]) -> tuple[tuple, tuple]:
    """Division with remainder `a = b q + r` of Hurwitz quaternions; returns `(q, r)`."""
    return _div_rem("hurwitz_div_rem_left", 4, _ints(a, 4, "a"), _ints(b, 4, "b"))


def octonion_div_rem_right(order: int, a: Sequence[int], b: Sequence[int]) -> tuple[tuple, tuple]:
    """Right division with remainder of integral octonions of `order`; returns `(q, r)`."""
    return _div_rem("octonion_div_rem_right", 8, order, _ints(a, 8, "a"), _ints(b, 8, "b"))


def octonion_div_rem_left(order: int, a: Sequence[int], b: Sequence[int]) -> tuple[tuple, tuple]:
    """Left division with remainder of integral octonions of `order`; returns `(q, r)`."""
    return _div_rem("octonion_div_rem_left", 8, order, _ints(a, 8, "a"), _ints(b, 8, "b"))


def _size(function: str, levels: int) -> int:
    out = ct.c_size_t()
    _call(function, levels, ct.byref(out))
    return out.value


def zero_divisor_work_len(levels: int) -> int:
    """Length of the work slice for a vector of dimension 2**levels (4**levels)."""
    return _size("zero_divisor_work_len", levels)


def _zd_args(sig: Sequence[int], side: int, v: Sequence, kind: type) -> tuple:
    gammas, count = _sig(sig)
    values = (kind * len(v))(*v)
    work = (kind * zero_divisor_work_len(len(sig)))()
    return gammas, count, side, values, len(v), work, len(work)


def is_zero_divisor_in(sig: Sequence[int], side: int, v: Sequence[int]) -> bool:
    """Whether the integer vector v is a zero divisor of the algebra sig; side 0 left, 1 right."""
    return _flag("is_zero_divisor_in", *_zd_args(sig, side, v, ct.c_int64))


def is_zero_divisor_float_in(sig: Sequence[int], side: int, v: Sequence[float]) -> int:
    """Test of a float vector: 1 is a zero divisor, 0 is not, 2 is unknown (the tolerance)."""
    out = ct.c_int32()
    _call("is_zero_divisor_float_in", *_zd_args(sig, side, v, ct.c_double), ct.byref(out))
    return out.value


def _annihilator(function: str, kind: type, sig: Sequence[int], side: int, v: Sequence) -> tuple:
    dim = len(v)
    out = (kind * (dim * dim))()
    count = ct.c_size_t()
    _call(function, *_zd_args(sig, side, v, kind), out, len(out), ct.byref(count))
    return _rows(list(out), dim, count.value)


def annihilator_in(sig: Sequence[int], side: int, v: Sequence[int]) -> tuple[tuple[int, ...], ...]:
    """Exact basis (rows of integers) of the annihilator of v on the given side."""
    return _annihilator("annihilator_in", ct.c_int64, sig, side, v)


def annihilator_float_in(
    sig: Sequence[int], side: int, v: Sequence[float]
) -> tuple[tuple[float, ...], ...]:
    """Float basis (rows of floats) of the annihilator of v on the given side."""
    return _annihilator("annihilator_float_in", ct.c_double, sig, side, v)


def two_term_zero_divisor_count(levels: int) -> tuple[int, int]:
    """Return the numbers of elements and planes of the two-term zero divisors of 2**levels."""
    elements, planes = ct.c_size_t(), ct.c_size_t()
    _call("two_term_zero_divisor_count", levels, ct.byref(elements), ct.byref(planes))
    return elements.value, planes.value


def two_term_zero_divisor_planes(levels: int) -> tuple[tuple[int, int], ...]:
    """Return the planes `(i, j)` of the two-term zero divisors of dimension 2**levels."""
    planes = two_term_zero_divisor_count(levels)[1]
    out = (ct.c_uint8 * (2 * planes))()
    count = ct.c_size_t()
    _call("two_term_zero_divisor_planes", levels, out, planes, ct.byref(count))
    return _rows(list(out), 2, count.value)


def annihilator_angles(v: Sequence[float], u: Sequence[float]) -> tuple[float, ...]:
    """Return the 4 annihilator angles (radians) of two zero divisors of dimension 16."""
    a, b = (ct.c_double * len(v))(*v), (ct.c_double * len(u))(*u)
    out = (ct.c_double * 4)()
    _call("annihilator_angles", a, len(v), b, len(u), out, 4)
    return tuple(out)


def zero_divisor_from_octonions(a: Sequence[float], b: Sequence[float]) -> tuple[float, ...]:
    """Return the zero divisor (16 floats) of the orthonormal imaginary octonions a, b (7 each)."""
    x, y = (ct.c_double * len(a))(*a), (ct.c_double * len(b))(*b)
    out = (ct.c_double * 16)()
    _call("zero_divisor_from_octonions", x, len(a), y, len(b), out, 16)
    return tuple(out)


def derivation_matrix(a: Sequence[float], b: Sequence[float]) -> tuple[float, ...]:
    """Return the derivation D(a, b) as 64 floats (8 by 8, row by row) from octonions a and b."""
    return _float_out("derivation_matrix", 64, _floats(a, 8, "a"), _floats(b, 8, "b"))


def derivation_matrix_i64(a: Sequence[int], b: Sequence[int]) -> tuple[int, ...]:
    """Return the derivation D(a, b) as 64 exact integers."""
    return _int_out("derivation_matrix_i64", 64, _ints(a, 8, "a"), _ints(b, 8, "b"))


def is_derivation(m: Sequence[float]) -> bool:
    """Whether the 8 by 8 matrix m (64 floats) is a derivation of the octonions."""
    return _flag("is_derivation", _floats(m, 64, "m"))


def is_derivation_i64(m: Sequence[int]) -> bool:
    """Whether the 8 by 8 matrix m (64 integers) is a derivation of the octonions."""
    return _flag("is_derivation_i64", _ints(m, 64, "m"))


def is_automorphism(m: Sequence[float]) -> bool:
    """Whether the 8 by 8 matrix m (64 floats) is an automorphism of the octonions."""
    return _flag("is_automorphism", _floats(m, 64, "m"))


def is_automorphism_i64(m: Sequence[int]) -> bool:
    """Whether the 8 by 8 matrix m (64 integers) is an automorphism of the octonions."""
    return _flag("is_automorphism_i64", _ints(m, 64, "m"))


def derivation_basis() -> tuple[tuple[float, ...], ...]:
    """Return the 14 basis derivations as 14 matrices of 64 floats."""
    return _rows(_float_out("derivation_basis", 896), 64, 14)


def derivation_basis_i64() -> tuple[tuple[int, ...], ...]:
    """Return the 14 basis derivations as 14 matrices of 64 integers."""
    return _rows(_int_out("derivation_basis_i64", 896), 64, 14)


def automorphism_from_triple(u: Sequence[float]) -> tuple[float, ...]:
    """Return the automorphism (64 floats) of a basic triple u (3 octonions, 24 floats)."""
    return _float_out("automorphism_from_triple", 64, _floats(u, 24, "u"))


def automorphism_from_triple_i64(u: Sequence[int]) -> tuple[int, ...]:
    """Return the automorphism (64 integers) of a basic triple u (3 octonions, 24 integers)."""
    return _int_out("automorphism_from_triple_i64", 64, _ints(u, 24, "u"))


def triality_matrices(u: Sequence[float]) -> tuple[tuple[float, ...], ...]:
    """Return the three triality matrices (64 floats each) of the unit octonion u (8 floats)."""
    return _rows(_float_out("triality_matrices", 192, _floats(u, 8, "u")), 64, 3)


def triality_matrices_i64(u: Sequence[int]) -> tuple[tuple[int, ...], ...]:
    """Return the three triality matrices (64 integers each) of the unit octonion u (8 integers)."""
    return _rows(_int_out("triality_matrices_i64", 192, _ints(u, 8, "u")), 64, 3)


def triality_identity_holds(u: Sequence[float], x: Sequence[float], y: Sequence[float]) -> bool:
    """Whether the triality identity holds for u, x and y (8 floats each)."""
    return _flag(
        "triality_identity_holds", _floats(u, 8, "u"), _floats(x, 8, "x"), _floats(y, 8, "y")
    )


def triality_identity_holds_i64(u: Sequence[int], x: Sequence[int], y: Sequence[int]) -> bool:
    """Whether the triality identity holds for u, x and y (8 integers each)."""
    return _flag(
        "triality_identity_holds_i64", _ints(u, 8, "u"), _ints(x, 8, "x"), _ints(y, 8, "y")
    )


def derivation_defect(m: Sequence[float]) -> float:
    """Size of the defect of m (64 floats) as a derivation; zero for a derivation."""
    return _float_out("derivation_defect", 1, _floats(m, 64, "m"))[0]


def automorphism_defect(m: Sequence[float]) -> float:
    """Size of the defect of m (64 floats) as an automorphism; zero for an automorphism."""
    return _float_out("automorphism_defect", 1, _floats(m, 64, "m"))[0]


def automorphism_from_triple_float(u: Sequence[float], tol: float) -> tuple[float, ...]:
    """Return the automorphism (64 floats) of a triple u (24 floats) that is basic within tol."""
    return _float_out("automorphism_from_triple_float", 64, _floats(u, 24, "u"), tol)


def exp_derivation(d: Sequence[float]) -> tuple[tuple[float, ...], float]:
    """Exponential of the derivation d (64 floats): `(matrix of 64 floats, defect)`."""
    matrix, defect = (ct.c_double * 64)(), ct.c_double()
    _call("exp_derivation", _floats(d, 64, "d"), matrix, ct.byref(defect))
    return tuple(matrix), defect.value


_FUNCTIONS = (
    is_hurwitz,
    is_integral_octonion,
    hurwitz_mul,
    hurwitz_norm,
    integral_octonion_mul,
    octonion_norm,
    hurwitz_count,
    octonion_count,
    hurwitz_for_each,
    octonion_for_each,
    hurwitz_unit,
    octonion_unit,
    hurwitz_nearest,
    hurwitz_nearest_exact,
    octonion_nearest,
    octonion_nearest_exact,
    hurwitz_div_rem_right,
    hurwitz_div_rem_left,
    octonion_div_rem_right,
    octonion_div_rem_left,
    zero_divisor_work_len,
    is_zero_divisor_in,
    is_zero_divisor_float_in,
    annihilator_in,
    annihilator_float_in,
    two_term_zero_divisor_count,
    two_term_zero_divisor_planes,
    annihilator_angles,
    zero_divisor_from_octonions,
    derivation_matrix,
    derivation_matrix_i64,
    is_derivation,
    is_derivation_i64,
    is_automorphism,
    is_automorphism_i64,
    derivation_basis,
    derivation_basis_i64,
    automorphism_from_triple,
    automorphism_from_triple_i64,
    triality_matrices,
    triality_matrices_i64,
    triality_identity_holds,
    triality_identity_holds_i64,
    derivation_defect,
    automorphism_defect,
    automorphism_from_triple_float,
    exp_derivation,
)
NAMES = tuple(function.__name__ for function in _FUNCTIONS)
