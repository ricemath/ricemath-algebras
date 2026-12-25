"""Generate the fixture of the octonion symmetries (route S: Python fractions).

The derivation formula, the automorphism of a basic triple and the maps of triality are written
here from the definitions in `spec/octonion_symmetry.md` and `src/octonion_symmetry.rs`; no code
of the crate is run. Matrices are written row by row, 64 integers joined by `;`.
"""

import argparse
import hashlib
import pathlib
import platform
import sys
from collections.abc import Callable
from fractions import Fraction

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from gen_zero_divisors import vector_product

G8 = (-1, -1, -1)
PAIRS = [(1, 2), (1, 3), (1, 4), (1, 5), (1, 6), (1, 7), (2, 3), (2, 4), (2, 5), (2, 6), (2, 7),
         (4, 5), (4, 6), (4, 7)]


class Lcg:
    """A seeded linear congruential generator; the values only need to vary."""

    def __init__(self, seed: int) -> None:
        """Start from `seed`."""
        self.state = seed

    def below(self, n: int) -> int:
        """Return the next value in range(n)."""
        self.state = (self.state * 6364136223846793005 + 1442695040888963407) % 2**64
        return (self.state >> 33) % n


def mul(a: list, b: list) -> list:
    """Octonion product of two coefficient lists."""
    return vector_product(G8, [Fraction(x) for x in a], [Fraction(x) for x in b])


def sub(a: list, b: list) -> list:
    """Difference of two vectors."""
    return [x - y for x, y in zip(a, b, strict=True)]


def unit(k: int, s: int = 1) -> list:
    """Return the signed unit vector `s e_k`."""
    return [Fraction(s * int(i == k)) for i in range(8)]


def columns_to_matrix(cols: list) -> list:
    """Matrix rows from the images of the 8 units (column j holds M(e_j))."""
    return [[cols[j][i] for j in range(8)] for i in range(8)]


def derivation(a: list, b: list) -> list:
    """Matrix of D(x) = [[a, b], x] - 3 [a, b, x]."""
    c = sub(mul(a, b), mul(b, a))
    cols = []
    for j in range(8):
        x = unit(j)
        t1 = sub(mul(c, x), mul(x, c))
        t2 = sub(mul(mul(a, b), x), mul(a, mul(b, x)))
        cols.append([p - 3 * q for p, q in zip(t1, t2, strict=True)])
    return columns_to_matrix(cols)


def apply(m: list, x: list) -> list:
    """Matrix times vector."""
    return [sum(m[i][j] * x[j] for j in range(8)) for i in range(8)]


def is_rule(m: list, *, auto: bool) -> bool:
    """Test the derivation or automorphism rule on the 64 basis pairs."""
    for i in range(8):
        for j in range(8):
            lhs = apply(m, mul(unit(i), unit(j)))
            mi, mj = apply(m, unit(i)), apply(m, unit(j))
            rhs = mul(mi, mj) if auto else [p + q for p, q in zip(mul(mi, unit(j)),
                                                                mul(unit(i), mj), strict=True)]
            if lhs != rhs:
                return False
    return True


def defect(m: list, *, auto: bool) -> Fraction:
    """Largest absolute gap of the derivation or automorphism rule."""
    worst = Fraction(0)
    for i in range(8):
        for j in range(8):
            lhs = apply(m, mul(unit(i), unit(j)))
            mi, mj = apply(m, unit(i)), apply(m, unit(j))
            rhs = mul(mi, mj) if auto else [p + q for p, q in zip(mul(mi, unit(j)),
                                                                mul(unit(i), mj), strict=True)]
            worst = max(worst, *(abs(x - y) for x, y in zip(lhs, rhs, strict=True)))
    return worst


def word(k: int, g: list) -> list:
    """Return the k-th word of the generators."""
    return [g[0], g[1], mul(g[0], g[1]), g[2], mul(g[0], g[2]), mul(g[1], g[2]),
            mul(mul(g[0], g[1]), g[2])][k]


def triple_matrix(u: list) -> list:
    """Automorphism that sends e1, e2, e4 to u1, u2, u3."""
    base = [unit(1), unit(2), unit(4)]
    cols = [None] * 8
    cols[0] = unit(0)
    for k in range(7):
        src, image = word(k, base), word(k, u)
        idx = next(i for i, v in enumerate(src) if v != 0)
        cols[idx] = image if src[idx] == 1 else [-v for v in image]
    return columns_to_matrix(cols)


def matmul(a: list, b: list) -> list:
    """Matrix product."""
    return [[sum(a[i][k] * b[k][j] for k in range(8)) for j in range(8)] for i in range(8)]


def mtext(m: list) -> str:
    """Matrix as 64 integers."""
    assert all(Fraction(v).denominator == 1 for r in m for v in r)
    return ";".join(str(int(v)) for r in m for v in r)


def vtext(x: list) -> str:
    """Vector as 8 integers."""
    return ";".join(str(int(v)) for v in x)


