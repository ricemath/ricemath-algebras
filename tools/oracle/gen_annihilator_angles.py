"""Generate seeded pairs of sedenion zero divisors with the angles of their annihilators.

The angles are computed with mpmath at 50 digits (route S: rational products, mpmath SVD).
"""

import argparse
import pathlib
import platform
import sys
from fractions import Fraction

import mpmath
from mpmath import mp

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from gen_zero_divisors import vector_product

G = (-1, -1, -1, -1)
G8 = (-1, -1, -1)
POOL = 40
PAIRS = 1000


class Lcg:
    """A seeded linear congruential generator; the values only need to vary."""

    def __init__(self, seed: int) -> None:
        """Start from `seed`."""
        self.state = seed

    def below(self, n: int) -> int:
        """Return the next value in range(n)."""
        self.state = (self.state * 6364136223846793005 + 1442695040888963407) % 2**64
        return (self.state >> 33) % n


def unit(n: int, i: int) -> list[Fraction]:
    """Return the unit vector `i` of length `n`."""
    return [Fraction(int(i == j)) for j in range(n)]


def octonion_cross(a: list[int], c: list[int]) -> list[int]:
    """Imaginary part of the octonion product of two imaginary integer vectors."""
    zero = Fraction(0)
    prod = vector_product(G8, [zero, *map(Fraction, a)], [zero, *map(Fraction, c)])
    assert prod[0] == -sum(x * y for x, y in zip(a, c, strict=True))
    return [int(x) for x in prod[1:]]


def make_zero_divisor(rng: Lcg) -> list[int]:
    """Return (a, b) with b = a x e_k and a_k = 0: |b| = |a| and a.b = 0, so D2 = 0."""
    while True:
        a = [rng.below(7) - 3 for _ in range(7)]
        k = rng.below(7)
        a[k] = 0
        if not any(a):
            continue
        e = [int(i == k) for i in range(7)]
        b = octonion_cross(a, e)
        return [0, *a, 0, *b]


def left_matrix(v: list[int]) -> mpmath.matrix:
    """Return the matrix of left multiplication by `v` at working precision."""
    cols = [vector_product(G, [Fraction(x) for x in v], unit(16, j)) for j in range(16)]
    return mpmath.matrix([[mp.mpf(cols[j][i].numerator) / cols[j][i].denominator
                           for j in range(16)] for i in range(16)])


def annihilator_basis(v: list[int]) -> mpmath.matrix:
    """4 x 16 orthonormal basis of the null space of the left multiplication by v."""
    _, s, vt = mpmath.svd_r(left_matrix(v))
    order = sorted(range(16), key=lambda i: s[i])
    assert all(s[i] < mp.mpf(10) ** (-40) for i in order[:4]), "not a zero divisor"
    assert all(s[i] > mp.mpf(10) ** (-10) for i in order[4:])
    return mpmath.matrix([[vt[i, j] for j in range(16)] for i in order[:4]])


def angles(a: mpmath.matrix, b: mpmath.matrix) -> list[mp.mpf]:
    """Return the sorted principal angles between the row spaces of `a` and `b`."""
    _, s, _ = mpmath.svd_r(a * b.T)
    out = []
    for sigma in s:
        c = min(sigma, mp.mpf(1))
        out.append(mpmath.atan2(mpmath.sqrt(max(1 - c * c, mp.mpf(0))), c))
    return sorted(out)


def main() -> None:
    """Write the fixture and print the largest pair difference."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    mp.dps = 50
    rng = Lcg(20261224)
    pool = []
    while len(pool) < POOL:
        v = make_zero_divisor(rng)
        if v not in pool:
            pool.append(v)
    bases = [annihilator_basis(v) for v in pool]
    rows, worst = [], mp.mpf(0)
    for n in range(PAIRS):
        i, j = rng.below(POOL), rng.below(POOL)
        if n % 10 == 0:
            j = i
        ang = angles(bases[i], bases[j])
        worst = max(worst, abs(ang[0] - ang[1]), abs(ang[2] - ang[3]))
        rows.append([str(n), ";".join(map(str, pool[i])), ";".join(map(str, pool[j])),
                     ";".join(mpmath.nstr(a, 45) for a in ang)])
    path = pathlib.Path(__file__).resolve().parents[2] / "tests/fixtures/annihilator_angles.tsv"
    header = (f"# generator: tools/oracle/gen_annihilator_angles.py version 1; Python "
              f"{platform.python_version()}; mpmath {mpmath.__version__}; date {args.date}\n"
              "# Route S: exact integer zero divisors (a, a x e_k), annihilator bases and angles\n"
              "# by\n"
              "# mpmath SVD at 50 digits. Bound: see docs/annihilator-angles.md.\n")
    text = header + "case\tv\tu\tangles\n" + "".join("\t".join(r) + "\n" for r in rows)
    path.write_text(text, encoding="utf-8")
    print("largest |p1-p2|, |q1-q2| over the pairs:", mpmath.nstr(worst, 10))


if __name__ == "__main__":
    main()
