"""Make docs/expressions-for-hand-check.tsv: 30 octonion expressions with small integers.

Each row has an expression in the text form of `parse_expression`, three octonion inputs
(coefficients e0..e7, comma separated) and the exact value (Python fractions; the doubling
rule of formulas.py, written again here so that sympy and mpmath are not needed).
A person can check a row on a calculator. No code of the crate is used.
Run from the repository root: python3 -I tools/oracle/gen_expressions.py
"""

import hashlib
import pathlib
import random
from fractions import Fraction

ROOT = pathlib.Path(__file__).resolve().parent.parent.parent
OUT = ROOT / "docs" / "expressions-for-hand-check.tsv"
GAMMAS = [-1, -1, -1]  # the octonions: three doublings with gamma -1
SOURCES = ["tools/oracle/gen_expressions.py", "docs/expressions-for-hand-check.tsv"]

class ExpressionRandom(random.Random):
    """Reproducible input samples for exact arithmetic, with no security use."""


def conj_v(x: list) -> list:
    """Return the conjugate: e_0 kept, every other coefficient negated."""
    return [x[0]] + [-t for t in x[1:]]


def mul_o(g: list, a: list, b: list) -> list:
    """Return a b by the doubling rule (a, b)(c, d) = (a c + g d* b, d a + b c*)."""
    if not g:
        return [a[0] * b[0]]
    h = len(a) // 2
    p, q, r, s = a[:h], a[h:], b[:h], b[h:]
    ac, db = mul_o(g[:-1], p, r), mul_o(g[:-1], conj_v(s), q)
    da, bc = mul_o(g[:-1], s, p), mul_o(g[:-1], q, conj_v(r))
    return [x + g[-1] * y for x, y in zip(ac, db, strict=True)] + [
        x + y for x, y in zip(da, bc, strict=True)
    ]


# Expressions as nested tuples: ("x", k), ("*", a, b), ("+", a, b), ("-", a, b), ("neg", a),
# ("conj", a), ("inv", a).
X0, X1, X2 = ("x", 0), ("x", 1), ("x", 2)
SHAPES = [
    ("*", ("*", X0, X1), X2),
    ("*", X0, ("*", X1, X2)),
    ("-", ("*", ("*", X0, X1), X2), ("*", X0, ("*", X1, X2))),
    ("*", ("conj", X0), X1),
    ("*", X0, ("conj", X1)),
    ("+", ("*", X0, X1), ("*", X1, X0)),
    ("-", ("*", X0, X1), ("*", X1, X0)),
    ("*", ("*", X0, X0), X1),
    ("*", ("neg", X0), ("*", X1, X2)),
    ("*", ("*", X0, X1), ("conj", X2)),
    ("*", ("inv", X0), ("*", X0, X1)),
    ("*", ("*", X1, X0), ("inv", X0)),
    ("+", X0, ("*", X1, X2)),
    ("-", ("*", X0, ("*", X1, X2)), X2),
    ("*", ("*", ("*", X0, X1), X2), X0),
]


def text(e: tuple) -> str:
    """Write an expression in the text form with a bracket around every binary operand."""
    kind = e[0]
    if kind == "x":
        return f"x{e[1]}"
    if kind == "neg":
        inner = text(e[1])
        return "-" + (f"({inner})" if e[1][0] in "*+-" else inner)
    if kind in ("conj", "inv"):
        return f"{kind}({text(e[1])})"
    parts = [(f"({text(s)})" if s[0] in "*+-" else text(s)) for s in e[1:]]
    return kind.join(parts)


def value(e: tuple, xs: list) -> list:
    """Evaluate with the doubling rule (route O)."""
    kind = e[0]
    if kind == "x":
        return xs[e[1]]
    if kind == "neg":
        return [-t for t in value(e[1], xs)]
    if kind == "conj":
        return conj_v(value(e[1], xs))
    if kind == "inv":
        a = value(e[1], xs)
        n = sum(t * t for t in a)
        return [t / n for t in conj_v(a)]
    a, b = value(e[1], xs), value(e[2], xs)
    if kind == "*":
        return mul_o(GAMMAS, a, b)
    return [p + q if kind == "+" else p - q for p, q in zip(a, b, strict=True)]


def show(v: list) -> str:
    """Write coefficients comma separated; a fraction as n/d."""
    return ",".join(str(t) if Fraction(t).denominator == 1 else f"{t.numerator}/{t.denominator}"
                    for t in map(Fraction, v))


def main() -> None:
    """Write the table and its MANIFEST lines."""
    rng = ExpressionRandom(20261223)
    rows = []
    for i in range(30):
        shape = SHAPES[i % len(SHAPES)]
        while True:
            xs = [[Fraction(rng.randint(-3, 3)) for _ in range(8)] for _ in range(3)]
            if all(any(t != 0 for t in x) for x in xs):
                break
        rows.append((f"e{i + 1:02d}", text(shape), *[show(x) for x in xs], show(value(shape, xs))))
    lines = ["# generator: tools/oracle/gen_expressions.py octonions e0..e7; exact values",
             "id\texpression\tx0\tx1\tx2\tvalue"]
    lines += ["\t".join(r) for r in rows]
    OUT.write_text("\n".join(lines) + "\n", encoding="utf-8")
    manifest = ROOT / "tests" / "fixtures" / "MANIFEST"
    kept = [ln for ln in manifest.read_text(encoding="utf-8").splitlines()
            if not any(ln.endswith(s) for s in SOURCES)]
    for rel in SOURCES:
        digest = hashlib.sha256((ROOT / rel).read_bytes()).hexdigest()
        kept.append(f"{digest}  0  {rel}")
    manifest.write_text("\n".join(kept) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
