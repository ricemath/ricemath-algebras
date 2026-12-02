"""Make tests/data/moufang.tsv: the Moufang identity defects of three elements (i64 inputs).

Run from the repository root:
nice -n 10 python3 -I tools/oracle/gen_moufang.py --date YYYY-MM-DD
Route O: the doubling rule (a, b)(c, d) = (a c + g d* b, d a + b c*) on whole vectors, in Fractions.
Route X: the sign rule of the cd::basis_product doc and the double sum, written separately.
The generator stops when O and X differ. Standard library only; no code of the crate is used.
"""

import argparse
import pathlib
import sys
from collections.abc import Callable, Iterator, Sequence
from fractions import Fraction
from typing import TypeVar

ROOT = pathlib.Path(__file__).resolve().parent.parent.parent
OUT = ROOT / "tests" / "data" / "moufang.tsv"
I64 = 2**63
VERSION = "1.1"
T = TypeVar("T", int, Fraction)
Row = tuple[str, str, str, list[list[int]], str, list[int] | None, list[int] | None]

# (name, gammas, must the defects be nonzero)
SIGS = [
    ("real", [], False),
    ("complex", [-1], False),
    ("quaternion", [-1, -1], False),
    ("octonion", [-1, -1, -1], False),
    ("split_octonion", [-1, -1, 1], False),
    ("degenerate_octonion", [-1, 0, -1], False),
    ("sedenion", [-1, -1, -1, -1], True),
    ("mixed_sedenion", [1, -1, -1, -1], True),
    ("level5", [-1, -1, -1, -1, -1], True),
    ("level6", [-1, -1, -1, -1, -1, -1], True),
]


def conj(v: list[Fraction]) -> list[Fraction]:
    """Return the conjugate of a vector: the first coefficient stays, the others change sign."""
    return [v[0], *[-t for t in v[1:]]]


def add(u: list[Fraction], v: list[Fraction]) -> list[Fraction]:
    """Return u + v."""
    return [p + q for p, q in zip(u, v, strict=True)]


def mul_o(g: list[int], a: list[Fraction], b: list[Fraction]) -> list[Fraction]:
    """Route O: the doubling rule on whole vectors; g is the list of gammas."""
    if not g:
        return [a[0] * b[0]]
    h = len(a) // 2
    (p, q), (r, s) = (a[:h], a[h:]), (b[:h], b[h:])
    top = add(mul_o(g[:-1], p, r), [g[-1] * t for t in mul_o(g[:-1], conj(s), q)])
    low = add(mul_o(g[:-1], s, p), mul_o(g[:-1], q, conj(r)))
    return top + low


def sign_x(g: list[int], i: int, j: int) -> int:
    """Route X: the sign of e_i e_j by the rule of the cd::basis_product doc."""
    s = 1
    for k in range(len(g), 0, -1):
        h = 2 ** (k - 1)
        if i < h and j < h:
            continue
        if i < h:
            i, j = j - h, i
        elif j < h:
            s = -s if j != 0 else s
            i -= h
        else:
            i, j = i - h, j - h
            s *= g[k - 1]
            s = -s if j != 0 else s
            i, j = j, i
    return s


def mul_x(g: list[int], a: list[int], b: list[int]) -> list[int]:
    """Route X: the double sum (a b)_(i xor j) += s(i, j) a_i b_j, i outer and j inner."""
    out = [0] * len(a)
    for i, ai in enumerate(a):
        for j, bj in enumerate(b):
            out[i ^ j] += sign_x(g, i, j) * ai * bj
    return out


def defects(
    mul: Callable[[list[int], list[T], list[T]], list[T]],
    g: list[int], x: list[T], y: list[T], z: list[T],
) -> dict[str, list[T]]:
    """Return the left, right and middle defects with the product function mul."""
    def m(u: list[T], v: list[T]) -> list[T]:
        return mul(g, u, v)

    def sub(u: list[T], v: list[T]) -> list[T]:
        return [p - q for p, q in zip(u, v, strict=True)]

    left = sub(m(z, m(x, m(z, y))), m(m(m(z, x), z), y))
    right = sub(m(x, m(z, m(y, z))), m(m(m(x, z), y), z))
    middle = sub(m(m(z, x), m(y, z)), m(m(z, m(x, y)), z))
    return {"moufang_left": left, "moufang_right": right, "moufang_middle": middle}


