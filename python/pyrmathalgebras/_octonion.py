# Copyright (c) 2026 Kevin J. Rice
"""Integral quaternions and octonions, zero divisors to dimension 64 and octonion symmetries.

Over the C library, in the same form for the ctypes layer and the compiled layer. An integral
element is a sequence of 4 (Hurwitz quaternion) or 8 (octonion) integers in doubled coordinates:
the element is `x / 2`. An integral octonion has an `order`: 0 is the Gravesian order and 1 the
maximal order. A matrix of 8 by 8 is 64 numbers, row by row. A zero divisor is a list of `2**n`
numbers for the signature `sig` of `n` values. A C failure raises the errors of the package.
"""

import ctypes as ct
from collections.abc import Callable, Sequence
from fractions import Fraction

from ._exact import _DBL, _DETAIL, _SIG, _Z, _run, _sig
from ._native import LIB

_I64 = ct.POINTER(ct.c_int64)
_U64 = ct.POINTER(ct.c_uint64)
_I32 = ct.POINTER(ct.c_int32)
_ZP = ct.POINTER(_Z)
_U8 = ct.POINTER(ct.c_uint8)
_LIMIT = 1 << 63
_SIDES = {"left": 0, "right": 1}
_CALLBACK = ct.CFUNCTYPE(None, _I64, ct.c_void_p)
_ELEMENT = [_Z, ct.c_uint64, _CALLBACK, ct.c_void_p]
_I, _D, _F = ct.c_int64, ct.c_double, ct.c_int32

_PROTOTYPES = {
    "is_hurwitz": [_I64, _I32],
    "is_integral_octonion": [_Z, _I64, _I32],
    "hurwitz_mul": [_I64, _I64, _I64],
    "hurwitz_norm": [_I64, _I64],
    "integral_octonion_mul": [_Z, _I64, _I64, _I64],
    "octonion_norm": [_Z, _I64, _I64],
    "hurwitz_count": [ct.c_uint64, _U64],
    "octonion_count": [ct.c_uint64, _U64],
    "hurwitz_for_each": [ct.c_uint64, _CALLBACK, ct.c_void_p],
    "octonion_for_each": _ELEMENT,
    "hurwitz_unit": [_Z, _I64],
    "octonion_unit": [_Z, _Z, _I64],
    "hurwitz_nearest": [_DBL, _I64],
    "hurwitz_nearest_exact": [_I64, _I64, _I64],
    "octonion_nearest": [_Z, _DBL, _I64],
    "octonion_nearest_exact": [_Z, _I64, _I64, _I64],
    "hurwitz_div_rem_right": [_I64, _I64, _I64, _I64],
    "hurwitz_div_rem_left": [_I64, _I64, _I64, _I64],
    "octonion_div_rem_right": [_Z, _I64, _I64, _I64, _I64],
    "octonion_div_rem_left": [_Z, _I64, _I64, _I64, _I64],
    "zero_divisor_work_len": [_Z, _ZP],
    "is_zero_divisor_in": [_SIG, _Z, _F, _I64, _Z, _I64, _Z, _I32],
    "is_zero_divisor_float_in": [_SIG, _Z, _F, _DBL, _Z, _DBL, _Z, _I32],
    "annihilator_in": [_SIG, _Z, _F, _I64, _Z, _I64, _Z, _I64, _Z, _ZP],
    "annihilator_float_in": [_SIG, _Z, _F, _DBL, _Z, _DBL, _Z, _DBL, _Z, _ZP],
    "two_term_zero_divisor_count": [_Z, _ZP, _ZP],
    "two_term_zero_divisor_planes": [_Z, _U8, _Z, _ZP],
    "annihilator_angles": [_DBL, _Z, _DBL, _Z, _DBL, _Z],
    "zero_divisor_from_octonions": [_DBL, _Z, _DBL, _Z, _DBL, _Z],
    "derivation_defect": [_DBL, _DBL],
    "automorphism_defect": [_DBL, _DBL],
    "automorphism_from_triple_float": [_DBL, _D, _DBL],
    "exp_derivation": [_DBL, _DBL, _DBL],
}
for _suffix, _t in (("", _DBL), ("_i64", _I64)):
    _PROTOTYPES |= {
        "derivation_matrix" + _suffix: [_t, _t, _t],
        "is_derivation" + _suffix: [_t, _I32],
        "is_automorphism" + _suffix: [_t, _I32],
        "derivation_basis" + _suffix: [_t],
        "automorphism_from_triple" + _suffix: [_t, _t],
        "triality_matrices" + _suffix: [_t, _t],
        "triality_identity_holds" + _suffix: [_t, _t, _t, _I32],
    }
