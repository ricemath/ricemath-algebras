"""Oracle formulas of the fixtures: routes O, S and X. No code of the crate is used.

Route O: the Cayley-Dickson doubling rule (a, b)(c, d) = (a c + g d* b, d a + b c*) applied to
whole vectors, recursively, in exact rationals (fractions.Fraction); the closed forms of the
transcendental functions in mpmath at 60 digits.
Route S: a second method that shares no code with route O: the basis sign table found from
the top level down, the norm weights, random elements for the algebra properties, power
series with squaring (exp) at 90 digits, mpmath.diff for the dual numbers.
Route X: sympy (Quaternion, symbolic expansion), Python complex numbers.
"""

import random
from fractions import Fraction
from typing import Any

import mpmath
import sympy as sp
from sympy.algebras.quaternion import Quaternion

DPS_O = 60
DPS_S = 90

Num = Any  # Fraction, int or mpmath.mpf, by route
Vec = list[Num]
Gammas = list[int]
Props = dict[str, bool]


class OracleRandom(random.Random):
    """Use a reproducible PRNG stream for oracle trials, never for security tokens."""


# ---------------------------------------------------------------- route O: vector recursion
def conj_v(x: Vec) -> Vec:
    """Return the conjugate: e_0 kept, every other coefficient negated."""
    return [x[0]] + [-t for t in x[1:]]


def mul_o(g: Gammas, a: Vec, b: Vec) -> Vec:
    """Return the product a b by the doubling rule on whole vectors (g: gammas, level 1 up)."""
    if not g:
        return [a[0] * b[0]]
    h = len(a) // 2
    p, q, r, s = a[:h], a[h:], b[:h], b[h:]
    gg, gk = g[:-1], g[-1]
    ac = mul_o(gg, p, r)
    db = mul_o(gg, conj_v(s), q)
    da = mul_o(gg, s, p)
    bc = mul_o(gg, q, conj_v(r))
    return [x + gk * y for x, y in zip(ac, db, strict=True)] + [
        x + y for x, y in zip(da, bc, strict=True)
    ]


def sub_v(a: Vec, b: Vec) -> Vec:
    """Return a - b."""
    return [x - y for x, y in zip(a, b, strict=True)]


def unit(n: int, i: int) -> Vec:
    """Return the basis element e_i of dimension n (rationals)."""
    return [Fraction(1) if k == i else Fraction(0) for k in range(n)]


def basis_product_o(g: Gammas, i: int, j: int) -> tuple[int, int]:
    """Return (s, k) with e_i e_j = s e_k from the vector rule."""
    n = 1 << len(g)
    p = mul_o(g, unit(n, i), unit(n, j))
    nz = [(k, v) for k, v in enumerate(p) if v != 0]
    if not nz:
        return 0, i ^ j
    assert len(nz) == 1
    return int(nz[0][1]), nz[0][0]


def norm_o(g: Gammas, a: Vec) -> Num:
    """Return N(a) as the e_0 part of a a* (the other parts must be 0)."""
    p = mul_o(g, a, conj_v(a))
    assert all(v == 0 for v in p[1:]), "a a* is not real"
    return p[0]


# ---------------------------------------------------------------- route S: sign table
def sign_s(g: Gammas, i: int, j: int) -> int:
    """Return the sign of e_i e_j from the top level down (the rule of the crate doc)."""
    x, y, s = i, j, 1
    for k in range(len(g), 0, -1):
        h = 1 << (k - 1)
        xh, yh = bool(x & h), bool(y & h)
        x &= h - 1
        y &= h - 1
        if xh and yh:
            s *= g[k - 1]
            if y:
                s = -s
            x, y = y, x
        elif xh:
            if y:
                s = -s
        elif yh:
            x, y = y, x
    return s


def mul_s(g: Gammas, a: Vec, b: Vec) -> Vec:
    """Return a b by the basis sign table (double sum)."""
    n = len(a)
    out = [0] * n
    for i in range(n):
        for j in range(n):
            s = sign_s(g, i, j)
            if s:
                out[i ^ j] += s * a[i] * b[j]
    return out


def weight(g: Gammas, i: int) -> int:
    """Return the norm weight w_i: the product of -g_k over the set bits k - 1 of i."""
    w = 1
    for k in range(1, len(g) + 1):
        if i & (1 << (k - 1)):
            w *= -g[k - 1]
    return w


def norm_s(g: Gammas, a: Vec) -> Num:
    """Return N(a) = sum w_i a_i^2."""
    return sum(weight(g, i) * a[i] * a[i] for i in range(len(a)))


# ---------------------------------------------------------------- exact properties
def assoc_basis(g: Gammas, i: int, j: int, k: int) -> int:
    """Return the coefficient of the basis associator [e_i, e_j, e_k] (index i^j^k)."""
    return sign_s(g, i, j) * sign_s(g, i ^ j, k) - sign_s(g, j, k) * sign_s(g, i, j ^ k)


