# Copyright (c) 2026 Kevin J. Rice
"""Exact fractions, big fractions, interval bounds and fast products over the C library.

Fractions are `fractions.Fraction`. Intervals are `(lo, hi)` float pairs. Sequences of
coefficients follow the order of the Rust functions. A C failure raises the same errors as the
other functions.
"""

import ctypes as ct
import sys
from collections.abc import Callable, Sequence
from fractions import Fraction
from itertools import chain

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
    "associator_exact": [_SIG, _Z, _VOID, _Z, _VOID, _Z, _VOID, _Z, _VOID, _Z, _DETAIL],
    "inverse_exact": [_SIG, _Z, _VOID, _Z, _VOID, _Z, _DETAIL],
    "div_right_exact": [_SIG, _Z, _VOID, _Z, _VOID, _Z, _VOID, _Z, _DETAIL],
    "div_left_exact": [_SIG, _Z, _VOID, _Z, _VOID, _Z, _VOID, _Z, _DETAIL],
    "zero_divisor_quartic": [_VOID, _Z, _VOID, _DETAIL],
    "left_determinant": [_VOID, _Z, _VOID, _DETAIL],
    "big_ratio_normalize": [ct.c_char_p, ct.c_char_p, _Z, _PTR(_Z), _DETAIL],
    "big_ratio_quotient": [ct.c_char_p, ct.c_char_p, ct.c_char_p, _Z, _PTR(_Z), _DETAIL],
    "interval_mul": [_SIG, _Z, _IV, _Z, _IV, _Z, _IV, _Z, _DETAIL],
    "interval_inverse": [_SIG, _Z, _IV, _Z, _IV, _Z, _DETAIL],
    "interval_norm": [_SIG, _Z, _IV, _Z, _IV, _DETAIL],
    "bracketing_length": [_Z, _PTR(_Z), _DETAIL],
    "check_expression": [_PTR(ct.c_int32), _Z, _Z, _PTR(_Z), _DETAIL],
    "left_bracketing": [_Z, _PTR(ct.c_int32), _Z, _PTR(_Z), _DETAIL],
    "right_bracketing": [_Z, _PTR(ct.c_int32), _Z, _PTR(_Z), _DETAIL],
    "balanced_bracketing": [_Z, _PTR(ct.c_int32), _Z, _PTR(_Z), _DETAIL],
    "bracketing_count": [_Z, _PTR(ct.c_uint64), _DETAIL],
    "next_bracketing": [_PTR(ct.c_int32), _Z, _PTR(ct.c_int32), _DETAIL],
    "conj_interval": [_SIG, _Z, _IV, _Z, _IV, _Z, _DETAIL],
    "associator_interval": [_SIG, _Z, _IV, _Z, _IV, _Z, _IV, _Z, _IV, _Z, _DETAIL],
    "evaluate_interval": [_SIG, _Z, _PTR(ct.c_int32), _Z, _IV, _Z, _Z, _IV, _Z, _DETAIL],
    "product_all_orders_interval": [_SIG, _Z, _IV, _Z, _Z, _IV, _Z, _DETAIL],
    "quaternion_mul": [_DBL, _Z, _DBL, _Z, _DBL, _Z, _DETAIL],
    "octonion_mul": [_DBL, _Z, _DBL, _Z, _DBL, _Z, _DETAIL],
    "split_octonion_mul": [_DBL, _Z, _DBL, _Z, _DBL, _Z, _DETAIL],
}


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


def associator_exact(
    sig: Sequence[int],
    a: Sequence[Fraction | int],
    b: Sequence[Fraction | int],
    c: Sequence[Fraction | int],
) -> list[Fraction]:
    """Exact associator (a b) c - a (b c); the result has 2**len(sig) fractions."""
    gammas, count = _sig(sig)
    pa, pb, pc, out = _pack(a), _pack(b), _pack(c), _Ratios(1 << len(sig))
    args = (gammas, count, pa.address, len(a), pb.address, len(b), pc.address, len(c))
    _run("associator_exact", *args, out.address, out.count)
    return [out.get(i) for i in range(out.count)]