for _name, _args in _PROTOTYPES.items():
    _fn = getattr(LIB, "rm_algebras_" + _name)
    _fn.argtypes = [*_args, _DETAIL]
    _fn.restype = ct.c_int32


def _ints(values: Sequence[int], count: int, what: str) -> ct.Array:
    if len(values) != count:
        message = f"{what} needs {count} integers, got {len(values)}"
        raise ValueError(message)
    for v in values:
        if not -_LIMIT <= int(v) < _LIMIT or int(v) != v:
            message = f"{what} holds a value that is not an int64"
            raise OverflowError(message)
    return (ct.c_int64 * count)(*[int(v) for v in values])


def _floats(values: Sequence[float], count: int, what: str) -> ct.Array:
    if len(values) != count:
        message = f"{what} needs {count} numbers, got {len(values)}"
        raise ValueError(message)
    return (ct.c_double * count)(*values)


def _side(side: str) -> int:
    if side not in _SIDES:
        message = "side is 'left' or 'right'"
        raise ValueError(message)
    return _SIDES[side]


def _flag(name: str, *args: object) -> int:
    out = ct.c_int32()
    _run(name, *args, ct.byref(out))
    return out.value


def is_hurwitz(x: Sequence[int]) -> bool:
    """Whether x (4 integers, doubled coordinates) is a Hurwitz quaternion."""
    return bool(_flag("is_hurwitz", _ints(x, 4, "x")))


def is_integral_octonion(order: int, x: Sequence[int]) -> bool:
    """Whether x (8 integers, doubled coordinates) is an integral octonion of order."""
    return bool(_flag("is_integral_octonion", order, _ints(x, 8, "x")))


def hurwitz_mul(a: Sequence[int], b: Sequence[int]) -> tuple[int, ...]:
    """Product a b of Hurwitz quaternions (4 integers each, doubled coordinates)."""
    out = (ct.c_int64 * 4)()
    _run("hurwitz_mul", _ints(a, 4, "a"), _ints(b, 4, "b"), out)
    return tuple(out)


def hurwitz_norm(a: Sequence[int]) -> int:
    """Norm of a Hurwitz quaternion (an integer; the unit is the square of the unit of a)."""
    out = ct.c_int64()
    _run("hurwitz_norm", _ints(a, 4, "a"), ct.byref(out))
    return out.value


def integral_octonion_mul(order: int, a: Sequence[int], b: Sequence[int]) -> tuple[int, ...]:
    """Product a b of integral octonions of order (8 integers each, doubled coordinates)."""
    out = (ct.c_int64 * 8)()
    _run("integral_octonion_mul", order, _ints(a, 8, "a"), _ints(b, 8, "b"), out)
    return tuple(out)


def octonion_norm(order: int, a: Sequence[int]) -> int:
    """Norm of an integral octonion of order (an integer)."""
    out = ct.c_int64()
    _run("octonion_norm", order, _ints(a, 8, "a"), ct.byref(out))
    return out.value


def hurwitz_count(n: int) -> int:
    """Number of Hurwitz quaternions of norm n."""
    out = ct.c_uint64()
    _run("hurwitz_count", n, ct.byref(out))
    return out.value


def octonion_count(n: int) -> int:
    """Number of integral octonions of norm n (maximal order)."""
    out = ct.c_uint64()
    _run("octonion_count", n, ct.byref(out))
    return out.value