def ftext(m: list) -> str:
    """Matrix as 64 floats (shortest repr of the nearest double)."""
    return ";".join(repr(float(v)) for r in m for v in r)


def exp_matrix(m: list) -> list:
    """Exponential by 40 Taylor terms in exact fractions."""
    ident = [[Fraction(int(i == j)) for j in range(8)] for i in range(8)]
    total, term = ident, ident
    for k in range(1, 41):
        term = [[v / k for v in r] for r in matmul(term, m)]
        total = [
            [p + q for p, q in zip(r, s, strict=True)]
            for r, s in zip(total, term, strict=True)
        ]
    return total


Add = Callable[[str, str, str], None]


def rand8(rng: Lcg) -> list:
    """Return a random vector of 8 small integers."""
    return [Fraction(rng.below(7) - 3) for _ in range(8)]


def gen_derivations(rng: Lcg, add: Add, basis: list) -> None:
    """Add the derivation rows."""
    add("derivation_basis", "-", "|".join(mtext(m) for m in basis))
    for _ in range(12):
        a, b = rand8(rng), rand8(rng)
        d = derivation(a, b)
        add("derivation_matrix", f"{vtext(a)}|{vtext(b)}", mtext(d))
        add("is_derivation", mtext(d), "True")
        assert is_rule(d, auto=False)
        bad = [list(r) for r in d]
        bad[rng.below(8)][rng.below(8)] += 1
        add("is_derivation", mtext(bad), str(is_rule(bad, auto=False)))
        add("is_automorphism", mtext(d), str(is_rule(d, auto=True)))


def gen_triples(rng: Lcg, add: Add) -> None:
    """Add the automorphism rows of the triples."""
    triples = []
    for _ in range(14):
        i = rng.below(7) + 1
        j = rng.below(7) + 1
        k = rng.below(7) + 1
        s = [rng.below(2) * 2 - 1 for _ in range(3)]
        u = [unit(i, s[0]), unit(j, s[1]), unit(k, s[2])]
        ok = len({i, j, k}) == 3 and mul(u[0], u[1])[k] == 0
        triples.append((u, ok))
    for u, ok in triples:
        text = "|".join(vtext(x) for x in u)
        add("automorphism_from_triple", text, mtext(triple_matrix(u)) if ok else "InvalidInput:u")
        if ok:
            m = triple_matrix(u)
            assert is_rule(m, auto=True)
            add("is_automorphism", mtext(m), "True")
            add("automorphism_from_triple_float", f"0.5|{text}", mtext(m))
            add("is_derivation", mtext(m), str(is_rule(m, auto=False)))


def gen_triality(rng: Lcg, add: Add) -> None:
    """Add the triality rows."""
    for _ in range(10):
        u, x, y = rand8(rng), rand8(rng), rand8(rng)
        lm = columns_to_matrix([mul(u, unit(j)) for j in range(8)])
        rm = columns_to_matrix([mul(unit(j), u) for j in range(8)])
        add("triality_matrices", vtext(u), "|".join(mtext(m) for m in (lm, rm, matmul(lm, rm))))
        lhs = mul(mul(u, mul(x, y)), u)
        rhs = mul(mul(u, x), mul(y, u))
        add("triality_identity_holds", f"{vtext(u)}|{vtext(x)}|{vtext(y)}", str(lhs == rhs))


def gen_exp_defect(rng: Lcg, add: Add, basis: list) -> None:
    """Add the exponential and defect rows."""
    for k in range(6):
        d = [[v / 4 for v in r] for r in basis[(3 * k) % 14]]
        e = exp_matrix(d)
        add("exp_derivation", mtext([[v * 4 for v in r] for r in d]) + "|4", ftext(e))
    for k in range(4):
        m = [[v + int(rng.below(3) == 0) for v in r] for r in basis[k]]
        add("derivation_defect", mtext(m), repr(float(defect(m, auto=False))))
        add("automorphism_defect", mtext(m), repr(float(defect(m, auto=True))))


def main() -> None:
    """Write the fixture."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    rng = Lcg(20261225)
    rows = []

    def add(fn: str, a: str, result: str) -> None:
        rows.append([str(len(rows)), fn, a, result])

    basis = [derivation(unit(i), unit(j)) for i, j in PAIRS]
    gen_derivations(rng, add, basis)
    gen_triples(rng, add)
    gen_triality(rng, add)
    gen_exp_defect(rng, add, basis)
    root = pathlib.Path(__file__).resolve().parents[2]
    header = (f"# generator: tools/oracle/gen_octonion_symmetry.py version 1; Python "
              f"{platform.python_version()}; date {args.date}\n"
              "# Route S: Python fractions; matrices row by row; "
              "columns: function, arguments, result.\n")
    text = header + "case\tfn\targs\tresult\n" + "".join("\t".join(r) + "\n" for r in rows)
    (root / "tests/fixtures/octonion_symmetry.tsv").write_text(text, encoding="utf-8")
    print(len(rows), "rows;", hashlib.sha256(text.encode()).hexdigest())


if __name__ == "__main__":
    main()
