# Copyright (c) 2026 Kevin J. Rice
"""Exact fractions, big fractions, interval bounds and fast products over the C library.

Fractions are `fractions.Fraction`. Intervals are `(lo, hi)` float pairs. Sequences of
coefficients follow the order of the Rust functions. A C failure raises the same errors as the
other functions.
"""

import ctypes as ct
import sys
from collections.abc import Sequence
from fractions import Fraction

from ._errors import InvalidInputError, check
from ._native import LIB, ErrorDetail

_BYTES = 16
_MASK = 1 << 128
_HALF = 1 << 127
_ORDER = sys.byteorder
_PTR = ct.POINTER
_SIG = _PTR(ct.c_int8)
_DBL = _PTR(ct.c_double)
_VOID = ct.c_void_p
_DETAIL = _PTR(ErrorDetail)
_Z = ct.c_size_t


class _Interval(ct.Structure):
    _fields_ = [("lo", ct.c_double), ("hi", ct.c_double)]


_IV = _PTR(_Interval)
_PROTOTYPES = {
    "ratio_new": [_VOID, _VOID, _DETAIL],
    "ratio_inverse": [_VOID, _VOID, _DETAIL],
    "exact_mul": [_SIG, _Z, _VOID, _Z, _VOID, _Z, _VOID, _Z, _DETAIL],
    "exact_conj": [_SIG, _Z, _VOID, _Z, _VOID, _Z, _DETAIL],
    "exact_norm": [_SIG, _Z, _VOID, _Z, _VOID, _DETAIL],
    "big_ratio_normalize": [ct.c_char_p, ct.c_char_p, _Z, _PTR(_Z), _DETAIL],
    "big_ratio_quotient": [ct.c_char_p, ct.c_char_p, ct.c_char_p, _Z, _PTR(_Z), _DETAIL],
    "interval_mul": [_SIG, _Z, _IV, _Z, _IV, _Z, _IV, _Z, _DETAIL],
    "interval_inverse": [_SIG, _Z, _IV, _Z, _IV, _Z, _DETAIL],
    "interval_norm": [_SIG, _Z, _IV, _Z, _IV, _DETAIL],
    "quaternion_mul": [_DBL, _Z, _DBL, _Z, _DBL, _Z, _DETAIL],
    "octonion_mul": [_DBL, _Z, _DBL, _Z, _DBL, _Z, _DETAIL],
    "split_octonion_mul": [_DBL, _Z, _DBL, _Z, _DBL, _Z, _DETAIL],
}
for _name, _args in _PROTOTYPES.items():
    _fn = getattr(LIB, "rm_algebras_" + _name)
    _fn.argtypes = _args
    _fn.restype = ct.c_int32


class _Ratios:
    """A 16-byte aligned buffer of `count` fractions (two signed 128-bit words each)."""

    def __init__(self, count: int) -> None:
        self.count = count
        self.raw = ct.create_string_buffer(count * 2 * _BYTES + _BYTES)
        self.start = (-ct.addressof(self.raw)) % _BYTES

    @property
    def address(self) -> int:
        return ct.addressof(self.raw) + self.start

    def put_words(self, index: int, numerator: int, denominator: int) -> None:
        for slot, word in enumerate((numerator, denominator)):
            if not -_HALF <= word < _HALF:
                message = "fraction part does not fit in 128 bits"
                raise OverflowError(message)
            at = self.start + (2 * index + slot) * _BYTES
            self.raw[at : at + _BYTES] = (word % _MASK).to_bytes(_BYTES, _ORDER)

    def get(self, index: int) -> Fraction:
        words = []
        for slot in range(2):
            at = self.start + (2 * index + slot) * _BYTES
            word = int.from_bytes(self.raw[at : at + _BYTES], _ORDER)
            words.append(word - _MASK if word >= _HALF else word)
        return Fraction(words[0], words[1])


def _pack(values: Sequence[Fraction | int]) -> _Ratios:
    buffer = _Ratios(len(values))
    for index, value in enumerate(values):
        fraction = Fraction(value)
        buffer.put_words(index, fraction.numerator, fraction.denominator)
    return buffer


def _sig(sig: Sequence[int]) -> tuple[ct.Array, int]:
    values = [v if v in (-1, 0, 1) else 2 for v in sig]
    return (ct.c_int8 * len(values))(*values), len(values)


def _run(function: str, *args: object) -> None:
    detail = ErrorDetail()
    check(getattr(LIB, "rm_algebras_" + function)(*args, ct.byref(detail)), detail)