def props_o(g: Gammas) -> Props:
    """Return the five properties by the basis rules of the stub doc."""
    n = 1 << len(g)
    rng = range(n)
    comm = all(sign_s(g, i, j) == sign_s(g, j, i) for i in rng for j in rng)
    a = {(i, j, k): assoc_basis(g, i, j, k) for i in rng for j in rng for k in rng}
    asso = all(v == 0 for v in a.values())
    alt = all(a[i, j, k] + a[j, i, k] == 0 and a[k, i, j] + a[k, j, i] == 0
              for i in rng for j in rng for k in rng)
    flex = all(a[i, j, k] + a[k, j, i] == 0 for i in rng for j in rng for k in rng)
    comp = composition_o(g)
    return {"is_commutative": comm, "is_associative": asso, "is_alternative": alt,
            "is_flexible": flex, "is_composition": comp}


def composition_o(g: Gammas) -> bool:
    """Return True when N(x y) = N(x) N(y) as a polynomial identity (coefficient rule)."""
    n = 1 << len(g)
    sg = [[sign_s(g, i, j) for j in range(n)] for i in range(n)]
    w = [weight(g, i) for i in range(n)]
    for i in range(n):
        for j in range(n):
            if w[i ^ j] * sg[i][j] ** 2 != w[i] * w[j]:
                return False
    for i in range(n):
        for i2 in range(i + 1, n):
            d = i ^ i2
            for j in range(n):
                j2 = j ^ d
                if j2 <= j:
                    continue
                c = w[i ^ j] * sg[i][j] * sg[i2][j2] + w[i ^ j2] * sg[i][j2] * sg[i2][j]
                if c != 0:
                    return False
    return True


def props_s(g: Gammas, seed: int) -> Props:
    """Return the five properties tested on random integer elements by the vector rule."""
    n = 1 << len(g)
    rnd = OracleRandom(seed)
    def el() -> Vec:
        return [Fraction(rnd.randint(-5, 5)) for _ in range(n)]

    trials = 4 if n <= 16 else 2
    comm = asso = alt = flex = comp = True
    for _ in range(trials):
        x, y, z = el(), el(), el()
        xy, yx = mul_o(g, x, y), mul_o(g, y, x)
        comm &= xy == yx
        asso &= mul_o(g, xy, z) == mul_o(g, x, mul_o(g, y, z))
        xx = mul_o(g, x, x)
        alt &= mul_o(g, xx, y) == mul_o(g, x, xy) and mul_o(g, yx, x) == mul_o(g, y, xx)
        flex &= mul_o(g, xy, x) == mul_o(g, x, yx)
        comp &= norm_o(g, xy) == norm_o(g, x) * norm_o(g, y)
    return {"is_commutative": comm, "is_associative": asso, "is_alternative": alt,
            "is_flexible": flex, "is_composition": comp}


def props_x(g: Gammas) -> Props:
    """Return the five properties by sympy symbolic expansion (route X, n <= 8)."""
    n = 1 << len(g)
    xs = sp.symbols(f"x0:{n}")
    ys = sp.symbols(f"y0:{n}")
    zs = sp.symbols(f"z0:{n}")
    x, y, z = list(xs), list(ys), list(zs)

    def zero(v: Vec) -> bool:
        return all(sp.expand(t) == 0 for t in v)

    xy, yx = mul_o(g, x, y), mul_o(g, y, x)
    xx = mul_o(g, x, x)
    return {
        "is_commutative": zero(sub_v(xy, yx)),
        "is_associative": zero(sub_v(mul_o(g, xy, z), mul_o(g, x, mul_o(g, y, z)))),
        "is_alternative": zero(sub_v(mul_o(g, xx, y), mul_o(g, x, xy)))
        and zero(sub_v(mul_o(g, yx, x), mul_o(g, y, xx))),
        "is_flexible": zero(sub_v(mul_o(g, xy, x), mul_o(g, x, yx))),
        "is_composition": sp.expand(norm_s(g, xy) - norm_s(g, x) * norm_s(g, y)) == 0,
    }


def quaternion_x(a: Vec, b: Vec) -> Vec:
    """Return a b by sympy.algebras.Quaternion (Hamilton, i j = k)."""
    def q(v: Vec) -> Quaternion:
        return Quaternion(*[sp.Rational(t.numerator, t.denominator) for t in v])

    p = q(a) * q(b)
    return [Fraction(int(t.p), int(t.q)) for t in (p.a, p.b, p.c, p.d)]


# ---------------------------------------------------------------- matrices and the cross product
def left_matrix(g: Gammas, a: Vec) -> Vec:
    """Return L_a row-major: column j is a e_j (vector rule)."""
    n = len(a)
    cols = [mul_o(g, a, unit(n, j)) for j in range(n)]
    return [cols[j][k] for k in range(n) for j in range(n)]


def right_matrix(g: Gammas, a: Vec) -> Vec:
    """Return R_a row-major: column j is e_j a (vector rule)."""
    n = len(a)
    cols = [mul_o(g, unit(n, j), a) for j in range(n)]
    return [cols[j][k] for k in range(n) for j in range(n)]


