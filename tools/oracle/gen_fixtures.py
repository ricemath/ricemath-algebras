"""Make the fixtures of ricemath-algebras: exact.tsv, values.tsv, values_f32.tsv and MANIFEST.

Run from the repository root: nice -n 10 python3 -I tools/oracle/gen_fixtures.py --date D.
Every value comes from tools/oracle/formulas.py (route O), is checked against a second method
(route S) and, where a library has the function, against it (route X). The generator stops
when two routes differ. The tolerance factor k of a float row comes from a stated error bound
(sums of products) or from the float mirror of tools/oracle/mirror.py (transcendental
functions). No code of the crate is used.
"""

from __future__ import annotations

import argparse
import cmath
import hashlib
import importlib.util
import math
import pathlib
import platform
import random
import sys
from dataclasses import dataclass
from fractions import Fraction
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from collections.abc import Sequence
    from types import ModuleType

try:
    import mpmath
    import numpy as np
    import scipy
    import sympy
except ImportError as exc:
    msg = "fixture generation requires mpmath, numpy, scipy and sympy"
    raise SystemExit(msg) from exc

HERE = pathlib.Path(__file__).resolve().parent


def _load(name: str) -> ModuleType:
    """Load a module of tools/oracle by its path (python3 -I does not add the script folder)."""
    spec = importlib.util.spec_from_file_location(name, HERE / f"{name}.py")
    if spec is None or spec.loader is None:
        msg = f"cannot load {name}"
        raise SystemExit(msg)
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module


fo = _load("formulas")
mi = _load("mirror")

Number = int | float | Fraction | mpmath.mpf


@dataclass(frozen=True)
class Row:
    """Identify a fixture case and its argument groups."""

    fn: str
    case: str
    sig: str
    args: Sequence[Sequence[Number]]


class FixtureRandom(random.Random):
    """Use a reproducible PRNG stream for fixtures, never for security tokens."""


VERSION = "1.0"
ROOT = pathlib.Path(__file__).resolve().parent.parent.parent
FIX = ROOT / "tests" / "fixtures"
I64_MAX = 2**63 - 1
I64_MIN = -(2**63)

SIGS = {
    "real": [],
    "complex": [-1],
    "dual": [0],
    "split_complex": [1],
    "quaternion": [-1, -1],
    "split_quaternion": [-1, 1],
    "dual_complex": [-1, 0],
    "octonion": [-1, -1, -1],
    "split_octonion": [-1, -1, 1],
    "sedenion": [-1, -1, -1, -1],
    "mixed4": [1, 0, -1, 1],
    "std5": [-1] * 5,
    "mixed6": [1, -1, 0, 1, -1, 1],
}
CORE = list(SIGS)
TRANS = [
    "real",
    "complex",
    "dual",
    "split_complex",
    "quaternion",
    "split_quaternion",
    "dual_complex",
    "octonion",
    "split_octonion",
    "sedenion",
]
TYPES = {
    "f64": (np.float64, 2.0**-52, sys.float_info.min, sys.float_info.max),
    "f32": (np.float32, 2.0**-23, 2.0**-126, float(np.finfo(np.float32).max)),
}


def sig_field(g: Sequence[int]) -> str:
    """Return the signature field m:g1,g2,..."""
    return f"{len(g)}:" + ",".join(str(t) for t in g)


def fmt_int(v: Number) -> str:
    """Return an exact value as an integer text."""
    assert v == int(v), v
    return str(int(v))


def pow2ceil(x: Number) -> int:
    """Return the smallest power of two >= x."""
    return 1 << max(0, math.ceil(math.log2(max(x, 1))))


# ---------------------------------------------------------------- exact rows
class Exact:
    """Collects the rows of exact.tsv."""

    def __init__(self) -> None:
        """Start with no rows."""
        self.rows = []
        self.s_checks = 0

    def add(
        self,
        row: Row,
        o: Sequence[Number] | None = None,
        *,
        error: str = "-",
        x: Sequence[Number] | None = None,
    ) -> None:
        """Add one row; o and x are lists of integers (or None for an error row)."""
        fn, case, sig, args = row.fn, row.case, row.sig, row.args
        if args is None:
            msg = f"{fn} {case}: arguments are missing"
            raise SystemExit(msg)
        a = "|".join(";".join(fmt_int(t) for t in g) if g else "-" for g in args) or "-"
        if error != "-":
            self.rows.append([fn, case, sig, a, error, "-", "-"])
            return
        if o is None:
            msg = f"{fn} {case}: exact result is missing"
            raise SystemExit(msg)
        if any(not I64_MIN <= v <= I64_MAX for v in o) and fn != "basis_product":
            msg = f"{fn} {case}: o does not fit i64"
            raise SystemExit(msg)
        xs = "-" if x is None else ";".join(fmt_int(t) for t in x)
        if x is not None and list(x) != list(o):
            msg = f"{fn} {case}: route X {x} differs from O {o}"
            raise SystemExit(msg)
        self.rows.append([fn, case, sig, a, "-", ";".join(fmt_int(t) for t in o), xs])

    def same(self, fn: str, case: str, o: Sequence[Number], s: Sequence[Number]) -> None:
        """Stop when route S differs from route O."""
        self.s_checks += 1
        if list(o) != list(s):
            msg = f"{fn} {case}: route S {s} differs from O {o}"
            raise SystemExit(msg)


def rand_el(rnd: random.Random, n: int, lo: int = -9, hi: int = 9) -> list[int]:
    """Return a random integer element."""
    return [rnd.randint(lo, hi) for _ in range(n)]


def absmul(g: Sequence[int], a: Sequence[Number], b: Sequence[Number]) -> list[Number]:
    """Return the sums of |a_i b_j| per output index (s != 0)."""
    n = len(a)
    out = [0] * n
    for i in range(n):
        for j in range(n):
            if fo.sign_s(g, i, j):
                out[i ^ j] += abs(a[i]) * abs(b[j])
    return out


def fits_terms(g: Sequence[int], a: Sequence[Number], b: Sequence[Number]) -> bool:
    """Return True when every |a_i b_j| sum fits i64 (no intermediate overflow)."""
    return max(absmul(g, a, b)) <= I64_MAX