def _collect(name: str, size: int, *args: int) -> list[tuple[int, ...]]:
    found: list[tuple[int, ...]] = []

    def hit(pointer: ct._Pointer, _context: object) -> None:
        found.append(tuple(pointer[i] for i in range(size)))

    callback = _CALLBACK(hit)
    _run(name, *args, callback, None)
    return found


def hurwitz_for_each(n: int) -> list[tuple[int, ...]]:
    """All Hurwitz quaternions of norm n, each as 4 integers."""
    return _collect("hurwitz_for_each", 4, n)


def octonion_for_each(order: int, n: int) -> list[tuple[int, ...]]:
    """All integral octonions of order and norm n, each as 8 integers."""
    return _collect("octonion_for_each", 8, order, n)


def hurwitz_unit(index: int) -> tuple[int, ...]:
    """Unit number index of the Hurwitz quaternions (4 integers)."""
    out = (ct.c_int64 * 4)()
    _run("hurwitz_unit", index, out)
    return tuple(out)


def octonion_unit(order: int, index: int) -> tuple[int, ...]:
    """Unit number index of the integral octonions of order (8 integers)."""
    out = (ct.c_int64 * 8)()
    _run("octonion_unit", order, index, out)
    return tuple(out)


def hurwitz_nearest(p: Sequence[float]) -> tuple[int, ...]:
    """Nearest Hurwitz quaternion to the point p (4 numbers), in doubled coordinates."""
    out = (ct.c_int64 * 4)()
    _run("hurwitz_nearest", _floats(p, 4, "p"), out)
    return tuple(out)


def _split(p: Sequence[Fraction | int], count: int) -> tuple[ct.Array, ct.Array]:
    fractions = [Fraction(v) for v in p]
    _ints([f.numerator for f in fractions], count, "p")
    return (
        _ints([f.numerator for f in fractions], count, "p"),
        _ints([f.denominator for f in fractions], count, "p"),
    )


def hurwitz_nearest_exact(p: Sequence[Fraction | int]) -> tuple[int, ...]:
    """Nearest Hurwitz quaternion to the exact point p (4 fractions)."""
    num, den = _split(p, 4)
    out = (ct.c_int64 * 4)()
    _run("hurwitz_nearest_exact", num, den, out)
    return tuple(out)


def octonion_nearest(order: int, p: Sequence[float]) -> tuple[int, ...]:
    """Nearest integral octonion of order to the point p (8 numbers)."""
    out = (ct.c_int64 * 8)()
    _run("octonion_nearest", order, _floats(p, 8, "p"), out)
    return tuple(out)


def octonion_nearest_exact(order: int, p: Sequence[Fraction | int]) -> tuple[int, ...]:
    """Nearest integral octonion of order to the exact point p (8 fractions)."""
    num, den = _split(p, 8)
    out = (ct.c_int64 * 8)()
    _run("octonion_nearest_exact", order, num, den, out)
    return tuple(out)


def _div_rem(name: str, size: int, *args: object) -> tuple[tuple[int, ...], tuple[int, ...]]:
    q, r = (ct.c_int64 * size)(), (ct.c_int64 * size)()
    _run(name, *args, q, r)
    return tuple(q), tuple(r)


def hurwitz_div_rem_right(a: Sequence[int], b: Sequence[int]) -> tuple:
    """Division with remainder a = q b + r of Hurwitz quaternions; returns (q, r)."""
    return _div_rem("hurwitz_div_rem_right", 4, _ints(a, 4, "a"), _ints(b, 4, "b"))


def hurwitz_div_rem_left(a: Sequence[int], b: Sequence[int]) -> tuple:
    """Division with remainder a = b q + r of Hurwitz quaternions; returns (q, r)."""
    return _div_rem("hurwitz_div_rem_left", 4, _ints(a, 4, "a"), _ints(b, 4, "b"))


def octonion_div_rem_right(order: int, a: Sequence[int], b: Sequence[int]) -> tuple:
    """Division with remainder a = q b + r of integral octonions of order; returns (q, r)."""
    return _div_rem("octonion_div_rem_right", 8, order, _ints(a, 8, "a"), _ints(b, 8, "b"))