def cross7(u: Vec, v: Vec) -> Vec:
    """Return the imaginary part of (0, u)(0, v) in the octonions."""
    p = mul_o([-1, -1, -1], [0, *u], [0, *v])
    return p[1:]


def split_quaternion_matrix(x: Vec) -> Vec:
    """Return the 2x2 real matrix of a split-quaternion, row-major."""
    x0, x1, x2, x3 = x
    return [x0 + x3, x1 + x2, x2 - x1, x0 - x3]


def matmul2(m: Vec, n: Vec) -> Vec:
    """Return the 2x2 product, row-major."""
    return [m[0] * n[0] + m[1] * n[2], m[0] * n[1] + m[1] * n[3],
            m[2] * n[0] + m[3] * n[2], m[2] * n[1] + m[3] * n[3]]


# ---------------------------------------------------------------- transcendental, in mpmath
def mpv(a: Vec) -> Vec:
    """Return the vector as mpf values."""
    return [mpmath.mpf(t) for t in a]


def mul_mp(g: Gammas, a: Vec, b: Vec) -> Vec:
    """Return a b by the vector rule with mpf values."""
    return mul_o(g, a, b)


def exp_o(g: Gammas, a: Vec) -> Vec:
    """Return exp(a) by the closed form with q = N(v)."""
    r, v = a[0], a[1:]
    q = sum(weight(g, i + 1) * v[i] ** 2 for i in range(len(v)))
    if q > 0:
        t = mpmath.sqrt(q)
        c, s = mpmath.cos(t), mpmath.sin(t) / t
    elif q < 0:
        t = mpmath.sqrt(-q)
        c, s = mpmath.cosh(t), mpmath.sinh(t) / t
    else:
        c, s = mpmath.mpf(1), mpmath.mpf(1)
    e = mpmath.exp(r)
    return [e * c] + [e * s * t for t in v]


def exp_s(g: Gammas, a: Vec) -> Vec:
    """Return exp(a) by the power series of a / 2^m and m squarings."""
    m = 0
    big = max(abs(t) for t in a)
    while big > mpmath.mpf("0.25"):
        big /= 2
        m += 1
    x = [t / 2**m for t in a]
    term = [mpmath.mpf(1)] + [mpmath.mpf(0)] * (len(a) - 1)
    total = list(term)
    for k in range(1, 400):
        term = [t / k for t in mul_mp(g, term, x)]
        total = [s + t for s, t in zip(total, term, strict=True)]
        if max(abs(t) for t in term) < mpmath.mpf(10) ** (-DPS_S - 5):
            break
    for _ in range(m):
        total = mul_mp(g, total, total)
    return total


def ln_o(g: Gammas, a: Vec) -> Vec | None:
    """Return ln(a) by the closed form, or None when it has no value."""
    r, v = a[0], a[1:]
    q = sum(weight(g, i + 1) * v[i] ** 2 for i in range(len(v)))
    if q > 0:
        t = mpmath.sqrt(q)
        f = mpmath.atan2(t, r) / t
        re = mpmath.log(r * r + q) / 2
    elif q < 0:
        t = mpmath.sqrt(-q)
        if r <= t:
            return None
        f = mpmath.atanh(t / r) / t
        re = mpmath.log((r - t) * (r + t)) / 2
    else:
        if r <= 0:
            return None
        f = 1 / r
        re = mpmath.log(r)
    return [re] + [f * t for t in v]


def dual_o(name: str, a: Num, b: Num, p: Num = None) -> Vec | None:
    """Return f(a) + b f'(a) e for the dual function name, or None when it has no value."""
    m = mpmath
    table = {
        "dual_sin": (m.sin, m.cos),
        "dual_cos": (m.cos, lambda x: -m.sin(x)),
        "dual_tan": (m.tan, lambda x: 1 / m.cos(x) ** 2),
        "dual_sinh": (m.sinh, m.cosh),
        "dual_cosh": (m.cosh, m.sinh),
        "dual_tanh": (m.tanh, lambda x: 1 / m.cosh(x) ** 2),
        "dual_atan": (m.atan, lambda x: 1 / (1 + x * x)),
        "dual_sqrt": (m.sqrt, lambda x: 1 / (2 * m.sqrt(x))),
    }
    if name == "dual_powf":
        if a <= 0:
            return None
        return [a**p, b * p * a ** (p - 1)]
    if name == "dual_sqrt" and a <= 0:
        return None
    f, d = table[name]
    return [f(a), b * d(a)]


def dual_s(name: str, a: Num, b: Num, p: Num = None) -> Vec:
    """Return the same by mpmath.diff (numerical differentiation at high precision)."""
    m = mpmath
    fs = {"dual_sin": m.sin, "dual_cos": m.cos, "dual_tan": m.tan, "dual_sinh": m.sinh,
          "dual_cosh": m.cosh, "dual_tanh": m.tanh, "dual_atan": m.atan, "dual_sqrt": m.sqrt}
    f = (lambda x: x**p) if name == "dual_powf" else fs[name]
    return [f(a), b * m.diff(f, a)]