def exact_core(ex: Exact, rnd: random.Random) -> None:
    """Rows of basis_product, mul, conj and norm."""
    for name in CORE:
        g = SIGS[name]
        sf, n = sig_field(g), 1 << len(g)
        pairs = (
            [(i, j) for i in range(n) for j in range(n)]
            if n <= 8
            else [(rnd.randrange(n), rnd.randrange(n)) for _ in range(24)]
        )
        for i, j in pairs:
            o = fo.basis_product_o(g, i, j)
            ex.same("basis_product", name, o, (fo.sign_s(g, i, j), i ^ j))
            x = None
            if name == "quaternion":
                p = fo.quaternion_x(fo.unit(4, i), fo.unit(4, j))
                k = next(t for t in range(4) if p[t] != 0)
                x = [int(p[k]), k]
            ex.add(Row("basis_product", f"{name}_e{i}_e{j}", sf, [[i], [j]]), list(o), x=x)
        ex.add(Row("basis_product", f"{name}_i_out", sf, [[n], [0]]), error="InvalidInput:i")
        ex.add(Row("basis_product", f"{name}_j_out", sf, [[0], [n + 3]]), error="InvalidInput:j")
        cases = [(f"{name}_r{t}", rand_el(rnd, n), rand_el(rnd, n)) for t in range(3)]
        big = 2**62 // (n * n)
        cases.append((f"{name}_big", rand_el(rnd, n, -1, 1), [big] * n))
        for case, a, b in cases:
            fa, fb = [Fraction(t) for t in a], [Fraction(t) for t in b]
            o = fo.mul_o(g, fa, fb)
            ex.same("mul", case, o, fo.mul_s(g, a, b))
            assert fits_terms(g, a, b)
            x = None
            if name == "quaternion":
                x = fo.quaternion_x(fa, fb)
            elif name == "complex":
                z = complex(a[0], a[1]) * complex(b[0], b[1])
                x = [int(z.real), int(z.imag)]
            ex.add(Row("mul", case, sf, [a, b]), o, x=x)
            c = fo.conj_v(a)
            ex.add(Row("conj", case, sf, [a]), c)
            no = fo.norm_o(g, fa)
            ex.same("norm", case, [no], [fo.norm_s(g, a)])
            ex.add(Row("norm", case, sf, [a]), [no])
        # overflow: the result does not fit
        a = [I64_MAX // 2 + 1] + [0] * (n - 1)
        ex.add(Row("mul", f"{name}_overflow", sf, [a, [4] + [0] * (n - 1)]), error="NoValue")
        ex.add(Row("norm", f"{name}_overflow", sf, [[2**32] + [0] * (n - 1)]), error="NoValue")
        ex.add(Row("mul", f"{name}_short_a", sf, [[1] * (n + 1), [1] * n]), error="InvalidInput:a")
        ex.add(Row("mul", f"{name}_short_b", sf, [[1] * n, [1] * (2 * n)]), error="InvalidInput:b")
        if n > 1:
            ex.add(Row("conj", f"{name}_min", sf, [[0, I64_MIN] + [0] * (n - 2)]), error="NoValue")
        ex.add(Row("conj", f"{name}_len", sf, [[1] * (n + 2)]), error="InvalidInput:a")
        ex.add(Row("norm", f"{name}_len", sf, [[1] * (n + 1)]), error="InvalidInput:a")


def all_sigs(levels: int) -> list[list[int]]:
    """Return every gamma list of the given number of levels."""
    if levels == 0:
        return [[]]
    return [[*s, g] for s in all_sigs(levels - 1) for g in (-1, 0, 1)]


def exact_properties(ex: Exact) -> None:
    """Rows of the five properties."""
    sigs = [s for m in range(5) for s in all_sigs(m)]
    sigs += [SIGS["std5"], [-1, -1, -1, 1, 1], [0] * 5, SIGS["mixed6"], [-1] * 6]
    named = {tuple(v): k for k, v in SIGS.items()}
    for idx, g in enumerate(sigs):
        o = fo.props_o(g)
        s = fo.props_s(g, 1000 + idx)
        x = fo.props_x(g) if tuple(g) in named and len(g) <= 3 else None
        case = named.get(tuple(g), "g" + "".join({-1: "m", 0: "z", 1: "p"}[t] for t in g))
        for fn, v in o.items():
            # route S on random elements can miss a failure only with tiny probability; it
            # must agree here.
            ex.same(fn, case, [v], [s[fn]])
            ex.add(Row(fn, case, sig_field(g), []), [int(v)], x=None if x is None else [int(x[fn])])


def exact_brackets(ex: Exact, rnd: random.Random) -> None:
    """Rows of commutator and associator (i64)."""
    for name in CORE:
        g = SIGS[name]
        sf, n = sig_field(g), 1 << len(g)
        for t in range(2):
            a, b, c = rand_el(rnd, n), rand_el(rnd, n), rand_el(rnd, n)
            fa, fb, fc = ([Fraction(v) for v in e] for e in (a, b, c))
            o = fo.sub_v(fo.mul_o(g, fa, fb), fo.mul_o(g, fb, fa))
            ex.same("commutator", f"{name}_r{t}", o, fo.sub_v(fo.mul_s(g, a, b), fo.mul_s(g, b, a)))
            ex.add(Row("commutator", f"{name}_r{t}", sf, [a, b]), o)
            o = fo.sub_v(fo.mul_o(g, fo.mul_o(g, fa, fb), fc), fo.mul_o(g, fa, fo.mul_o(g, fb, fc)))
            s = fo.sub_v(fo.mul_s(g, fo.mul_s(g, a, b), c), fo.mul_s(g, a, fo.mul_s(g, b, c)))
            ex.same("associator", f"{name}_r{t}", o, s)
            ex.add(Row("associator", f"{name}_r{t}", sf, [a, b, c]), o)
        big = [2**40] + [0] * (n - 1)
        ex.add(
            Row("commutator", f"{name}_short", sf, [[1] * n, [1] * (n + 1)]), error="InvalidInput:b"
        )
        ex.add(
            Row("associator", f"{name}_short", sf, [[1] * n, [1] * n, [1] * (n + 1)]),
            error="InvalidInput:c",
        )
        ex.add(Row("associator", f"{name}_overflow", sf, [big, big, big]), error="NoValue")
        if n > 1:
            e1 = [0, 2**32] + [0] * (n - 2)
            e2 = [0] * n
            e2[n // 2] = 2**32
            if fo.sign_s(g, 1, n // 2) != fo.sign_s(g, n // 2, 1):
                ex.add(Row("commutator", f"{name}_overflow", sf, [e1, e2]), error="NoValue")


def exact_split_and_matrix(ex: Exact, rnd: random.Random) -> None:
    """Rows of to_null_basis, the split-quaternion functions, the matrices and cross7."""
    for t in range(8):
        z = rand_el(rnd, 2, -1000, 1000)
        ex.add(Row("to_null_basis", f"r{t}", "-", [z]), [z[0] + z[1], z[0] - z[1]])
    ex.add(Row("to_null_basis", "overflow", "-", [[I64_MAX, 1]]), error="NoValue")
    ex.add(Row("to_null_basis", "overflow_diff", "-", [[I64_MIN, 1]]), error="NoValue")
    g = SIGS["split_quaternion"]
    for t in range(10):
        q = rand_el(rnd, 4, -50, 50)
        m = fo.split_quaternion_matrix(q)
        # route S: the matrix map keeps products, and its determinant is the norm
        q2 = rand_el(rnd, 4, -50, 50)
        ex.same(
            "split_quaternion_to_matrix",
            f"r{t}",
            fo.matmul2(m, fo.split_quaternion_matrix(q2)),
            fo.split_quaternion_matrix(fo.mul_o(g, q, q2)),
        )
        ex.same(
            "split_quaternion_to_matrix",
            f"r{t}_det",
            [m[0] * m[3] - m[1] * m[2]],
            [fo.norm_s(g, q)],
        )
        ex.add(Row("split_quaternion_to_matrix", f"r{t}", "-", [q]), m)
        nv = fo.norm_s(g, [0, *q[1:]])
        ex.add(Row("split_quaternion_kind", f"r{t}", "-", [q]), [(nv > 0) - (nv < 0)])
    for case, q in [
        ("elliptic_i", [0, 1, 0, 0]),
        ("hyperbolic_j", [5, 0, 1, 0]),
        ("parabolic", [7, 1, 1, 0]),
        ("parabolic2", [0, 3, 0, 3]),
        ("real", [4, 0, 0, 0]),
    ]:
        nv = fo.norm_s(g, [0, *q[1:]])
        ex.add(Row("split_quaternion_kind", case, "-", [q]), [(nv > 0) - (nv < 0)])
        ex.add(Row("split_quaternion_to_matrix", case, "-", [q]), fo.split_quaternion_matrix(q))
    ex.add(
        Row("split_quaternion_to_matrix", "overflow", "-", [[I64_MAX, 0, 0, 1]]), error="NoValue"
    )
    ex.add(Row("split_quaternion_kind", "overflow", "-", [[0, 2**32, 0, 0]]), error="NoValue")
    for name in [
        "real",
        "complex",
        "dual",
        "split_complex",
        "quaternion",
        "split_quaternion",
        "octonion",
        "split_octonion",
        "sedenion",
        "mixed4",
        "std5",
        "mixed6",
    ]:
        gg = SIGS[name]
        n = 1 << len(gg)
        a = rand_el(rnd, n)
        lm, rm = (
            fo.left_matrix(gg, [Fraction(v) for v in a]),
            fo.right_matrix(gg, [Fraction(v) for v in a]),
        )
        y = rand_el(rnd, n)
        lay = [sum(lm[k * n + j] * y[j] for j in range(n)) for k in range(n)]
        ex.same("left_mul_matrix", name, lay, fo.mul_s(gg, a, y))
        ray = [sum(rm[k * n + j] * y[j] for j in range(n)) for k in range(n)]
        ex.same("right_mul_matrix", name, ray, fo.mul_s(gg, y, a))
        x = None
        if name == "quaternion":
            x = [
                v
                for k in range(4)
                for v in (
                    fo.quaternion_x([Fraction(t) for t in a], fo.unit(4, j))[k] for j in range(4)
                )
            ]
        ex.add(Row("left_mul_matrix", name, sig_field(gg), [a]), lm, x=x)
        ex.add(Row("right_mul_matrix", name, sig_field(gg), [a]), rm)
        if n > 1:
            ex.add(
                Row(
                    "left_mul_matrix", f"{name}_min", sig_field(gg), [[0, I64_MIN] + [0] * (n - 2)]
                ),
                error="NoValue",
            )
        ex.add(
            Row("right_mul_matrix", f"{name}_len", sig_field(gg), [[1] * (2 * n)]),
            error="InvalidInput:a",
        )
    for t in range(10):
        u, v = rand_el(rnd, 7), rand_el(rnd, 7)
        o = fo.cross7(u, v)
        # route S: orthogonal to u and v, and |u x v|^2 = |u|^2 |v|^2 - (u . v)^2
        dot = sum(p * q for p, q in zip(u, v, strict=True))
        ex.same(
            "cross7",
            f"r{t}",
            [
                sum(p * q for p, q in zip(o, u, strict=True)),
                sum(p * q for p, q in zip(o, v, strict=True)),
                sum(p * p for p in o),
            ],
            [0, 0, sum(p * p for p in u) * sum(p * p for p in v) - dot * dot],
        )
        ex.add(Row("cross7", f"r{t}", "-", [u, v]), o)
    ex.add(
        Row("cross7", "overflow", "-", [[2**40] + [0] * 6, [0, 2**40] + [0] * 5]), error="NoValue"
    )


# ---------------------------------------------------------------- float rows
class Values:
    """Collects the rows of one float file."""

    def __init__(self, tname: str) -> None:
        """Start the file of type tname (f64 or f32)."""
        self.tname = tname
        self.ft, self.eps, self.minpos, self.max = TYPES[tname]
        self.rows = []
        self.worst = {}

    def rep(self, v: Number) -> str:
        """Return the input value of this type as text (nearest value of the type)."""
        return repr(float(self.ft(v)))

    def conv(self, args: Sequence[Sequence[Number]]) -> list[list[float]] | None:
        """Return the inputs rounded to the type, as Fractions (None when not finite)."""
        out = []
        for g in args:
            gv = [float(self.ft(t)) for t in g]
            if any(not math.isfinite(t) for t in gv):
                return None
            out.append(gv)
        return out

    def args_field(self, args: Sequence[Sequence[Number]]) -> str:
        """Return the args field."""
        return "|".join(";".join(self.rep(t) for t in g) for g in args) or "-"

    def error(
        self, fn: str, case: str, sig: str, args: Sequence[Sequence[Number]], error: str
    ) -> None:
        """Add an error row (args may hold NaN)."""
        a = "|".join(
            ";".join(
                repr(float(self.ft(t))) if math.isfinite(t) else ("nan" if math.isnan(t) else "inf")
                for t in g
            )
            for g in args
        )
        self.rows.append([fn, case, sig, a, error, "-", "-", "-", "-"])

    def value(
        self,
        row: Row,
        *,
        o: Sequence[Number],
        scale: Sequence[Number],
        k: int,
        x: Sequence[Number] | None = None,
    ) -> None:
        """Add a value row: o exact (Fraction or mpf), scale per component, factor k."""
        fn, case, sig, args = row.fn, row.case, row.sig, row.args
        o = [float(t) for t in o]
        if any(not math.isfinite(t) or abs(t) > self.max for t in o):
            msg = f"{self.tname} {fn} {case}: o does not fit the type"
            raise SystemExit(msg)
        sc = [max(float(s), self.minpos) for s in scale]
        xs = "-" if x is None else ";".join(repr(float(t)) for t in x)
        self.rows.append(
            [
                fn,
                case,
                sig,
                self.args_field(args),
                "-",
                ";".join(repr(t) for t in o),
                ";".join(repr(t) for t in sc),
                str(k),
                xs,
            ]
        )


def frac_args(args: Sequence[Sequence[Number]]) -> list[list[Fraction]]:
    """Return the inputs as Fractions."""
    return [[Fraction(t) for t in g] for g in args]


def rand_f(rnd: random.Random, n: int, lo: float = -3.0, hi: float = 3.0) -> list[float]:
    """Return random floats rounded to 6 significant digits."""
    return [float(f"{rnd.uniform(lo, hi):.6g}") for _ in range(n)]


def float_core(vf: Values, rnd: random.Random) -> None:
    """Rows of mul, conj, norm, commutator and associator for one float type."""
    for name in CORE:
        g = SIGS[name]
        sf, n = sig_field(g), 1 << len(g)
        k_mul = pow2ceil(max(16, 2 * n))
        cases = [(f"{name}_r{t}", rand_f(rnd, n), rand_f(rnd, n), rand_f(rnd, n)) for t in range(3)]
        tiny = 1e-150 if vf.tname == "f64" else 1e-18
        huge = 1e150 if vf.tname == "f64" else 1e18
        cases.append(
            (f"{name}_tiny", [tiny * t for t in rand_f(rnd, n)], rand_f(rnd, n), rand_f(rnd, n))
        )
        cases.append(
            (f"{name}_huge", [huge * t for t in rand_f(rnd, n)], rand_f(rnd, n), rand_f(rnd, n))
        )
        for case, a0, b0, c0 in cases:
            a, b, c = frac_args(vf.conv([a0, b0, c0]))
            ab = fo.mul_o(g, a, b)
            vf.value(
                Row("mul", case, sf, [a, b]),
                o=ab,
                scale=absmul(g, a, b),
                k=k_mul,
                x=complex_x(name, a, b),
            )
            vf.value(Row("conj", case, sf, [a]), o=fo.conj_v(a), scale=[abs(t) for t in a], k=16)
            no = fo.norm_o(g, a)
            assert no == fo.norm_s(g, a)
            vf.value(
                Row("norm", case, sf, [a]),
                o=[no],
                scale=[sum(abs(fo.weight(g, i)) * a[i] ** 2 for i in range(n))],
                k=k_mul,
            )
            ba = fo.mul_o(g, b, a)
            sc = [p + q for p, q in zip(absmul(g, a, b), absmul(g, b, a), strict=True)]
            vf.value(
                Row("commutator", case, sf, [a, b]),
                o=fo.sub_v(ab, ba),
                scale=sc,
                k=pow2ceil(max(16, 4 * n)),
            )
            if case.endswith("huge"):
                continue
            o = fo.sub_v(fo.mul_o(g, ab, c), fo.mul_o(g, a, fo.mul_o(g, b, c)))
            aa, bb, cc = ([abs(t) for t in e] for e in (a, b, c))
            sc = [
                p + q
                for p, q in zip(
                    absmul(g, absmul(g, aa, bb), cc), absmul(g, aa, absmul(g, bb, cc)), strict=True
                )
            ]
            vf.value(
                Row("associator", case, sf, [a, b, c]), o=o, scale=sc, k=pow2ceil(max(16, 8 * n))
            )
        over = 1e200 if vf.tname == "f64" else 1e30
        vf.error(
            "mul",
            f"{name}_overflow",
            sf,
            [[over] + [0.0] * (n - 1), [over] + [0.0] * (n - 1)],
            "NoValue",
        )
        vf.error("norm", f"{name}_overflow", sf, [[over] * n], "NoValue")
        vf.error("mul", f"{name}_nan", sf, [[math.nan] * n, [1.0] * n], "InvalidInput:a")
        vf.error("conj", f"{name}_inf", sf, [[1.0] * (n - 1) + [math.inf]], "InvalidInput:a")
        vf.error("commutator", f"{name}_nan", sf, [[1.0] * n, [math.nan] * n], "InvalidInput:b")
        vf.error(
            "associator",
            f"{name}_nan",
            sf,
            [[1.0] * n, [1.0] * n, [math.nan] * n],
            "InvalidInput:c",
        )


def complex_x(name: str, a: Sequence[Number], b: Sequence[Number]) -> list[float] | None:
    """Return route X of a complex product (Python complex, double), else None."""
    if name != "complex":
        return None
    z = complex(float(a[0]), float(a[1])) * complex(float(b[0]), float(b[1]))
    return [z.real, z.imag]


def complex_inverse_x(name: str, a: Sequence[Number]) -> list[float] | None:
    """Return route X of a complex inverse (Python complex, double), else None."""
    if name != "complex":
        return None
    z = 1 / complex(float(a[0]), float(a[1]))
    return [z.real, z.imag]


def inverse_o(g: Sequence[int], a: Sequence[Number]) -> list[Number] | None:
    """Return a* / N(a) exactly, or None when N(a) = 0."""
    no = fo.norm_o(g, a)
    if no == 0:
        return None
    return [t / no for t in fo.conj_v(a)]


def kappa(g: Sequence[int], a: Sequence[Number]) -> Number:
    """Return the condition sum |w_i| a_i^2 / |N(a)|."""
    return sum(abs(fo.weight(g, i)) * a[i] ** 2 for i in range(len(a))) / abs(fo.norm_o(g, a))


def float_division(vf: Values, rnd: random.Random) -> None:
    """Rows of inverse, div_right and div_left."""
    for name in CORE:
        g = SIGS[name]
        sf, n = sig_field(g), 1 << len(g)
        cases = [(f"{name}_r{t}", rand_f(rnd, n), rand_f(rnd, n)) for t in range(3)]
        big = 1e200 if vf.tname == "f64" else 1e20
        small = 1e-200 if vf.tname == "f64" else 1e-20
        cases.append((f"{name}_big", [big * t for t in rand_f(rnd, n, 0.5, 1.0)], rand_f(rnd, n)))
        cases.append(
            (f"{name}_small", [small * t for t in rand_f(rnd, n, 0.5, 1.0)], rand_f(rnd, n))
        )
        for case, a0, b0 in cases:
            a, b = frac_args(vf.conv([a0, b0]))
            inv = inverse_o(g, a)
            if inv is None or kappa(g, a) > 64:
                continue
            ka = kappa(g, a)
            vf.value(
                Row("inverse", case, sf, [a]),
                o=inv,
                scale=[abs(t) * (ka + 1) for t in inv],
                k=pow2ceil(max(16, 4 * n)),
                x=complex_inverse_x(name, a),
            )
            invb = inverse_o(g, b)
            if invb is None or kappa(g, b) > 64 or case.endswith(("big", "small")):
                continue
            kb = kappa(g, b) + 2
            vf.value(
                Row("div_right", case, sf, [a, b]),
                o=fo.mul_o(g, a, invb),
                scale=[t * kb for t in absmul(g, a, invb)],
                k=pow2ceil(max(16, 8 * n)),
            )
            vf.value(
                Row("div_left", case, sf, [a, b]),
                o=fo.mul_o(g, invb, a),
                scale=[t * kb for t in absmul(g, invb, a)],
                k=pow2ceil(max(16, 8 * n)),
            )
        if n > 1:
            zd = [1.0] + [0.0] * (n - 1)
            zd[1] = 1.0
            if fo.norm_s(g, zd) == 0:
                vf.error("inverse", f"{name}_norm0", sf, [zd], "NoValue")
                vf.error("div_right", f"{name}_norm0", sf, [[1.0] * n, zd], "NoValue")
                vf.error("div_left", f"{name}_norm0", sf, [[1.0] * n, zd], "NoValue")
        vf.error("inverse", f"{name}_zero", sf, [[0.0] * n], "NoValue")
        vf.error("inverse", f"{name}_nan", sf, [[math.nan] * n], "InvalidInput:a")
        vf.error("div_right", f"{name}_len", sf, [[1.0] * n, [1.0] * (n + 1)], "InvalidInput:b")
        vf.error("div_left", f"{name}_nan", sf, [[math.nan] * n, [1.0] * n], "InvalidInput:a")
    tiny = 1e-310 if vf.tname == "f64" else 1e-40
    vf.error("inverse", "complex_result_overflow", sig_field([-1]), [[tiny, 0.0]], "NoValue")


def mirror_k(
    vf: Values, got: Sequence[Number] | None, o: Sequence[Number], scale: Sequence[Number]
) -> tuple[int, float]:
    """Return k from the mirror error in units of eps * scale_i."""
    if got is None:
        msg = "the mirror gives no value for a value row"
        raise SystemExit(msg)
    err = max(
        abs(mpmath.mpf(float(g)) - t) / (vf.eps * max(s, vf.minpos))
        for g, t, s in zip(got, o, scale, strict=True)
    )
    return pow2ceil(max(16, 8 * float(err))), float(err)


def scales_rel(vf: Values, o: Sequence[Number]) -> list[float]:
    """Return the relative scale max(|o_i|, MIN_POSITIVE) of each component."""
    return [max(abs(float(t)), vf.minpos) for t in o]


def exp_scale(g: Sequence[int], a: Sequence[Number], o: Sequence[Number]) -> list[Number]:
    """Return the per-component scale of exp (the stated error bound of PLAN.md)."""
    r, v = a[0], a[1:]
    q = sum(fo.weight(g, i + 1) * v[i] ** 2 for i in range(len(v)))
    t = mpmath.sqrt(abs(q))
    h = mpmath.cosh(t) if q < 0 else 1
    e = mpmath.exp(r)
    return [max(abs(o[0]), e * h * (2 + t))] + [
        max(abs(o[i + 1]), 2 * e * h * abs(v[i])) for i in range(len(v))
    ]


def float_exp_log(vf: Values, rnd: random.Random) -> None:
    """Rows of exp, ln and powf, in their original random-stream order."""
    for name in TRANS:
        float_exp(vf, rnd, name)
        float_ln(vf, rnd, name)
        float_powf(vf, rnd, name)


def check_exp_series(
    g: Sequence[int], case: str, a: Sequence[Fraction], o: Sequence[Number], am: Sequence[Number]
) -> None:
    """Check small exponential inputs by the independent power series route."""
    if max(abs(t) for t in am) < 8:
        with mpmath.workdps(fo.DPS_S):
            s = fo.exp_s(g, [mpmath.mpf(t.numerator) / t.denominator for t in a])
        if max(abs(p - q) for p, q in zip(o, s, strict=True)) > mpmath.mpf(10) ** -50 * max(
            1, *(abs(t) for t in o)
        ):
            msg = f"exp {case}: route S differs"
            raise SystemExit(msg)


def float_exp(vf: Values, rnd: random.Random, name: str) -> None:
    """Rows of exp."""
    ft = vf.ft
    g = SIGS[name]
    sf, n = sig_field(g), 1 << len(g)
    w = [fo.weight(g, i) for i in range(n)]
    cases = [(f"{name}_r{t}", rand_f(rnd, n, -2.0, 2.0)) for t in range(3)]
    cases.append((f"{name}_real", [0.75] + [0.0] * (n - 1)))
    if n > 1:
        cases.append((f"{name}_tiny_v", [0.5] + [1e-30 * t for t in rand_f(rnd, n - 1)]))
        cases.append((f"{name}_large_v", [0.25] + [40.0 * t for t in rand_f(rnd, n - 1)]))
    if name == "split_quaternion":
        cases.append(("split_quaternion_null_v", [0.5, 1.0, 1.0, 0.0]))
    if name == "dual_complex":
        cases.append(("dual_complex_null_v", [0.5, 0.0, 3.0, -2.0]))
    if vf.tname == "f64" and name in {"complex", "quaternion", "octonion"}:
        cases.append((f"{name}_huge_v", [0.0] + [1e170] + [0.0] * (n - 2)))
    for case, a0 in cases:
        conv = vf.conv([a0])
        if conv is None:
            continue
        (a,) = frac_args(conv)
        am = [mpmath.mpf(t.numerator) / t.denominator for t in a]
        with mpmath.workdps(fo.DPS_O):
            o = fo.exp_o(g, am)
            sc = exp_scale(g, am, o)
        if max(abs(float(t)) for t in o) > vf.max:
            continue
        check_exp_series(g, case, a, o, am)
        k, err = mirror_k(vf, mi.exp_m(ft, w, conv[0]), o, sc)
        vf.worst["exp"] = max(vf.worst.get("exp", 0), err)
        x = None
        if name == "complex":
            z = cmath.exp(complex(conv[0][0], conv[0][1]))
            x = [z.real, z.imag]
        vf.value(Row("exp", case, sf, [a]), o=o, scale=sc, k=k, x=x)
    vf.error("exp", f"{name}_overflow", sf, [[800.0] + [0.0] * (n - 1)], "NoValue")
    vf.error("exp", f"{name}_nan", sf, [[math.nan] * n], "InvalidInput:a")


def float_ln(vf: Values, rnd: random.Random, name: str) -> None:
    """Rows of ln."""
    ft = vf.ft
    g = SIGS[name]
    sf, n = sig_field(g), 1 << len(g)
    w = [fo.weight(g, i) for i in range(n)]
    lcases = [
        (f"{name}_r{t}", [rnd.uniform(1.0, 3.0), *rand_f(rnd, n - 1, -0.9, 0.9)]) for t in range(3)
    ]
    lcases[0] = (lcases[0][0], [float(f"{t:.6g}") for t in lcases[0][1]])
    lcases.append((f"{name}_near_one", [1.0 + 2.0**-20] + [2.0**-21] * (n - 1)))
    big = 1e200 if vf.tname == "f64" else 1e30
    lcases.append((f"{name}_big", [big] + [big * 0.5] * (n - 1)))
    lcases.append((f"{name}_small", [1e-200 if vf.tname == "f64" else 1e-30] * n))
    if name == "split_complex":
        lcases.append(("split_complex_near_null", [1.0, near_null(vf)]))
    if name == "quaternion":
        lcases.append(("quaternion_negative_r", [-2.0, 0.5, -0.25, 1.0]))
    if name == "complex":
        lcases.append(("complex_imaginary", [0.0, 2.0]))
    for case, a0 in lcases:
        conv = vf.conv([a0])
        if conv is None:
            continue
        (a,) = frac_args(conv)
        am = [mpmath.mpf(t.numerator) / t.denominator for t in a]
        with mpmath.workdps(fo.DPS_O):
            o = fo.ln_o(g, am)
        if o is None:
            vf.error("ln", case, sf, [conv[0]], "NoValue")
            continue
        with mpmath.workdps(fo.DPS_S):
            back = fo.exp_s(g, o) if max(abs(t) for t in o) < 50 else None
        if back is not None:
            rel = max(abs(p - q) for p, q in zip(back, am, strict=True)) / max(abs(t) for t in am)
            if rel > mpmath.mpf(10) ** -50:
                msg = f"ln {case}: exp(ln a) differs from a"
                raise SystemExit(msg)
        sc = [max(abs(o[0]), 1), *scales_rel(vf, o[1:])]
        k, err = mirror_k(vf, mi.ln_m(ft, w, conv[0]), o, sc)
        vf.worst["ln"] = max(vf.worst.get("ln", 0), err)
        x = None
        if name == "complex":
            z = cmath.log(complex(conv[0][0], conv[0][1]))
            x = [z.real, z.imag]
        vf.value(Row("ln", case, sf, [a]), o=o, scale=sc, k=k, x=x)
    vf.error("ln", f"{name}_zero", sf, [[0.0] * n], "NoValue")
    vf.error("ln", f"{name}_negative_real", sf, [[-1.0] + [0.0] * (n - 1)], "NoValue")
    vf.error("ln", f"{name}_inf", sf, [[math.inf] * n], "InvalidInput:a")


def float_powf(vf: Values, rnd: random.Random, name: str) -> None:
    """Rows of powf."""
    ft = vf.ft
    g = SIGS[name]
    sf, n = sig_field(g), 1 << len(g)
    w = [fo.weight(g, i) for i in range(n)]
    for t, p in enumerate([0.5, 2.0, 3.0, -1.0, 1.0 / 3.0, 2.5]):
        a0 = [rnd.uniform(0.5, 2.0), *rand_f(rnd, n - 1, -0.4, 0.4)]
        a0 = [float(f"{v:.6g}") for v in a0]
        conv = vf.conv([a0, [p]])
        a, pp = frac_args(conv)
        am = [mpmath.mpf(v.numerator) / v.denominator for v in a]
        pm = mpmath.mpf(pp[0].numerator) / pp[0].denominator
        with mpmath.workdps(fo.DPS_O):
            lg = fo.ln_o(g, am)
            o = fo.exp_o(g, [pm * v for v in lg])
        if pm == int(pm):
            pw = [mpmath.mpf(1)] + [mpmath.mpf(0)] * (n - 1)
            if pm < 0:
                with mpmath.workdps(fo.DPS_O):
                    nn = fo.norm_s(g, am)
                base = [v / nn for v in fo.conj_v(am)]
            else:
                base = am
            for _ in range(abs(int(pm))):
                pw = fo.mul_o(g, pw, base)
            if max(abs(u - v) for u, v in zip(pw, o, strict=True)) > mpmath.mpf(10) ** -45:
                msg = f"powf {name} p={p}: route S differs"
                raise SystemExit(msg)
        lmax = max(abs(v) for v in lg)
        f = max(abs(v) for v in o) * (1 + abs(pm) * (1 + lmax))
        sc = [max(abs(v), f) for v in o]
        k, err = mirror_k(vf, mi.powf_m(ft, w, conv[0], conv[1][0]), o, sc)
        vf.worst["powf"] = max(vf.worst.get("powf", 0), err)
        vf.value(Row("powf", f"{name}_p{t}", sf, [a, pp]), o=o, scale=sc, k=k)
    vf.error("powf", f"{name}_zero", sf, [[0.0] * n, [2.0]], "NoValue")
    vf.error("powf", f"{name}_p_nan", sf, [[1.0] * n, [math.nan]], "InvalidInput:p")


def near_null(vf: Values) -> float:
    """Return t < 1 near 1 whose square needs more bits than the type has (1 - t^2 cancels)."""
    return 1.0 - 2.0**-30 + 2.0**-50 if vf.tname == "f64" else 1.0 - 2.0**-12 + 2.0**-22


def float_split(vf: Values, rnd: random.Random) -> None:
    """Rows of the split functions, preserving the random-stream order."""
    float_split_polar(vf, rnd)
    float_split_from_polar(vf, rnd)
    float_null_basis(vf, rnd)
    float_split_quaternion(vf, rnd)


def float_split_polar(vf: Values, rnd: random.Random) -> None:
    """Rows of split_polar."""
    ft = vf.ft
    zs = [(f"r{t}", [rnd.uniform(1.0, 4.0), rnd.uniform(-0.9, 0.9)]) for t in range(6)]
    zs = [(c, [float(f"{v:.6g}") for v in z]) for c, z in zs]
    zs += [
        ("near_null", [1.0, near_null(vf)]),
        ("small_z1", [1.0, 1e-20]),
        ("z1_zero", [3.0, 0.0]),
        ("big", [1e30, -5e29]),
    ]
    for case, z0 in zs:
        conv = vf.conv([z0])
        (z,) = frac_args(conv)
        zm = [mpmath.mpf(t.numerator) / t.denominator for t in z]
        with mpmath.workdps(fo.DPS_O):
            o = [mpmath.sqrt(zm[0] ** 2 - zm[1] ** 2), mpmath.atanh(zm[1] / zm[0])]
            s = [
                mpmath.sqrt((zm[0] - zm[1]) * (zm[0] + zm[1])),
                mpmath.log((zm[0] + zm[1]) / (zm[0] - zm[1])) / 2,
            ]
        if max(abs(p - q) for p, q in zip(o, s, strict=True)) > mpmath.mpf(10) ** -50 * max(
            1, abs(o[0])
        ):
            msg = f"split_polar {case}: route S differs"
            raise SystemExit(msg)
        sc = scales_rel(vf, o)
        k, err = mirror_k(vf, mi.split_polar_m(ft, conv[0]), o, sc)
        vf.worst["split_polar"] = max(vf.worst.get("split_polar", 0), err)
        vf.value(Row("split_polar", case, "-", [z]), o=o, scale=sc, k=k)
    for case, z in [
        ("on_cone", [1.0, 1.0]),
        ("left", [-2.0, 0.5]),
        ("space_like", [1.0, 3.0]),
        ("zero", [0.0, 0.0]),
    ]:
        vf.error("split_polar", case, "-", [z], "NoValue")
    vf.error("split_polar", "nan", "-", [[math.nan, 0.0]], "InvalidInput:z")


def float_split_from_polar(vf: Values, rnd: random.Random) -> None:
    """Rows of split_from_polar."""
    ft = vf.ft
    ps = [(f"r{t}", [rnd.uniform(0.0, 3.0), rnd.uniform(-3.0, 3.0)]) for t in range(6)]
    ps = [(c, [float(f"{v:.6g}") for v in z]) for c, z in ps]
    ps += [
        ("phi_zero", [2.0, 0.0]),
        ("rho_zero", [0.0, 1.5]),
        ("phi_large", [1e-300 if vf.tname == "f64" else 1e-30, 60.0]),
    ]
    for case, p0 in ps:
        conv = vf.conv([[p0[0]], [p0[1]]])
        rho, phi = frac_args(conv)
        rm, pm = (
            mpmath.mpf(rho[0].numerator) / rho[0].denominator,
            mpmath.mpf(phi[0].numerator) / phi[0].denominator,
        )
        with mpmath.workdps(fo.DPS_O):
            o = [rm * mpmath.cosh(pm), rm * mpmath.sinh(pm)]
        if max(abs(float(t)) for t in o) > vf.max:
            continue
        sc = scales_rel(vf, o)
        k, err = mirror_k(vf, mi.split_from_polar_m(ft, conv[0][0], conv[1][0]), o, sc)
        vf.worst["split_from_polar"] = max(vf.worst.get("split_from_polar", 0), err)
        vf.value(Row("split_from_polar", case, "-", [rho, phi]), o=o, scale=sc, k=k)
    vf.error("split_from_polar", "overflow", "-", [[1.0], [800.0]], "NoValue")
    vf.error("split_from_polar", "rho_negative", "-", [[-1.0], [0.5]], "InvalidInput:rho")
    vf.error("split_from_polar", "phi_nan", "-", [[1.0], [math.nan]], "InvalidInput:phi")


def float_null_basis(vf: Values, rnd: random.Random) -> None:
    """Rows of both null-basis maps."""
    for t in range(6):
        p0 = rand_f(rnd, 2, -100.0, 100.0)
        (p,) = frac_args(vf.conv([p0]))
        o = [(p[0] + p[1]) / 2, (p[0] - p[1]) / 2]
        vf.value(
            Row("from_null_basis", f"r{t}", "-", [p]),
            o=o,
            scale=[(abs(p[0]) + abs(p[1])) / 2] * 2,
            k=16,
        )
    vf.error("from_null_basis", "nan", "-", [[1.0, math.nan]], "InvalidInput:p")
    for t in range(4):
        (z,) = frac_args(vf.conv([rand_f(rnd, 2, -100.0, 100.0)]))
        vf.value(
            Row("to_null_basis", f"r{t}", "-", [z]),
            o=[z[0] + z[1], z[0] - z[1]],
            scale=[abs(z[0]) + abs(z[1])] * 2,
            k=16,
        )
    vf.error("to_null_basis", "inf", "-", [[math.inf, 1.0]], "InvalidInput:z")
    vf.error("to_null_basis", "overflow", "-", [[vf.max, vf.max]], "NoValue")


def float_split_quaternion(vf: Values, rnd: random.Random) -> None:
    """Rows of the split-quaternion matrix maps and kind."""
    gq = SIGS["split_quaternion"]
    for t in range(4):
        (q,) = frac_args(vf.conv([rand_f(rnd, 4)]))
        sc = [abs(q[0]) + abs(q[3]), abs(q[1]) + abs(q[2])] * 2
        vf.value(
            Row("split_quaternion_to_matrix", f"r{t}", "-", [q]),
            o=fo.split_quaternion_matrix(q),
            scale=sc,
            k=16,
        )
        nv = fo.norm_s(gq, [0, *q[1:]])
        if abs(nv) > Fraction(1, 100):
            vf.value(
                Row("split_quaternion_kind", f"r{t}", "-", [q]),
                o=[(nv > 0) - (nv < 0)],
                scale=[1],
                k=16,
            )
    vf.error(
        "split_quaternion_to_matrix", "nan", "-", [[math.nan, 0.0, 0.0, 0.0]], "InvalidInput:q"
    )
    vf.error("split_quaternion_kind", "overflow", "-", [[0.0, vf.max, 0.0, 0.0]], "NoValue")
    for t in range(6):
        (q,) = frac_args(vf.conv([rand_f(rnd, 4)]))
        mm = [float(vf.ft(float(v))) for v in fo.split_quaternion_matrix(q)]
        mf = [Fraction(v) for v in mm]
        o = [(mf[0] + mf[3]) / 2, (mf[1] - mf[2]) / 2, (mf[1] + mf[2]) / 2, (mf[0] - mf[3]) / 2]
        assert fo.split_quaternion_matrix(o) == mf
        sc = [(abs(mf[0]) + abs(mf[3])) / 2, (abs(mf[1]) + abs(mf[2])) / 2] * 2
        vf.value(Row("split_quaternion_from_matrix", f"r{t}", "-", [mf]), o=o, scale=sc, k=16)
    vf.error(
        "split_quaternion_from_matrix", "inf", "-", [[1.0, 0.0, math.inf, 0.0]], "InvalidInput:m"
    )


DUALS = [
    "dual_sin",
    "dual_cos",
    "dual_tan",
    "dual_sinh",
    "dual_cosh",
    "dual_tanh",
    "dual_atan",
    "dual_sqrt",
    "dual_powf",
]


def float_dual(vf: Values, rnd: random.Random) -> None:
    """Rows of the nine dual-number functions."""
    ft = vf.ft
    f64 = vf.tname == "f64"
    hard = {
        "dual_tan": [("near_pole", [1.5707, 1.0])],
        "dual_tanh": [("large_a", [20.0 if f64 else 9.0, 1.0])],
        "dual_atan": [("large_a", [1e160 if f64 else 1e20, 1.0])],
        "dual_sin": [("large_a", [1e6, 0.5])],
        "dual_cos": [("zero", [0.0, 2.0])],
        "dual_sinh": [("large_a", [80.0, 1.0])],
        "dual_cosh": [("small_a", [1e-10, 1.0])],
        "dual_sqrt": [("tiny_a", [1e-300 if f64 else 1e-36, 1.0])],
        "dual_powf": [],
    }
    for fn in DUALS:
        cases = [
            (
                f"r{t}",
                [float(f"{rnd.uniform(0.1, 2.0):.6g}"), float(f"{rnd.uniform(-3.0, 3.0):.6g}")],
            )
            for t in range(5)
        ]
        cases.append(("b_zero", [0.7, 0.0]))
        cases += hard[fn]
        ps = [2.5, -0.5, 3.0, 0.25, 7.0, 1.0, 1.5] if fn == "dual_powf" else [None] * 9
        for (case, x0), p in zip(cases, ps, strict=False):
            conv = vf.conv([x0] + ([[p]] if p is not None else []))
            if conv is None:
                continue
            fa = frac_args(conv)
            xm = [mpmath.mpf(t.numerator) / t.denominator for t in fa[0]]
            pm = None if p is None else mpmath.mpf(fa[1][0].numerator) / fa[1][0].denominator
            with mpmath.workdps(fo.DPS_O):
                o = fo.dual_o(fn, xm[0], xm[1], pm)
            if o is None:
                continue
            if 1e-5 < abs(xm[0]) < 1e5:
                with mpmath.workdps(fo.DPS_S):
                    s = fo.dual_s(fn, xm[0], xm[1], pm)
                if max(abs(u - v) for u, v in zip(o, s, strict=True)) > mpmath.mpf(10) ** -40 * max(
                    1, *(abs(t) for t in o)
                ):
                    msg = f"{fn} {case}: route S differs"
                    raise SystemExit(msg)
            if max(abs(float(t)) for t in o) > vf.max:
                continue
            sc = scales_rel(vf, o)
            got = mi.dual_m(ft, fn, conv[0], None if p is None else conv[1][0])
            k, err = mirror_k(vf, got, o, sc)
            vf.worst[fn] = max(vf.worst.get(fn, 0), err)
            args = fa if p is not None else [fa[0]]
            vf.value(Row(fn, case if p is None else f"{case}_p{p}", "-", args), o=o, scale=sc, k=k)
        extra = [[2.0]] if fn == "dual_powf" else []
        vf.error(fn, "nan", "-", [[math.nan, 1.0], *extra], "InvalidInput:x")
    for case, x in [("zero", [0.0, 1.0]), ("negative", [-1.0, 1.0])]:
        vf.error("dual_sqrt", case, "-", [x], "NoValue")
        vf.error("dual_powf", case, "-", [x, [2.0]], "NoValue")
    vf.error("dual_powf", "p_inf", "-", [[1.0, 1.0], [math.inf]], "InvalidInput:p")
    vf.error("dual_sinh", "overflow", "-", [[800.0, 1.0]], "NoValue")


# ---------------------------------------------------------------- writing
def header(date: str) -> str:
    """Return the common first header line."""
    return (
        f"# generator: tools/oracle/gen_fixtures.py {VERSION}; python "
        f"{platform.python_version()}; mpmath {mpmath.__version__}; numpy {np.__version__}; "
        f"scipy {scipy.__version__}; sympy {sympy.__version__}; date {date}"
    )


def write_exact(ex: Exact, date: str) -> None:
    """Write exact.tsv."""
    lines = [
        header(date),
        (
            f"# file: exact values (i64 inputs) of every exact function of the plan; "
            f"{len(ex.rows)} rows"
        ),
        (
            "# sig: m:g1,...,gm (the gammas of Signature::new; '0:' the reals; '-': no signature);"
            " args: the inputs, '|' between arguments, ';' between coefficients ('-': none)"
        ),
        (
            "# error: '-' (a value), NoValue or InvalidInput:<name>; o: the route O values, exact"
            " integers (';' between them): an element as its coefficients, a matrix row-major,"
            " basis_product as s;k, a property as 1 (true) or 0 (false), a kind as -1, 0 or 1"
        ),
        (
            f"# route O check: the result equals o exactly. Route S (a second method: the basis sign"
            f" table, the norm weights, random elements, products of matrices) equals o in every row"
            f" where it ran ({ex.s_checks} checks)"
        ),
        (
            "# x (route X): sympy Quaternion and symbolic expansion, Python complex ('-': none);"
            " it equals o"
        ),
        "function\tcase\tsig\targs\terror\to\tx",
    ]
    lines += ["\t".join(r) for r in ex.rows]
    (FIX / "exact.tsv").write_text("\n".join(lines) + "\n", encoding="utf-8")


def write_values(vf: Values, date: str, name: str) -> None:
    """Write values.tsv or values_f32.tsv."""
    lines = [
        header(date),
        (
            f"# file: {vf.tname} values of the float functions; {len(vf.rows)} rows;"
            f" eps = {vf.eps!r}"
        ),
        (
            "# sig, args, error: as in exact.tsv; inputs are values of the type; o: route O (exact"
            " rationals, or mpmath at 60 digits) as the nearest binary64 values"
        ),
        (
            "# route O check: |y_i - o_i| <= k * eps * scale_i for each component i; scale: one"
            " value per component (the rule of each function is in PLAN.md, 'Tolerances')"
        ),
        (
            "# k: a stated bound (sums of products: the smallest power of two >= 2n, 4n or 8n, at"
            " least 16) or the smallest power of two >= 8 * (the largest error of the float mirror"
            " tools/oracle/mirror.py in units of eps * scale_i), at least 16"
        ),
        (
            "# x (route X): Python complex and cmath in double ('-': none); check"
            " |y_i - x_i| <= k * eps * scale_i + |x_i - o_i|"
        ),
        "function\tcase\tsig\targs\terror\to\tscale\tk\tx",
    ]
    lines += ["\t".join(r) for r in vf.rows]
    (FIX / name).write_text("\n".join(lines) + "\n", encoding="utf-8")


def write_manifest(counts: dict[str, int]) -> None:
    """Write MANIFEST."""
    lines = [
        (
            "# sha256 of each fixture file and of the generator sources; rows = data rows (0 for"
            " a source file). Written by tools/oracle/gen_fixtures.py; checked by"
            " tools/check_fixtures.py."
        )
    ]
    for rel, rows in [
        ("tests/fixtures/exact.tsv", counts["exact"]),
        ("tests/fixtures/values.tsv", counts["f64"]),
        ("tests/fixtures/values_f32.tsv", counts["f32"]),
        ("tools/oracle/formulas.py", 0),
        ("tools/oracle/mirror.py", 0),
        ("tools/oracle/gen_fixtures.py", 0),
    ]:
        d = hashlib.sha256((ROOT / rel).read_bytes()).hexdigest()
        lines.append(f"{d}  {rows}  {rel}")
    (FIX / "MANIFEST").write_text("\n".join(lines) + "\n", encoding="utf-8")


def main() -> None:
    """Make every fixture file."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--date", required=True)
    date = ap.parse_args().date
    mpmath.mp.dps = fo.DPS_O
    ex = Exact()
    rnd = FixtureRandom(20261201)
    exact_core(ex, rnd)
    exact_properties(ex)
    exact_brackets(ex, rnd)
    exact_split_and_matrix(ex, rnd)
    counts = {"exact": len(ex.rows)}
    write_exact(ex, date)
    for tname, fname in [("f64", "values.tsv"), ("f32", "values_f32.tsv")]:
        vf = Values(tname)
        rnd = FixtureRandom(7 if tname == "f64" else 11)
        float_core(vf, rnd)
        float_division(vf, rnd)
        float_exp_log(vf, rnd)
        float_split(vf, rnd)
        float_dual(vf, rnd)
        write_values(vf, date, fname)
        counts[tname] = len(vf.rows)
        print(
            tname,
            "rows",
            len(vf.rows),
            "worst mirror errors",
            {k: round(v, 2) for k, v in sorted(vf.worst.items())},
        )
    write_manifest(counts)
    print("exact rows", counts["exact"], "route S checks", ex.s_checks)


if __name__ == "__main__":
    main()