def octonion_div_rem_left(order: int, a: Sequence[int], b: Sequence[int]) -> tuple:
    """Division with remainder a = b q + r of integral octonions of order; returns (q, r)."""
    return _div_rem("octonion_div_rem_left", 8, order, _ints(a, 8, "a"), _ints(b, 8, "b"))


def zero_divisor_work_len(levels: int) -> int:
    """Length of the work list for levels doublings: 4**levels."""
    out = _Z()
    _run("zero_divisor_work_len", levels, ct.byref(out))
    return out.value


def _zd_args(sig: Sequence[int], v: Sequence, ctype: type, side: str) -> tuple:
    gammas, count = _sig(sig)
    work = (ctype * (1 << (2 * len(sig))))()
    return gammas, count, _side(side), (ctype * len(v))(*v), len(v), work, len(work)


def is_zero_divisor_in(sig: Sequence[int], v: Sequence[int], side: str = "left") -> bool:
    """Exact test: is v (integers, 2**len(sig) of them) a zero divisor of side?"""
    v = [int(x) for x in _ints(v, len(v), "v")]
    return bool(_flag("is_zero_divisor_in", *_zd_args(sig, v, ct.c_int64, side)))


def is_zero_divisor_float_in(sig: Sequence[int], v: Sequence[float], side: str = "left") -> int:
    """Float test: 1 is yes, 0 is no, 2 is unknown."""
    return _flag("is_zero_divisor_float_in", *_zd_args(sig, v, ct.c_double, side))


def _annihilator(name: str, ctype: type, sig: Sequence[int], v: Sequence, side: str) -> list:
    args = _zd_args(sig, v, ctype, side)
    dim = 1 << len(sig)
    out, count = (ctype * (dim * dim))(), _Z()
    _run(name, *args, out, len(out), ct.byref(count))
    return [tuple(out[i * dim : (i + 1) * dim]) for i in range(count.value)]


def annihilator_in(sig: Sequence[int], v: Sequence[int], side: str = "left") -> list:
    """Exact basis of the annihilator of v: a list of vectors of 2**len(sig) integers."""
    v = [int(x) for x in _ints(v, len(v), "v")]
    return _annihilator("annihilator_in", ct.c_int64, sig, v, side)


def annihilator_float_in(sig: Sequence[int], v: Sequence[float], side: str = "left") -> list:
    """Float basis of the annihilator of v: a list of vectors of 2**len(sig) numbers."""
    return _annihilator("annihilator_float_in", ct.c_double, sig, v, side)


def two_term_zero_divisor_count(levels: int) -> tuple[int, int]:
    """Number of elements and planes of the two-term zero divisors for levels (1 to 6)."""
    elements, planes = _Z(), _Z()
    _run("two_term_zero_divisor_count", levels, ct.byref(elements), ct.byref(planes))
    return elements.value, planes.value


def two_term_zero_divisor_planes(levels: int) -> list[tuple[int, int]]:
    """The planes (i, j) of the two-term zero divisors for levels (1 to 6)."""
    planes = two_term_zero_divisor_count(levels)[1]
    out, count = (ct.c_uint8 * (2 * planes))(), _Z()
    _run("two_term_zero_divisor_planes", levels, out, planes, ct.byref(count))
    return [(out[2 * k], out[2 * k + 1]) for k in range(count.value)]


def annihilator_angles(v: Sequence[float], u: Sequence[float]) -> tuple[float, ...]:
    """The 4 annihilator angles (radians) of the zero divisors v and u (16 numbers each)."""
    out = (ct.c_double * 4)()
    _run("annihilator_angles", _floats(v, 16, "v"), 16, _floats(u, 16, "u"), 16, out, 4)
    return tuple(out)


def zero_divisor_from_octonions(a: Sequence[float], b: Sequence[float]) -> tuple[float, ...]:
    """The zero divisor of dimension 16 of the orthonormal imaginary octonions a, b (7 each)."""
    out = (ct.c_double * 16)()
    _run("zero_divisor_from_octonions", _floats(a, 7, "a"), 7, _floats(b, 7, "b"), 7, out, 16)
    return tuple(out)


