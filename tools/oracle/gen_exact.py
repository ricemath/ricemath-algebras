"""Generate exact rational/quadratic fixtures from recursive vector doubling.

Definitions only, read: none; no upstream implementation is used. Python's
standard-library Fraction supplies independent arbitrary precision arithmetic.
Existing fixtures and their manifest entries are never rewritten.
"""

import hashlib
import pathlib
import platform
import random
from fractions import Fraction as F

ROOT = pathlib.Path(__file__).resolve().parents[2]
SELF = "tools/oracle/gen_exact.py"
FIXTURE = "tests/fixtures/coefficients.tsv"


def add(x, y):
    """Add two quadratic pairs."""
    return x[0] + y[0], x[1] + y[1]


def neg(x):
    """Negate a quadratic pair."""
    return -x[0], -x[1]


def product(x, y, d):
    """Multiply by expanding the defining polynomial sqrt(d)^2=d."""
    return x[0] * y[0] + d * x[1] * y[1], x[0] * y[1] + x[1] * y[0]


def divide(x, y, d):
    """Divide pairs by rationalizing the denominator."""
    norm = y[0] ** 2 - d * y[1] ** 2
    a, b = product(x, (y[0], -y[1]), d)
    return a / norm, b / norm


def conj(a):
    """Conjugate a Cayley-Dickson vector, leaving its scalar field fixed."""
    return a[:1] + [neg(x) for x in a[1:]]


def vector_add(a, b):
    """Add two vectors."""
    return [add(x, y) for x, y in zip(a, b, strict=True)]


def mul(g, a, b, d):
    """Apply (p,q)(r,s)=(pr+gamma*conj(s)q,sp+q*conj(r))."""
    if not g:
        return [product(a[0], b[0], d)]
    h = len(a) // 2
    p, q, r, s = a[:h], a[h:], b[:h], b[h:]
    tail = mul(g[:-1], conj(s), q, d)
    tail = [(g[-1] * x, g[-1] * y) for x, y in tail]
    return vector_add(mul(g[:-1], p, r, d), tail) + vector_add(
        mul(g[:-1], s, p, d), mul(g[:-1], q, conj(r), d)
    )


def inverse(g, a, d):
    """Read the norm from a*conj(a), then divide each conjugate coefficient."""
    c = conj(a)
    norm = mul(g, a, c, d)[0]
    if norm == (0, 0):
        return None
    return [divide(x, norm, d) for x in c]


def encode(a):
    """Write each quadratic coefficient as a rational pair."""
    return ";".join(f"{x.numerator}/{x.denominator},{y.numerator}/{y.denominator}" for x, y in a)


def main():
    """Write fixtures and only this generator's manifest rows, deterministically."""
    rnd = random.Random(40219)
    rows = []
    for d in (0, 2, -1, 5):
        for level in range(5):
            for case in range(4):
                g = [-1] * level if case < 2 else [rnd.choice((-1, 0, 1)) for _ in range(level)]
                a = [(F(rnd.randrange(-4, 5), 8), F(rnd.randrange(-2, 3), 8) if d else F(0))
                     for _ in range(1 << level)]
                b = [(F(rnd.randrange(-4, 5), 8), F(rnd.randrange(-2, 3), 8) if d else F(0))
                     for _ in range(1 << level)]
                inv = inverse(g, b, d)
                results = {"mul": mul(g, a, b, d), "inverse_exact": inv,
                           "div_right_exact": mul(g, a, inv, d) if inv else None,
                           "div_left_exact": mul(g, inv, a, d) if inv else None}
                for function, result in results.items():
                    rows.append("\t".join((function, str(d), ",".join(map(str, g)) or "-",
                                           encode(a), encode(b), encode(result) if result else "NoValue")))
    header = [f"# generator: {SELF} version 1",
              f"# Python: {platform.python_version()}; fractions: standard library",
              "# mpmath/numpy/scipy/sympy: unused; date: 2026-12-22",
              "# bound: exact equality; arbitrary precision Fraction; recursive vector route O",
              "function\td\tgammas\ta\tb\texpected"]
    (ROOT / FIXTURE).write_text("\n".join(header + rows) + "\n", encoding="utf-8")
    manifest = ROOT / "tests/fixtures/MANIFEST"
    entries = [line for line in manifest.read_text(encoding="utf-8").splitlines()
               if not line.endswith((SELF, FIXTURE))]
    for path, count in ((SELF, 0), (FIXTURE, len(rows))):
        digest = hashlib.sha256((ROOT / path).read_bytes()).hexdigest()
        entries.append(f"{digest}  {count}  {path}")
    manifest.write_text("\n".join(entries) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