def bound(x: list[int], y: list[int], z: list[int]) -> int:
    """Return a bound of every product, sum and difference: the product of the sums of |c|."""
    sx, sy, sz = (sum(abs(t) for t in v) for v in (x, y, z))
    return sx * sy * sz * sz


def field(v: Sequence[int | Fraction]) -> str:
    """Format a vector."""
    return ";".join(str(int(t)) for t in v)


def coefficients(seed: int) -> Iterator[int]:
    """Yield reproducible integer samples in -9..=9."""
    state = seed
    while True:
        state = (6364136223846793005 * state + 1442695040888963407) % (2**64)
        yield (state >> 33) % 19 - 9


def rows(seed: int) -> list[Row]:
    """Return the rows of the table; stop when route O and route X differ."""
    samples = coefficients(seed)
    out: list[Row] = []
    for name, g, nonzero in SIGS:
        n = 2 ** len(g)
        sg = f"{len(g)}:" + ",".join(map(str, g))
        for _ in range(50):
            x, y, z = ([next(samples) for _ in range(n)] for _ in range(3))
            xf, yf, zf = ([Fraction(t) for t in v] for v in (x, y, z))
            res_o = defects(mul_o, g, xf, yf, zf)
            res_x = defects(mul_x, g, x, y, z)
            if any(
                [int(t) for t in res_o[k]] != res_x[k] or any(t.denominator != 1 for t in res_o[k])
                for k in res_o
            ):
                msg = f"route O and route X differ: {name}"
                raise SystemExit(msg)
            if bound(x, y, z) >= I64 // 4:
                continue
            if not nonzero or any(any(res_x[k]) for k in res_x):
                break
        else:
            msg = f"no usable triple: {name}"
            raise SystemExit(msg)
        if not nonzero and any(any(v) for v in res_x.values()) and name != "split_octonion":
            msg = f"alternative algebra with a nonzero defect: {name}"
            raise SystemExit(msg)
        for fn, v in res_x.items():
            out.append((fn, name, sg, [x, y, z], "-", v, v))
    big = [2**20] * 16
    for fn in ("moufang_left", "moufang_right", "moufang_middle"):
        if bound(big, big, big) < I64:
            msg = "overflow row does not overflow"
            raise SystemExit(msg)
        out.append(
            (fn, "sedenion_overflow", "4:-1,-1,-1,-1", [big, big, big], "NoValue", None, None)
        )
        one = [1] * 4
        out.append(
            (fn, "quaternion_short", "2:-1,-1", [one, one, [1] * 5], "InvalidInput:z", None, None)
        )
    return out


def main() -> None:
    """Write the table."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--date", required=True)
    ap.add_argument("--seed", type=int, default=20261202)
    args = ap.parse_args()
    lines = [
        (f"# generator: tools/oracle/gen_moufang.py {VERSION}; python {sys.version.split()[0]}; "
         f"seed {args.seed}; date {args.date}"),
        "# file: Moufang identity defects of three i64 elements (columns as in exact.tsv)",
        ("# moufang_left = z (x (z y)) - ((z x) z) y; "
         "moufang_right = x (z (y z)) - ((x z) y) z; "
         "moufang_middle = (z x) (y z) - (z (x y)) z"),
        ("# route O: doubling rule on whole vectors in Fractions; route X: sign rule of the "
         "basis_product doc, double sum; the generator stops when they differ; x equals o"),
        "function\tcase\tsig\targs\terror\to\tx",
    ]
    for fn, case, sg, args3, err, o, x in rows(args.seed):
        a = "|".join(field(v) for v in args3)
        lines.append(
            "\t".join([
                fn, case, sg, a, err, "-" if o is None else field(o), "-" if x is None else field(x)
            ])
        )
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