def inverse_exact(sig: Sequence[int], a: Sequence[Fraction | int]) -> list[Fraction]:
    """Exact inverse of a; a zero norm raises NoValueError. Unit: inverse of the unit of a."""
    gammas, count = _sig(sig)
    pa, out = _pack(a), _Ratios(1 << len(sig))
    _run("inverse_exact", gammas, count, pa.address, len(a), out.address, out.count)
    return [out.get(i) for i in range(out.count)]


def _quotient(
    function: str, sig: Sequence[int], a: Sequence[Fraction | int], b: Sequence[Fraction | int]
) -> list[Fraction]:
    gammas, count = _sig(sig)
    pa, pb, out = _pack(a), _pack(b), _Ratios(1 << len(sig))
    _run(function, gammas, count, pa.address, len(a), pb.address, len(b), out.address, out.count)
    return [out.get(i) for i in range(out.count)]


def div_right_exact(
    sig: Sequence[int], a: Sequence[Fraction | int], b: Sequence[Fraction | int]
) -> list[Fraction]:
    """Exact right quotient a inverse(b); a zero norm of b raises NoValueError."""
    return _quotient("div_right_exact", sig, a, b)


def div_left_exact(
    sig: Sequence[int], a: Sequence[Fraction | int], b: Sequence[Fraction | int]
) -> list[Fraction]:
    """Exact left quotient inverse(b) a; a zero norm of b raises NoValueError."""
    return _quotient("div_left_exact", sig, a, b)


def _sedenion(function: str, v: Sequence[Fraction | int]) -> Fraction:
    pv, out = _pack(v), _Ratios(1)
    _run(function, pv.address, len(v), out.address)
    return out.get(0)


def zero_divisor_quartic(v: Sequence[Fraction | int]) -> Fraction:
    """Return the quartic of a sedenion v (16 numbers); another length raises InvalidInputError."""
    return _sedenion("zero_divisor_quartic", v)


def left_determinant(v: Sequence[Fraction | int]) -> Fraction:
    """Return the determinant of the left multiplication matrix of a sedenion v (16 numbers)."""
    return _sedenion("left_determinant", v)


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


def _div_rem_function(name: str) -> Callable[..., tuple[list[int], list[int]]]:
    """Build the public div_rem function: right means a = q*b + r, left means a = b*q + r."""
    if name.startswith("hurwitz"):

        def hurwitz(a: Sequence[int], b: Sequence[int]) -> tuple[list[int], list[int]]:
            return _div_rem(name, (), a, b)

        hurwitz.__name__ = name
        return hurwitz

    def octonion(order: int, a: Sequence[int], b: Sequence[int]) -> tuple[list[int], list[int]]:
        return _div_rem(name, (order,), a, b)

    octonion.__name__ = name
    return octonion


for _kind in ("hurwitz", "octonion"):
    for _side in ("right", "left"):
        globals()[f"{_kind}_div_rem_{_side}"] = _div_rem_function(f"{_kind}_div_rem_{_side}")

_PROTOTYPES |= {
    "hurwitz_nearest_exact": [_PTR(ct.c_int64)] * 3 + [_DETAIL],
    "octonion_nearest_exact": [_Z] + [_PTR(ct.c_int64)] * 3 + [_DETAIL],
    "hurwitz_div_rem_right": [_PTR(ct.c_int64)] * 4 + [_DETAIL],
    "hurwitz_div_rem_left": [_PTR(ct.c_int64)] * 4 + [_DETAIL],
    "octonion_div_rem_right": [_Z] + [_PTR(ct.c_int64)] * 4 + [_DETAIL],
    "octonion_div_rem_left": [_Z] + [_PTR(ct.c_int64)] * 4 + [_DETAIL],
}
for _name, _args in _PROTOTYPES.items():
    _fn = getattr(LIB, "rm_algebras_" + _name)
    _fn.argtypes = _args
    _fn.restype = ct.c_int32

_Pair = tuple[float, float]


def _codes(steps: Sequence[int]) -> ct.Array:
    return (ct.c_int32 * len(steps))(*steps)