def ratio_new(numerator: int, denominator: int) -> Fraction:
    """Normalize numerator/denominator to lowest terms; a zero denominator is an error."""
    source, out = _Ratios(1), _Ratios(1)
    source.put_words(0, numerator, denominator)
    _run("ratio_new", source.address, out.address)
    return out.get(0)


def ratio_inverse(x: Fraction | int) -> Fraction:
    """Exact inverse 1/x; zero raises NoValueError. Unit: inverse of the unit of x."""
    source, out = _pack([x]), _Ratios(1)
    _run("ratio_inverse", source.address, out.address)
    return out.get(0)


def exact_mul(
    sig: Sequence[int], a: Sequence[Fraction | int], b: Sequence[Fraction | int]
) -> list[Fraction]:
    """Exact product in the algebra of sig; the result has 2**len(sig) fractions."""
    gammas, count = _sig(sig)
    pa, pb, out = _pack(a), _pack(b), _Ratios(1 << len(sig))
    _run("exact_mul", gammas, count, pa.address, len(a), pb.address, len(b), out.address, out.count)
    return [out.get(i) for i in range(out.count)]


def exact_conj(sig: Sequence[int], a: Sequence[Fraction | int]) -> list[Fraction]:
    """Exact conjugate of a, with the unit of a."""
    gammas, count = _sig(sig)
    pa, out = _pack(a), _Ratios(1 << len(sig))
    _run("exact_conj", gammas, count, pa.address, len(a), out.address, out.count)
    return [out.get(i) for i in range(out.count)]


def exact_norm(sig: Sequence[int], a: Sequence[Fraction | int]) -> Fraction:
    """Exact norm of a. Unit: the square of the unit of a."""
    gammas, count = _sig(sig)
    pa, out = _pack(a), _Ratios(1)
    _run("exact_norm", gammas, count, pa.address, len(a), out.address)
    return out.get(0)


def _text(function: str, *texts: str) -> Fraction:
    encoded = [t.encode() for t in texts]
    needed = ct.c_size_t()
    detail = ErrorDetail()
    probe = getattr(LIB, "rm_algebras_" + function)
    check(probe(*encoded, None, 0, ct.byref(needed), ct.byref(detail)), detail)
    out = ct.create_string_buffer(needed.value)
    _run(function, *encoded, out, needed.value, ct.byref(needed))
    return Fraction(out.value.decode())


def big_ratio_normalize(x: str) -> Fraction:
    """Normalize the decimal text "p/q" or "p" of any size to lowest terms."""
    return _text("big_ratio_normalize", x)


def big_ratio_quotient(x: str, y: str) -> Fraction:
    """Exact quotient x/y of two big fractions in decimal text; y = 0 raises NoValueError."""
    return _text("big_ratio_quotient", x, y)


def _intervals(values: Sequence[tuple[float, float]]) -> ct.Array:
    return (_Interval * len(values))(*(_Interval(float(lo), float(hi)) for lo, hi in values))


def _pairs(buffer: ct.Array) -> list[tuple[float, float]]:
    return [(item.lo, item.hi) for item in buffer]


def interval_mul(
    sig: Sequence[int], a: Sequence[tuple[float, float]], b: Sequence[tuple[float, float]]
) -> list[tuple[float, float]]:
    """Interval product: holds the product of every pair of elements of a and b."""
    gammas, count = _sig(sig)
    out = (_Interval * (1 << len(sig)))()
    _run("interval_mul", gammas, count, _intervals(a), len(a), _intervals(b), len(b), out, len(out))
    return _pairs(out)


def interval_inverse(
    sig: Sequence[int], a: Sequence[tuple[float, float]]
) -> list[tuple[float, float]]:
    """Interval inverse; NoValueError when the norm interval holds 0."""
    gammas, count = _sig(sig)
    out = (_Interval * (1 << len(sig)))()
    _run("interval_inverse", gammas, count, _intervals(a), len(a), out, len(out))
    return _pairs(out)


def interval_norm(sig: Sequence[int], a: Sequence[tuple[float, float]]) -> tuple[float, float]:
    """Interval norm. Unit: the square of the unit of a."""
    gammas, count = _sig(sig)
    out = _Interval()
    _run("interval_norm", gammas, count, _intervals(a), len(a), ct.byref(out))
    return (out.lo, out.hi)


def _fast(function: str, size: int, a: Sequence[float], b: Sequence[float]) -> tuple[float, ...]:
    ca, cb, out = ((ct.c_double * len(v))(*v) for v in (a, b, [0.0] * size))
    _run(function, ca, len(a), cb, len(b), out, size)
    return tuple(out)