def _symmetry(suffix: str) -> dict[str, Callable]:
    ctype = ct.c_int64 if suffix else ct.c_double
    vec = _ints if suffix else _floats

    def run(name: str, size: int, *inputs: tuple[Sequence, int]) -> tuple:
        out = (ctype * size)()
        _run(name + suffix, *[vec(v, n, name) for v, n in inputs], out)
        return tuple(out)

    def flag(name: str, *inputs: tuple[Sequence, int]) -> bool:
        return bool(_flag(name + suffix, *[vec(v, n, name) for v, n in inputs]))

    return {
        "derivation_matrix": lambda a, b: run("derivation_matrix", 64, (a, 8), (b, 8)),
        "is_derivation": lambda m: flag("is_derivation", (m, 64)),
        "is_automorphism": lambda m: flag("is_automorphism", (m, 64)),
        "derivation_basis": lambda: run("derivation_basis", 896),
        "automorphism_from_triple": lambda u: run("automorphism_from_triple", 64, (u, 24)),
        "triality_matrices": lambda u: run("triality_matrices", 192, (u, 8)),
        "triality_identity_holds": lambda u, x, y: flag(
            "triality_identity_holds", (u, 8), (x, 8), (y, 8)
        ),
    }


_DOCS = {
    "derivation_matrix": "The derivation matrix D(a, b) (64 numbers, row by row); a, b have 8.",
    "is_derivation": "Whether the matrix m (64 numbers) is a derivation of the octonions.",
    "is_automorphism": "Whether the matrix m (64 numbers) is an automorphism of the octonions.",
    "derivation_basis": "The 14 basis derivations: 896 numbers, matrix after matrix.",
    "automorphism_from_triple": "The automorphism of a basic triple u (24 numbers); 64 numbers.",
    "triality_matrices": "The three triality matrices of the unit u (8 numbers); 192 numbers.",
    "triality_identity_holds": "Whether u (x y) u = (u x)(y u) for u, x, y (8 numbers each).",
}
_SYMMETRY_NAMES: list[str] = []
for _suffix in ("", "_i64"):
    for _key, _function in _symmetry(_suffix).items():
        _function.__name__ = _key + _suffix
        _function.__doc__ = _DOCS[_key] + (" Integers, exact." if _suffix else " Floats.")
        globals()[_key + _suffix] = _function
        _SYMMETRY_NAMES.append(_key + _suffix)


def derivation_defect(m: Sequence[float]) -> float:
    """Size of the defect of the derivation m (64 numbers)."""
    out = ct.c_double()
    _run("derivation_defect", _floats(m, 64, "m"), ct.byref(out))
    return out.value


def automorphism_defect(m: Sequence[float]) -> float:
    """Size of the defect of the automorphism m (64 numbers)."""
    out = ct.c_double()
    _run("automorphism_defect", _floats(m, 64, "m"), ct.byref(out))
    return out.value


def automorphism_from_triple_float(u: Sequence[float], tol: float) -> tuple[float, ...]:
    """The automorphism (64 numbers) of a triple u (24 numbers) that is basic within tol."""
    out = (ct.c_double * 64)()
    _run("automorphism_from_triple_float", _floats(u, 24, "u"), tol, out)
    return tuple(out)


def exp_derivation(d: Sequence[float]) -> tuple[tuple[float, ...], float]:
    """Exponential of the derivation d (64 numbers): the automorphism (64 numbers), its defect."""
    out, defect = (ct.c_double * 64)(), ct.c_double()
    _run("exp_derivation", _floats(d, 64, "d"), out, ct.byref(defect))
    return tuple(out), defect.value


NAMES = (
    *(
        n
        for n in _PROTOTYPES
        if not n.startswith(("derivation_matrix", "is_derivation", "is_automorphism"))
        and not n.startswith(("derivation_basis", "automorphism_from_triple", "triality"))
        and n != "zero_divisor_work_len"
        or n in ("automorphism_from_triple_float",)
    ),
    "zero_divisor_work_len",
    *_SYMMETRY_NAMES,
)
