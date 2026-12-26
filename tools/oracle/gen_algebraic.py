"""Generate number-field fixtures with Python Fraction arithmetic (no code shared with the crate).

Method: products are reduced with the polynomial remainder; an inverse comes from the linear
system of the multiplication matrix (Gauss elimination over Fraction), not from the Euclid
method; the root t is found by 500 bisections on exact fractions, and a value is q(t) at the
middle of the last interval (error below 2^-480). sympy and mpmath are unused.
Existing fixtures and their manifest entries are never rewritten.
"""

import hashlib
import pathlib
import platform
import struct
from fractions import Fraction

ROOT = pathlib.Path(__file__).resolve().parents[2]
SELF = "tools/oracle/gen_algebraic.py"
FIXTURE = "tests/fixtures/algebraic.tsv"
BOUND = ("# bound: exact equality of coefficient lists for add, mul, inv (irreducible fields); "
         "f64 is the correctly rounded float of q(t) (bits); sign is -1, 0 or 1")

FIELDS = [
    ("cbrt2", [-2, 0, 0, 1], Fraction(1), Fraction(2), True),
    ("sqrt2sqrt3", [1, 0, -10, 0, 1], Fraction(3), Fraction(4), True),
    ("cos7", [-1, -2, 1, 1], Fraction(1), Fraction(3, 2), True),
    ("reducible", [10, -2, -5, 1], Fraction(1), Fraction(2), False),
]


def fr(x: Fraction) -> str:
    """Write a fraction as n/d."""
    return f"{x.numerator}/{x.denominator}"


def fl(xs: list) -> str:
    """Write a coefficient list."""
    return ";".join(fr(Fraction(x)) for x in xs)


def peval(p: list, x: Fraction) -> Fraction:
    """Evaluate a polynomial (constant term first) by powers."""
    return sum((Fraction(c) * x**k for k, c in enumerate(p)), Fraction(0))


def prem(a: list, p: list) -> list:
    """Remainder of a modulo the monic polynomial p; padded to deg p."""
    a = [Fraction(c) for c in a]
    d = len(p) - 1
    while len(a) > d:
        top = a.pop()
        for k in range(d):
            a[len(a) - d + k] -= top * p[k]
    return a + [Fraction(0)] * (d - len(a))


def pmul(a: list, b: list) -> list:
    """Product of two coefficient lists."""
    out = [Fraction(0)] * (len(a) + len(b) - 1)
    for i, x in enumerate(a):
        for j, y in enumerate(b):
            out[i + j] += Fraction(x) * Fraction(y)
    return out


def root(p: list, lo: Fraction, hi: Fraction) -> Fraction:
    """Bisect the sign change of p on [lo, hi] 500 times; return the middle."""
    s = peval(p, lo) > 0
    for _ in range(500):
        mid = (lo + hi) / 2
        if (peval(p, mid) > 0) == s:
            lo = mid
        else:
            hi = mid
    return (lo + hi) / 2


def solve_inverse(a: list, p: list) -> list:
    """Solve M x = e0, with M the matrix of multiplication by a modulo p."""
    d = len(p) - 1
    cols = []
    for k in range(d):
        e = [Fraction(0)] * d
        e[k] = Fraction(1)
        cols.append(prem(pmul(a, e), p))
    m = [[cols[j][i] for j in range(d)] + [Fraction(1 if i == 0 else 0)] for i in range(d)]
    for c in range(d):
        piv = next(r for r in range(c, d) if m[r][c] != 0)
        m[c], m[piv] = m[piv], m[c]
        m[c] = [v / m[c][c] for v in m[c]]
        for r in range(d):
            if r != c and m[r][c] != 0:
                f = m[r][c]
                m[r] = [v - f * w for v, w in zip(m[r], m[c], strict=True)]
    return [m[i][d] for i in range(d)]


