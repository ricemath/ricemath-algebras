"""Float mirror (numpy float64 and float32 scalars) of the stated methods of the stub docs.

It runs the methods of exp, ln, powf, the split-complex polar form and the dual-number
functions operation by operation in the target type. The generator compares the mirror with
route O to set the tolerance factor k of each row. It is not code under test and is not used
as a reference value. A result of None is the error NoValue.
"""

import math
from collections.abc import Iterable, Sequence
from typing import TypeAlias

import numpy as np

Float: TypeAlias = np.float32 | np.float64
FloatType: TypeAlias = type[np.float32] | type[np.float64]
Number: TypeAlias = int | float | Float

LN_2 = math.log(2.0)


def _fin(v: Iterable[Float]) -> bool:
    """Return True when every value is finite."""
    return all(np.isfinite(t) for t in v)


def _exponent(x: Float) -> int:
    """Return e with 2^e <= |x| < 2^(e+1) (ilogb)."""
    return math.frexp(float(x))[1] - 1


def exp_m(ft: FloatType, w: Sequence[int], a: Sequence[Number]) -> list[Float] | None:
    """Mirror of exp: w are the norm weights, a the coefficients (type ft)."""
    a = [ft(t) for t in a]
    r, v = a[0], a[1:]
    m = max((abs(t) for t in v), default=ft(0))
    big_e = np.exp(r)
    if m == 0:
        c, s = ft(1), ft(1)
    else:
        e = _exponent(m)
        u = [ft(np.ldexp(t, -e)) for t in v]
        qs = ft(0)
        for i, t in enumerate(u):
            qs = ft(qs + ft(w[i + 1]) * (t * t)) if w[i + 1] else qs
        if qs > 0:
            t = ft(np.ldexp(np.sqrt(qs), e))
            c, s = np.cos(t), ft(np.sin(t) / t)
        elif qs < 0:
            t = ft(np.ldexp(np.sqrt(-qs), e))
            c, s = np.cosh(t), ft(np.sinh(t) / t)
        else:
            c, s = ft(1), ft(1)
    out = [ft(big_e * c)] + [ft(big_e * ft(s * t)) for t in v]
    return out if _fin(out) else None


def ln_m(ft: FloatType, w: Sequence[int], a: Sequence[Number]) -> list[Float] | None:
    """Mirror of ln."""
    a = [ft(t) for t in a]
    m = max(abs(t) for t in a)
    if m == 0:
        return None
    e = _exponent(m)
    b = [ft(np.ldexp(t, -e)) for t in a]
    r, v = b[0], b[1:]
    qs = ft(0)
    for i, t in enumerate(v):
        qs = ft(qs + ft(w[i + 1]) * (t * t)) if w[i + 1] else qs
    el = ft(ft(e) * ft(LN_2))
    if qs > 0:
        t = np.sqrt(qs)
        re = ft(ft(ft(0.5) * np.log(ft(r * r + qs))) + el)
        f = ft(np.arctan2(t, r) / t)
    elif qs < 0:
        t = np.sqrt(-qs)
        if r <= t:
            return None
        re = ft(ft(ft(0.5) * ft(np.log(ft(r - t)) + np.log(ft(r + t)))) + el)
        f = ft(np.arctanh(ft(t / r)) / t)
    else:
        if r <= 0:
            return None
        re = ft(np.log(r) + el)
        f = ft(ft(1) / r)
    out = [re] + [ft(f * t) for t in v]
    return out if _fin(out) else None


def powf_m(
    ft: FloatType, w: Sequence[int], a: Sequence[Number], p: Number
) -> list[Float] | None:
    """Mirror of powf: exp(p ln a)."""
    lg = ln_m(ft, w, a)
    if lg is None:
        return None
    return exp_m(ft, w, [ft(ft(p) * t) for t in lg])


def split_polar_m(ft: FloatType, z: Sequence[Number]) -> list[Float] | None:
    """Mirror of split_polar: (rho, phi) for z0 > |z1|."""
    z0, z1 = ft(z[0]), ft(z[1])
    if z0 <= abs(z1):
        return None
    d, s = ft(z0 - z1), ft(z0 + z1)
    rho = ft(np.sqrt(d) * np.sqrt(s))
    phi = ft(ft(0.5) * np.log1p(ft(ft(ft(2) * z1) / d)))
    out = [rho, phi]
    return out if _fin(out) else None


def split_from_polar_m(ft: FloatType, rho: Number, phi: Number) -> list[Float] | None:
    """Mirror of split_from_polar."""
    rho, phi = ft(rho), ft(phi)
    out = [ft(rho * np.cosh(phi)), ft(rho * np.sinh(phi))]
    return out if _fin(out) else None


def dual_m(
    ft: FloatType, name: str, x: Sequence[Number], p: Number | None = None
) -> list[Float] | None:
    """Mirror of the dual-number function name at x = (a, b)."""
    a, b = ft(x[0]), ft(x[1])
    one = ft(1)
    if name == "dual_sin":
        out = [np.sin(a), ft(b * np.cos(a))]
    elif name == "dual_cos":
        out = [np.cos(a), ft(-ft(b * np.sin(a)))]
    elif name == "dual_tan":
        t = np.tan(a)
        out = [t, ft(b * ft(one + ft(t * t)))]
    elif name == "dual_sinh":
        out = [np.sinh(a), ft(b * np.cosh(a))]
    elif name == "dual_cosh":
        out = [np.cosh(a), ft(b * np.sinh(a))]
    elif name == "dual_tanh":
        with np.errstate(over="ignore"):
            h = ft(one / np.cosh(a))
        out = [np.tanh(a), ft(b * ft(h * h))]
    elif name == "dual_atan":
        out = _dual_atan(ft, a, b, one)
    else:
        out = _dual_positive(ft, name, a, b, p)
    return out if out is not None and _fin(out) else None


def _dual_positive(
    ft: FloatType, name: str, a: Float, b: Float, p: Number | None
) -> list[Float] | None:
    """Mirror dual functions whose real input must be positive."""
    if name == "dual_sqrt":
        if a <= 0:
            return None
        s = np.sqrt(a)
        out = [s, ft(b / ft(ft(2) * s))]
    elif name == "dual_powf":
        if a <= 0:
            return None
        v = ft(np.power(a, ft(p)))
        out = [v, ft(b * ft(ft(p) * ft(v / a)))]
    else:
        raise ValueError(name)
    return out if _fin(out) else None


def _dual_atan(ft: FloatType, a: Float, b: Float, one: Float) -> list[Float]:
    """Mirror dual_atan with the stable derivative for large real parts."""
    if abs(a) <= 1:
        d = ft(one / ft(one + ft(a * a)))
    else:
        s = ft(one / a)
        d = ft(ft(s * s) / ft(one + ft(s * s)))
    return [np.arctan(a), ft(b * d)]
