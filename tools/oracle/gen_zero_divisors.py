"""Generate exact zero-divisor rows with independent vector and sign routes."""

import argparse
import itertools
import pathlib
import platform
from fractions import Fraction


def vector_product(g: tuple[int, ...], a: list[Fraction], b: list[Fraction]) -> list[Fraction]:
    """Route O: rational vector doubling (a,b)(c,d)=(ac+g d*b, da+bc*)."""
    if not any(a) or not any(b):
        return [Fraction(0)] * len(a)
    if not g:
        return [a[0] * b[0]]
    h = len(a) // 2
    p, q, r, s = a[:h], a[h:], b[:h], b[h:]
    def conjugate(v: list[Fraction]) -> list[Fraction]:
        return [v[0], *(-x for x in v[1:])]
    ac = vector_product(g[:-1], p, r)
    db = vector_product(g[:-1], conjugate(s), q)
    da = vector_product(g[:-1], s, p)
    bc = vector_product(g[:-1], q, conjugate(r))
    return [x + g[-1] * y for x, y in zip(ac, db, strict=True)] + [
        x + y for x, y in zip(da, bc, strict=True)]


def basis_sign(g: tuple[int, ...], i: int, j: int) -> int:
    """Route X: top-down basis sign rule, independent of rational doubling."""
    result = 1
    for level in range(len(g), 0, -1):
        h = 1 << (level - 1)
        upper_i, upper_j = bool(i & h), bool(j & h)
        i, j = i & (h - 1), j & (h - 1)
        if upper_i:
            if j:
                result = -result
            if upper_j:
                result *= g[level - 1]
        if upper_j:
            i, j = j, i
    return result


def tables(g: tuple[int, ...]) -> tuple[list[list[list[Fraction]]], list[list[int]]]:
    """Build each route separately and reject any basis-table disagreement."""
    n = 1 << len(g)
    units = [[Fraction(int(i == j)) for j in range(n)] for i in range(n)]
    o = [[vector_product(g, a, b) for b in units] for a in units]
    x = [[basis_sign(g, i, j) for j in range(n)] for i in range(n)]
    for i, j in itertools.product(range(n), repeat=2):
        assert o[i][j] == [Fraction(x[i][j] if k == i ^ j else 0) for k in range(n)]
    return o, x


def search(g: tuple[int, ...], o: list[list[list[Fraction]]],
           x: list[list[int]]) -> list[tuple[int, ...]]:
    """Compare the vector-table and sign-table searches for every candidate."""
    found = []
    n = 1 << len(g)
    for i in range(n):
        for j in range(i + 1, n):
            for s in (1, -1):
                for k in range(n):
                    for last in range(k + 1, n):
                        indices = (i ^ k, i ^ last, j ^ k, j ^ last)
                        for t in (1, -1):
                            weights = (1, t, s, s * t)
                            products = (o[i][k], o[i][last], o[j][k], o[j][last])
                            # Basis tables are rational; integer conversion here is exact.
                            via_o = all(
                                sum(w * int(v[r]) for w, v in
                                    zip(weights, products, strict=True)) == 0
                                for r in set(indices))
                            coeffs = (x[i][k], t * x[i][last], s * x[j][k], s * t * x[j][last])
                            terms = tuple(zip(indices, coeffs, strict=True))
                            via_x = all(sum(v for r, v in terms if r == index) == 0
                                        for index in indices)
                            assert via_o == via_x
                            if via_o:
                                found.append((i, j, s, k, last, t))
    return found


def main() -> None:
    """Write deterministic exact rows; only the explicit date changes the header."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    rows = []
    signatures = [g for m in range(3) for g in itertools.product((-1, 0, 1), repeat=m)]
    signatures += [(-1,) * 3, (-1, -1, 1), (-1,) * 4, (1, -1, -1, -1), (-1,) * 5]
    for number, g in enumerate(signatures):
        o, x = tables(g)
        found = search(g, o, x)
        signature = f"{len(g)}:" + ",".join(map(str, g))
        values = [len(found), *(v for pair in found[:4] for v in pair)]
        text = ";".join(map(str, values))
        rows.append(["two_term_zero_divisors", f"search{number}", signature, "-", "-", text, text])
        if len(g) > 4:
            continue
        n = 1 << len(g)
        a, b = [0] * n, [0] * n
        if found:
            i, j, s, k, last, t = found[0]
            a[i], a[j], b[k], b[last] = 3, 3 * s, -2, -2 * t
        else:
            a[0] = b[0] = 1
        cases = [("scaled", a, b), ("nonzero", [1] + [0] * (n - 1), b),
                 ("zero", [0] * n, b), ("overflow", [2**40] * n, [2**40] * n),
                 ("length_a", [*a, 0], b), ("length_b", a, [*b, 0])]
        if number not in (0, 2, 15):
            continue
        for name, left, right in cases:
            error, result = "-", "-"
            if len(left) != n or len(right) != n:
                error = "InvalidInput:a" if len(left) != n else "InvalidInput:b"
            elif name == "overflow":
                error = "NoValue"
            else:
                via_o = vector_product(g, list(map(Fraction, left)), list(map(Fraction, right)))
                via_x = [sum(left[i] * right[j] * x[i][j]
                             for i in range(n) for j in range(n) if i ^ j == r)
                         for r in range(n)]
                assert via_o == via_x
                result = str(int(any(left) and any(right) and not any(via_o)))
            inputs = "|".join(";".join(map(str, v)) for v in (left, right))
            rows.append(["is_zero_divisor_pair", f"pair{number}_{name}", signature,
                         inputs, error, result, result])
    path = pathlib.Path(__file__).resolve().parents[2] / "tests/data/zero_divisors.tsv"
    path.parent.mkdir(parents=True, exist_ok=True)
    header = (f"# gen_zero_divisors.py version 1; Python {platform.python_version()}; "
              f"date {args.date}\n"
              "# Standard-library Fractions only; mpmath/numpy/scipy/sympy not used.\n"
              "# O: vector doubling; X: basis sign rule; bound: exact equality.\n")
    text = header + "function\tcase\tsig\targs\terror\to\tx\n"
    path.write_text(text + "".join("\t".join(row) + "\n" for row in rows), encoding="utf-8")


if __name__ == "__main__":
    main()