class Samples:
    """Fixed recurrence for reproducible inputs."""

    def __init__(self) -> None:
        """Start with the generator seed."""
        self.state = 777

    def word(self) -> int:
        """Return the next 32-bit sample."""
        self.state = (1664525 * self.state + 1013904223) % (1 << 32)
        return self.state

    def frac(self) -> Fraction:
        """Return a small fraction."""
        return Fraction(self.word() % 41 - 20, self.word() % 6 + 1)

    def elem(self, d: int) -> list:
        """Return a random element with d coefficients."""
        return [self.frac() for _ in range(d)]


def bits(x: float) -> str:
    """Return the IEEE bits of a float as hex."""
    return f"{struct.unpack('>Q', struct.pack('>d', x))[0]:016x}"


def rows() -> list[tuple[str, ...]]:
    """Build every data row."""
    s = Samples()
    out: list[tuple[str, ...]] = []
    for _name, p, lo, hi, irreducible in FIELDS:
        pf = [Fraction(c) for c in p]
        d = len(p) - 1
        head = (fl(p), fr(lo), fr(hi))
        t = root(pf, lo, hi)
        for _ in range(6):
            a, b = s.elem(d), s.elem(d)
            out.extend((
                ("add", *head, fl(a), fl(b), fl([x + y for x, y in zip(a, b, strict=True)])),
                ("mul", *head, fl(a), fl(b), fl(prem(pmul(a, b), pf))),
            ))
            if irreducible:
                out.append(("inv", *head, fl(a), "-", fl(solve_inverse(a, pf))))
            v = peval(a, t)
            out.extend((
                ("f64", *head, fl(a), "-", bits(v.numerator / v.denominator)),
                ("sign", *head, fl(a), "-", str((v > 0) - (v < 0))),
            ))
    # values within 1e-40 of zero: t - c with c a rational root approximation
    pf = [Fraction(c) for c in (-2, 0, 1)]
    head = (fl([-2, 0, 1]), fr(Fraction(1)), fr(Fraction(2)))
    for k in (45, 60, 100):
        # integer square root by Newton, exact
        m = 2 * 10 ** (2 * k)
        x = 10 ** k * 2
        while True:
            y = (x + m // x) // 2
            if y >= x:
                break
            x = y
        n = x
        below = Fraction(n, 10**k)
        above = Fraction(n + 1, 10**k)
        out.extend((
            ("sign", *head, fl([-below, 1]), "-", "1"),
            ("sign", *head, fl([-above, 1]), "-", "-1"),
        ))
    # zero in the field, not as a list: t^2 - 2 in Q[x]/((x^2-2)(x-5))
    _, p, lo, hi, _ = FIELDS[3]
    out.extend((
        ("sign", fl(p), fr(lo), fr(hi), fl([-2, 0, 1]), "-", "0"),
        ("sign", fl(p), fr(lo), fr(hi), fl([2, 0, -1]), "-", "0"),
    ))
    return out


def main() -> None:
    """Write the fixture and only this generator's manifest rows, deterministically."""
    data = ["\t".join(r) for r in rows()]
    header = [f"# generator: {SELF} version 1",
              f"# Python: {platform.python_version()}; fractions: standard library",
              "# mpmath/numpy/scipy/sympy: unused; date: 2026-12-25",
              BOUND,
              "kind\tpoly\tlow\thigh\ta\tb\texpected"]
    (ROOT / FIXTURE).write_text("\n".join(header + data) + "\n", encoding="utf-8")
    manifest = ROOT / "tests/fixtures/MANIFEST"
    entries = [line for line in manifest.read_text(encoding="utf-8").splitlines()
               if not line.endswith((SELF, FIXTURE))]
    for path, count in ((SELF, 0), (FIXTURE, len(data))):
        digest = hashlib.sha256((ROOT / path).read_bytes()).hexdigest()
        entries.append(f"{digest}  {count}  {path}")
    manifest.write_text("\n".join(entries) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
