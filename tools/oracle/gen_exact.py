"""Generate exact rational/quadratic fixtures from recursive vector doubling.

Definitions only, read: none; no upstream implementation is used. Python's
standard-library Fraction supplies independent arbitrary precision arithmetic.
Existing fixtures and their manifest entries are never rewritten.
"""

import hashlib
import pathlib
import platform
from fractions import Fraction
from itertools import starmap

ROOT = pathlib.Path(__file__).resolve().parents[2]
SELF = "tools/oracle/gen_exact.py"
FIXTURE = "tests/fixtures/coefficients.tsv"
Pair = tuple[Fraction, Fraction]
Vector = list[Pair]


class Samples:
    """Fixed integer recurrence for reproducible arithmetic test inputs."""

    def __init__(self) -> None:
        """Start with the generator seed."""
        self.state = 40219

    def below(self, bound: int) -> int:
        """Return a bounded sample; this is fixture enumeration, not security."""
        self.state = (1664525 * self.state + 1013904223) % (1 << 32)
        return self.state % bound


def add(x: Pair, y: Pair) -> Pair:
    """Add two quadratic pairs."""
    return x[0] + y[0], x[1] + y[1]


def neg(x: Pair) -> Pair:
    """Negate a quadratic pair."""
    return -x[0], -x[1]


def product(x: Pair, y: Pair, d: int) -> Pair:
    """Multiply by expanding the defining polynomial sqrt(d)^2=d."""
    return x[0] * y[0] + d * x[1] * y[1], x[0] * y[1] + x[1] * y[0]


def divide(x: Pair, y: Pair, d: int) -> Pair:
    """Divide pairs by rationalizing the denominator."""
    norm = y[0] ** 2 - d * y[1] ** 2
    a, b = product(x, (y[0], -y[1]), d)
    return a / norm, b / norm


def conj(a: Vector) -> Vector:
    """Conjugate a Cayley-Dickson vector, leaving its scalar field fixed."""
    return a[:1] + [neg(x) for x in a[1:]]


def vector_add(a: Vector, b: Vector) -> Vector:
    """Add two vectors."""
    return list(starmap(add, zip(a, b, strict=True)))


def mul(g: list[int], a: Vector, b: Vector, d: int) -> Vector:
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


def basis_sign(g: list[int], i: int, j: int) -> int:
    """Independent route S: follow one basis pair through the doubling levels."""
    if not g:
        return 1
    half = 1 << (len(g) - 1)
    low_i, low_j = i % half, j % half
    conjugate_j = -1 if low_j else 1
    if i < half and j < half:
        return basis_sign(g[:-1], low_i, low_j)
    if i < half:
        return basis_sign(g[:-1], low_j, low_i)
    if j < half:
        return conjugate_j * basis_sign(g[:-1], low_i, low_j)
    return g[-1] * conjugate_j * basis_sign(g[:-1], low_j, low_i)


def basis_mul(g: list[int], a: Vector, b: Vector, d: int) -> Vector:
    """Route S uses basis coefficients, with field expansion independent of route O."""
    result = [(Fraction(0), Fraction(0)) for _ in a]
    for i, (ar, av) in enumerate(a):
        for j, (br, bv) in enumerate(b):
            sign = basis_sign(g, i, j)
            real, vector = result[i ^ j]
            result[i ^ j] = (real + sign * (ar * br + d * av * bv),
                             vector + sign * (ar * bv + av * br))
    return result


def inverse(g: list[int], a: Vector, d: int) -> Vector | None:
    """Read the norm from a*conj(a), then divide each conjugate coefficient."""
    c = conj(a)
    norm = mul(g, a, c, d)[0]
    if norm == (0, 0):
        return None
    return [divide(x, norm, d) for x in c]


def encode(a: Vector) -> str:
    """Write each quadratic coefficient as a rational pair."""
    return ";".join(f"{x.numerator}/{x.denominator},{y.numerator}/{y.denominator}" for x, y in a)


def main() -> None:
    """Write fixtures and only this generator's manifest rows, deterministically."""
    rnd = Samples()
    rows = []
    for d in (0, 2, -1, 5):
        for level in range(5):
            for case in range(4):
                g = [-1] * level if case < 2 else [rnd.below(3) - 1 for _ in range(level)]
                a = [(Fraction(rnd.below(9) - 4, 8),
                      Fraction(rnd.below(5) - 2, 8) if d else Fraction(0))
                     for _ in range(1 << level)]
                b = [(Fraction(rnd.below(9) - 4, 8),
                      Fraction(rnd.below(5) - 2, 8) if d else Fraction(0))
                     for _ in range(1 << level)]
                if mul(g, a, b, d) != basis_mul(g, a, b, d):
                    message = "routes O and S disagree"
                    raise ValueError(message)
                inv = inverse(g, b, d)
                results = {"mul": mul(g, a, b, d), "inverse_exact": inv,
                           "div_right_exact": mul(g, a, inv, d) if inv else None,
                           "div_left_exact": mul(g, inv, a, d) if inv else None}
                for function, result in results.items():
                    rows.append("\t".join((function, str(d), ",".join(map(str, g)) or "-",
                                           encode(a), encode(b),
                                           encode(result) if result else "NoValue")))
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
