"""Generate exact sedenion references from two independent multiplication tables."""

import argparse
import hashlib
import itertools
import pathlib
import platform
import random
from fractions import Fraction

from gen_zero_divisors import basis_sign, vector_product

ROOT = pathlib.Path(__file__).resolve().parents[2]
SIG = (-1,) * 4


def determinant_rank(matrix):
    """Rational row echelon elimination, independent of the Rust Bareiss method."""
    m = [list(map(Fraction, row)) for row in matrix]
    rank, det = 0, Fraction(1)
    for c in range(16):
        pivot = next((r for r in range(rank, 16) if m[r][c]), None)
        if pivot is None:
            continue
        if pivot != rank:
            m[rank], m[pivot] = m[pivot], m[rank]
            det = -det
        p = m[rank][c]
        det *= p
        for r in range(rank + 1, 16):
            factor = m[r][c] / p
            for j in range(c, 16):
                m[r][j] -= factor * m[rank][j]
        rank += 1
    return (det if rank == 16 else Fraction(0)), rank


def main():
    """Write references and only this generator's MANIFEST entries."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    units = [[Fraction(int(i == j)) for j in range(16)] for i in range(16)]
    table = [[vector_product(SIG, a, b) for b in units] for a in units]
    signs = [[basis_sign(SIG, i, j) for j in range(16)] for i in range(16)]
    for i, j in itertools.product(range(16), repeat=2):
        assert table[i][j] == [signs[i][j] if k == i ^ j else 0 for k in range(16)]

    def matrices(v):
        # Route O uses the full rational vector-doubling table, without xor addressing.
        o = [[sum(v[i] * table[i][j][k] for i in range(16))
              for j in range(16)] for k in range(16)]
        x = [[v[k ^ j] * signs[k ^ j][j] for j in range(16)] for k in range(16)]
        assert o == x
        return o, x

    def quartic(v):
        n = sum(a * a for a in v)
        a, b = v[1:8], v[9:16]
        return n * n - 4 * (sum(t * t for t in a) * sum(t * t for t in b)
                           - sum(s * t for s, t in zip(a, b, strict=True)) ** 2)

    cases = [[0] * 16, [1] + [0] * 15]
    planes = []
    for i, j in itertools.combinations(range(16), 2):
        v = [0] * 16
        v[i], v[j] = 1, 1
        _, rank = determinant_rank(matrices(v)[1])
        if rank < 16:
            planes.append((i, j))
            cases.append(v)
            minus = v.copy()
            minus[j] = -1
            cases.append(minus)
    assert len(planes) == 42
    rng = random.Random(71)
    cases += [[rng.randrange(-2, 3) for _ in range(16)] for _ in range(20)]
    rows = []

    def add(fn, case, v, o, x):
        assert o == x
        inputs = ";".join(map(str, v)) if v else "-"
        rows.append([fn, case, "4:-1,-1,-1,-1", inputs, "-", str(o), str(x)])

    for number, v in enumerate(cases):
        o, x = matrices(v)
        od, rank = determinant_rank(o)
        xd, xr = determinant_rank(x)
        assert rank == xr
        n = sum(t * t for t in v)
        # tr((L^t L)^2) = 16 N^2 + 32 A, so D2 = 3 N^2 - tr/8.
        gram = [[sum(x[k][i] * x[k][j] for k in range(16))
                 for j in range(16)] for i in range(16)]
        trace = sum(t * t for row in gram for t in row)
        d2 = quartic(v)
        assert n**4 * d2**2 == od
        case = f"v{number}"
        add("zero_divisor_quartic", case, v, d2, 3 * n * n - Fraction(trace, 8))
        add("left_determinant", case, v, od, xd)
        zd = int(any(v) and rank < 16)
        add("is_zero_divisor", case, v, int(any(v) and d2 == 0), zd)
        add("is_zero_divisor_float", case, v, zd, zd)
        add("annihilator", case, v, 16 - rank, 16 - xr)
        add("annihilator_float", case, v, 16 - rank, 16 - xr)
    flat = ";".join(str(t) for plane in planes for t in plane)
    add("zero_divisor_planes", "planes", [], flat, flat)
    header = (f"# generator: tools/oracle/gen_sedenion.py version 1; Python {platform.python_version()}; "
              f"date {args.date}\n"
              "# mpmath/numpy/scipy/sympy: not used; standard-library Fraction only.\n"
              "# O: vector doubling; X: top-down sign table and rational elimination.\n"
              "# Bound: exact equality; float rows use small exactly representable integers.\n")
    fixture = "tests/fixtures/sedenion.tsv"
    (ROOT / fixture).write_text(header + "function\tcase\tsig\targs\terror\to\tx\n"
                                + "".join("\t".join(row) + "\n" for row in rows), encoding="utf-8")
    paths = {fixture: len(rows), "tools/oracle/gen_sedenion.py": 0,
             "tools/oracle/gen_zero_divisors.py": 0}
    manifest = ROOT / "tests/fixtures/MANIFEST"
    lines = [line for line in manifest.read_text(encoding="utf-8").splitlines()
             if not any(line.endswith("  " + p) for p in paths)]
    for path, count in paths.items():
        digest = hashlib.sha256((ROOT / path).read_bytes()).hexdigest()
        lines.append(f"{digest}  {count}  {path}")
    manifest.write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