def _flat(items: Sequence[Sequence[_Pair]]) -> ct.Array:
    return _intervals(list(chain.from_iterable(items)))


def check_expression(steps: Sequence[int], input_count: int) -> int:
    """Check postfix steps (k >= 0 is input k; -1 Mul, -2 Add, -3 Sub, -4 Neg, -5 Conj, -6 Inv).

    Return the stack size in elements. A bad step raises InvalidInputError.
    """
    stack = ct.c_size_t()
    _run("check_expression", _codes(steps), len(steps), input_count, ct.byref(stack))
    return stack.value


def _scalar(function: str, n: int, ctype: type) -> int:
    out = ctype()
    _run(function, n, ct.byref(out))
    return out.value


def bracketing_length(n: int) -> int:
    """Return the step count (2n - 1) of a bracketing; n = 0 raises InvalidInputError."""
    return _scalar("bracketing_length", n, ct.c_size_t)


def _word(function: str, n: int) -> list[int]:
    length = bracketing_length(n)
    out = (ct.c_int32 * length)()
    written = ct.c_size_t()
    _run(function, n, out, length, ct.byref(written))
    return out[: written.value]


def left_bracketing(n: int) -> list[int]:
    """Step codes of ((x0 x1) x2) ... for n factors."""
    return _word("left_bracketing", n)


def right_bracketing(n: int) -> list[int]:
    """Step codes of x0 (x1 (x2 ...)) for n factors."""
    return _word("right_bracketing", n)


def balanced_bracketing(n: int) -> list[int]:
    """Step codes of the balanced bracketing of n factors."""
    return _word("balanced_bracketing", n)


def bracketing_count(n: int) -> int:
    """Return the number of bracketings of n factors; NoValueError for 0 or overflow."""
    return _scalar("bracketing_count", n, ct.c_uint64)


def next_bracketing(word: Sequence[int]) -> list[int] | None:
    """Return the next bracketing after word, or None when word is the last one."""
    codes, more = _codes(word), ct.c_int32()
    _run("next_bracketing", codes, len(word), ct.byref(more))
    return codes[:] if more.value else None


def conj_interval(sig: Sequence[int], a: Sequence[_Pair]) -> list[_Pair]:
    """Interval conjugate of a."""
    gammas, count = _sig(sig)
    out = (_Interval * (1 << len(sig)))()
    _run("conj_interval", gammas, count, _intervals(a), len(a), out, len(out))
    return _pairs(out)


def associator_interval(
    sig: Sequence[int], a: Sequence[_Pair], b: Sequence[_Pair], c: Sequence[_Pair]
) -> list[_Pair]:
    """Interval associator (a b) c - a (b c)."""
    gammas, count = _sig(sig)
    out = (_Interval * (1 << len(sig)))()
    ia, ib, ic = _intervals(a), _intervals(b), _intervals(c)
    _run("associator_interval", gammas, count, ia, len(a), ib, len(b), ic, len(c), out, len(out))
    return _pairs(out)


def evaluate_interval(
    sig: Sequence[int], steps: Sequence[int], inputs: Sequence[Sequence[_Pair]]
) -> list[_Pair]:
    """Evaluate postfix steps over interval inputs; every input has 2**len(sig) intervals."""
    gammas, count = _sig(sig)
    out = (_Interval * (1 << len(sig)))()
    flat = _flat(inputs)
    args = (gammas, count, _codes(steps), len(steps), flat, len(flat), len(inputs), out, len(out))
    _run("evaluate_interval", *args)
    return _pairs(out)


def product_all_orders_interval(
    sig: Sequence[int], factors: Sequence[Sequence[_Pair]]
) -> list[_Pair]:
    """Interval bound over every bracketing of the product of the factors."""
    gammas, count = _sig(sig)
    out = (_Interval * (1 << len(sig)))()
    flat = _flat(factors)
    args = (gammas, count, flat, len(flat), len(factors), out, len(out))
    _run("product_all_orders_interval", *args)
    return _pairs(out)


NAMES = tuple(_PROTOTYPES)