def quaternion_mul(a: Sequence[float], b: Sequence[float]) -> tuple[float, ...]:
    """Fast quaternion product of two 4-coefficient sequences."""
    return _fast("quaternion_mul", 4, a, b)


def octonion_mul(a: Sequence[float], b: Sequence[float]) -> tuple[float, ...]:
    """Fast octonion product of two 8-coefficient sequences."""
    return _fast("octonion_mul", 8, a, b)


def split_octonion_mul(a: Sequence[float], b: Sequence[float]) -> tuple[float, ...]:
    """Fast split-octonion product of two 8-coefficient sequences."""
    return _fast("split_octonion_mul", 8, a, b)


def _ints(values: Sequence[int]) -> ct.Array:
    return (ct.c_int64 * len(values))(*values)


def _length(field: str, values: Sequence[object], size: int) -> None:
    if len(values) != size:
        detail = ErrorDetail(code=1, expected=size, found=len(values), field=field.encode())
        raise InvalidInputError(1, detail)


def _nearest_exact(function: str, order: tuple[int, ...], p: Sequence[Fraction | int]) -> list[int]:
    """Call a nearest_exact function: numerators and denominators go as two int64 arrays."""
    fractions = [Fraction(v) for v in p]
    _length("p", fractions, 4 if function.startswith("hurwitz") else 8)
    num = _ints([f.numerator for f in fractions])
    den = _ints([f.denominator for f in fractions])
    out = _ints([0] * len(fractions))
    _run(function, *order, num, den, out)
    return list(out)


def _div_rem(
    function: str, order: tuple[int, ...], a: Sequence[int], b: Sequence[int]
) -> tuple[list[int], list[int]]:
    """Call a div_rem function on doubled integer coordinates; return (quotient, remainder)."""
    size = 4 if function.startswith("hurwitz") else 8
    _length("a", a, size)
    _length("b", b, size)
    quotient, remainder = _ints([0] * size), _ints([0] * size)
    _run(function, *order, _ints(a), _ints(b), quotient, remainder)
    return list(quotient), list(remainder)


def hurwitz_nearest_exact(p: Sequence[Fraction | int]) -> list[int]:
    """Nearest Hurwitz integer (doubled coordinates) to the exact point p of 4 fractions."""
    return _nearest_exact("hurwitz_nearest_exact", (), p)


def octonion_nearest_exact(order: int, p: Sequence[Fraction | int]) -> list[int]:
    """Nearest integral octonion of the given order to the exact point p of 8 fractions."""
    return _nearest_exact("octonion_nearest_exact", (order,), p)


def hurwitz_div_rem_right(a: Sequence[int], b: Sequence[int]) -> tuple[list[int], list[int]]:
    """Division with remainder, a = q*b + r (Hurwitz, doubled coordinates); b zero is an error."""
    return _div_rem("hurwitz_div_rem_right", (), a, b)


def hurwitz_div_rem_left(a: Sequence[int], b: Sequence[int]) -> tuple[list[int], list[int]]:
    """Division with remainder, a = b*q + r (Hurwitz, doubled coordinates); b zero is an error."""
    return _div_rem("hurwitz_div_rem_left", (), a, b)


def octonion_div_rem_right(
    order: int, a: Sequence[int], b: Sequence[int]
) -> tuple[list[int], list[int]]:
    """Right division with remainder of integral octonions of the given order."""
    return _div_rem("octonion_div_rem_right", (order,), a, b)


def octonion_div_rem_left(
    order: int, a: Sequence[int], b: Sequence[int]
) -> tuple[list[int], list[int]]:
    """Left division with remainder of integral octonions of the given order."""
    return _div_rem("octonion_div_rem_left", (order,), a, b)


_PROTOTYPES |= {
    "hurwitz_nearest_exact": [_PTR(ct.c_int64)] * 3 + [_DETAIL],
    "octonion_nearest_exact": [_Z] + [_PTR(ct.c_int64)] * 3 + [_DETAIL],
    "hurwitz_div_rem_right": [_PTR(ct.c_int64)] * 4 + [_DETAIL],
    "hurwitz_div_rem_left": [_PTR(ct.c_int64)] * 4 + [_DETAIL],
    "octonion_div_rem_right": [_Z] + [_PTR(ct.c_int64)] * 4 + [_DETAIL],
    "octonion_div_rem_left": [_Z] + [_PTR(ct.c_int64)] * 4 + [_DETAIL],
}
for _name in list(_PROTOTYPES)[-6:]:
    _fn = getattr(LIB, "rm_algebras_" + _name)
    _fn.argtypes = _PROTOTYPES[_name]
    _fn.restype = ct.c_int32

NAMES = tuple(_PROTOTYPES)
