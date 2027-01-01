"""Generate fresh audit points from permitted independent repository oracles."""

import argparse
import cmath
import datetime as dt
import importlib.util
import math
import pathlib
import platform
import random
import sys
from collections import Counter
from fractions import Fraction
from types import ModuleType
from typing import Any, SupportsAbs

import mpmath as mp

ROOT = pathlib.Path(__file__).resolve().parents[2]


def load(name: str) -> ModuleType:
    """Import an oracle without invoking its file-writing entry point."""
    spec = importlib.util.spec_from_file_location(
        name, ROOT / "tools/oracle" / f"{name}.py"
    )
    assert spec is not None
    assert spec.loader is not None
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module


def key(row: list[str], cast: type) -> tuple:
    """Compare input tuples after rounding, including signature and argument boundaries."""

    def component(value: str) -> tuple:
        try:
            return ("number", float(cast(value)))
        except ValueError:
            return ("text", value)

    args = (
        tuple(tuple(component(v) for v in a.split(";")) for a in row[3].split("|"))
        if row[3] != "-"
        else ()
    )
    return row[0], row[2], args


def supplements(gf: ModuleType, dtype: str) -> list[list[str]]:
    """Draw new inputs for the modules added after the original oracle."""
    di, et, sf, mf, zd = (
        load(n)
        for n in (
            "gen_dual_inverse",
            "gen_element_trig",
            "gen_split_functions",
            "gen_moufang",
            "gen_zero_divisors",
        )
    )
    vf = gf.Values(dtype)
    mp = gf.mpmath
    rnd = gf.FixtureRandom(927413)
    for index in range(6):
        a, b = vf.ft(rnd.uniform(0.1, 0.8)), vf.ft(rnd.uniform(-2, 2))
        for fn in ("asin", "acos", "asinh", "acosh", "atanh", "expm1", "log1p"):
            av = a + vf.ft(1) if fn == "acosh" else a
            o, x = di.oracle(fn, mp.mpf(float(av)), mp.mpf(float(b)))
            name = {"expm1": "exp_m1", "log1p": "ln_1p"}.get(fn, fn)
            vf.value(
                gf.Row("dual_" + name, str(index), "-", [[av, b]]),
                o=o,
                x=x,
                scale=gf.scales_rel(vf, o),
                k=16,
            )
        for g in ([-1], [0], [1]):
            v = [mp.mpf(float(a)), mp.mpf(float(b))]
            for fn in ("sin", "cos", "sinh", "cosh"):
                o = et.closed(fn, g, v, mp)
                vf.value(
                    gf.Row(fn, str(index), gf.sig_field(g), [[a, b]]),
                    o=o,
                    x=et.reference(fn, g, v),
                    scale=[max(1, abs(t)) for t in o],
                    k=16,
                )
        for fn in ("split_sqrt", "split_sin", "split_cos"):
            av = vf.ft(3) + a if fn == "split_sqrt" else a
            o = sf.stable(fn, mp.mpf(float(av)), mp.mpf(float(b)), mp, mp.mpf)
            vf.value(
                gf.Row(fn, str(index), "-", [[av, b]]),
                o=o,
                scale=gf.scales_rel(vf, o),
                k=16,
            )
        g = [-1, -1, -1]
        vectors = [[rnd.randrange(-4, 5) for _ in range(8)] for _ in range(3)]
        for fn, o in mf.defects(mf.mul_o, g, *vectors).items():
            vf.value(
                gf.Row(fn, str(index), gf.sig_field(g), vectors),
                o=o,
                scale=[max(1, abs(t)) for t in o],
                k=64,
            )
        g = [rnd.choice([-1, 0, 1]) for _ in range(2)]
        a0, b0 = [[rnd.randrange(-3, 4) for _ in range(4)] for _ in range(2)]
        for fn, o in (
            ("left_mul_matrix", gf.fo.left_matrix(g, a0)),
            ("right_mul_matrix", gf.fo.right_matrix(g, a0)),
        ):
            vf.value(
                gf.Row(fn, str(index), gf.sig_field(g), [a0]),
                o=o,
                scale=[max(1, abs(t)) for t in o],
                k=16,
            )
        u, v = [[rnd.randrange(-3, 4) for _ in range(7)] for _ in range(2)]
        o = gf.fo.cross7(u, v)
        vf.value(
            gf.Row("cross7", str(index), "-", [u, v]),
            o=o,
            scale=[max(1, abs(t)) for t in o],
            k=16,
        )
        product = zd.vector_product(tuple(g), a0, b0)
        vf.value(
            gf.Row("is_zero_divisor_pair", str(index), gf.sig_field(g), [a0, b0]),
            o=[int(any(a0) and any(b0) and not any(product))],
            scale=[1],
            k=16,
        )
        n = 1 << len(g)
        units = [[int(i == j) for i in range(n)] for j in range(n)]
        table_o = [[zd.vector_product(tuple(g), a, b) for b in units] for a in units]
        table_x = [[zd.basis_sign(tuple(g), i, j) for j in range(n)] for i in range(n)]
        count = len(zd.search(tuple(g), table_o, table_x))
        vf.value(
            gf.Row("two_term_zero_divisors", str(index), gf.sig_field(g), []),
            o=[count],
            scale=[max(1, count)],
            k=16,
        )
    return vf.rows


def select(cast: type, candidates: list, dtype: str) -> list[str]:
    """Reject existing rounded inputs and retain three to six rows per function."""
    lines = []
    seen = set()
    for path in (ROOT / "tests/fixtures").glob("*.tsv"):
        for line in path.read_text().splitlines():
            if not line.startswith(("#", "function")):
                seen.add(key(line.split("\t"), cast))
    counts = Counter()
    for row in candidates:
        identity = key(row, cast)
        if row[4] != "-" or identity in seen or counts[row[0]] >= 6:
            continue
        seen.add(identity)
        counts[row[0]] += 1
        lines.append("\t".join([dtype, *row]))
    assert len(counts) == 55, sorted(counts)
    assert min(counts.values()) >= 3, counts
    return lines


INPUTS = ["a", "b", "c", "x", "y", "z", "q", "m", "u", "v", "p", "rho", "phi", "i", "j"]


def input_names(name: str, count: int) -> list[str]:
    """Name each API argument in its own column, in call order."""
    if name.startswith("dual_"):
        return ["x", "p"][:count]
    special = {
        "split_from_polar": ["rho", "phi"],
        "from_null_basis": ["p"],
        "cross7": ["u", "v"],
        "split_quaternion_from_matrix": ["m"],
        "split_quaternion_to_matrix": ["q"],
        "split_quaternion_kind": ["q"],
        "powf": ["a", "p"],
        "basis_product": ["i", "j"],
    }
    if name in special:
        return special[name]
    if name.startswith("moufang_"):
        return ["x", "y", "z"]
    if name.startswith("split_") or name == "to_null_basis":
        return ["z"]
    return ["a", "b", "c"][:count]


def separate(line: str) -> str:
    """Replace the packed argument field by individual named input columns."""
    dtype, name, case, sig, packed, *outputs = line.split("\t")
    args = packed.split("|") if packed != "-" else []
    fields = dict(zip(input_names(name, len(args)), args, strict=True))
    return "\t".join(
        [dtype, name, case, sig, *[fields.get(n, "-") for n in INPUTS], *outputs]
    )


def verification_points(gf: ModuleType, dtype: str) -> list[list[str]]:
    """Fresh independent quaternion X, split X, subnormal and q-transition values."""
    vf, mp = gf.Values(dtype), gf.mpmath
    for seed in range(3):
        a = [
            mp.mpf(float(vf.ft(t))) for t in (1.375 + seed / 8, 0.1875, -0.3125, 0.4375)
        ]
        b = [mp.mpf(float(vf.ft(t))) for t in (0.625, -0.375, 0.125, 0.25)]
        q = gf.sympy.Quaternion(*[gf.sympy.Rational(float(t)) for t in a])
        qb = gf.sympy.Quaternion(*[gf.sympy.Rational(float(t)) for t in b])
        log = gf.fo.ln_o([-1, -1], a)
        inverse = gf.inverse_o([-1, -1], a)
        for name, o, x, args in (
            ("mul", gf.fo.mul_o([-1, -1], a, b), q * qb, [a, b]),
            ("norm", [gf.fo.norm_o([-1, -1], a)], q.norm() ** 2, [a]),
            ("inverse", inverse, q.inverse(), [a]),
            ("exp", gf.fo.exp_o([-1, -1], a), q.exp(), [a]),
            ("ln", log, q.log(), [a]),
            (
                "powf",
                gf.fo.exp_o([-1, -1], [t / 2 for t in log]),
                (q.log() * gf.sympy.Rational(1, 2)).exp(),
                [a, [mp.mpf(".5")]],
            ),
        ):
            xs = (
                [float(t.evalf(30)) for t in (x.a, x.b, x.c, x.d)]
                if name != "norm"
                else [float(x)]
            )
            if name == "mul":
                scale, k = gf.absmul([-1, -1], a, b), 16
            elif name == "norm":
                scale, k = [sum(t * t for t in a)], 16
            elif name == "inverse":
                scale, k = [2 * abs(t) for t in o], 16
            elif name == "exp":
                scale, k = gf.exp_scale([-1, -1], a, o), 16
            elif name == "ln":
                scale, k = [max(1, abs(o[0])), *[abs(t) for t in o[1:]]], 16
            else:
                factor = max(abs(t) for t in o) * (
                    1 + mp.mpf(".5") * (1 + max(abs(t) for t in log))
                )
                scale, k = [max(abs(t), factor) for t in o], 16
            vf.value(
                gf.Row(name, f"quaternion_x_{seed}", "2:-1,-1", args),
                o=o,
                x=xs,
                scale=scale,
                k=k,
            )
    split_x(gf, vf)
    regime_points(gf, vf)
    domain_points(gf, vf)
    mixed_transition_points(gf, vf)
    real_boundary_points(gf, vf)
    return vf.rows


def split_x(gf: ModuleType, vf: ModuleType) -> None:
    """Compare stable split functions with scalar cmath null-coordinate values."""
    mp, sf = gf.mpmath, load("gen_split_functions")
    for name in ("split_sqrt", "split_sin", "split_cos"):
        for a0, b0 in ((2.375, 0.34375), (3.125, -0.28125), (1.625, 0.21875)):
            a, b = mp.mpf(a0), mp.mpf(b0)
            o = sf.stable(name, a, b, mp, mp.mpf)
            f = getattr(cmath, name.removeprefix("split_"))
            plus, minus = f(complex(float(a + b))), f(complex(float(a - b)))
            x = [(plus.real + minus.real) / 2, (plus.real - minus.real) / 2]
            vf.value(
                gf.Row(name, "null_x", "-", [[a, b]]),
                o=o,
                x=x,
                scale=gf.scales_rel(vf, o),
                k=16,
            )


def regime_points(gf: ModuleType, vf: ModuleType) -> None:
    """Evaluate rounded-input subnormal and near-zero vector regimes independently."""
    mp, et = gf.mpmath, load("gen_element_trig")
    # Rounded inputs define the oracle, especially for f32 cancellation around q=0.
    tiny = float(gf.np.nextafter(vf.ft(0), vf.ft(1)))
    for g in ([-1], [0], [1]):
        for vector in (tiny, float(vf.minpos), 0.0001, -0.0001):
            a = [mp.mpf(float(vf.ft(0.6875))), mp.mpf(float(vf.ft(vector)))]
            for name in ("exp", "ln", "powf", "sin", "cos", "sinh", "cosh"):
                args = [a]
                if name == "exp":
                    o = gf.fo.exp_o(g, a)
                    scale = gf.exp_scale(g, a, o)
                elif name in {"ln", "powf"}:
                    log = gf.fo.ln_o(g, a)
                    o = (
                        log
                        if name == "ln"
                        else gf.fo.exp_o(g, [t * mp.mpf("1.375") for t in log])
                    )
                    if name == "powf":
                        args.append([mp.mpf("1.375")])
                        factor = max(abs(t) for t in o) * (
                            1 + mp.mpf("1.375") * (1 + max(abs(t) for t in log))
                        )
                        scale = [max(abs(t), factor) for t in o]
                    else:
                        scale = [max(1, abs(o[0])), abs(o[1])]
                else:
                    o = et.closed(name, g, a, mp)
                    scale = [max(1, abs(t)) for t in o]
                vf.value(
                    gf.Row(name, "regime_subnormal", gf.sig_field(g), args),
                    o=o,
                    scale=scale,
                    k=16,
                )


def mixed_transition_points(gf: ModuleType, vf: ModuleType) -> None:
    """Approach a nonzero null vector from both q regimes at the same signature."""
    mp, np = gf.mpmath, gf.np
    et = load("gen_element_trig")
    g = [-1, 1]
    for second in (
        vf.ft(0.375),
        np.nextafter(vf.ft(0.375), vf.ft(0)),
        np.nextafter(vf.ft(0.375), vf.ft(1)),
    ):
        a = [mp.mpf(float(vf.ft(t))) for t in (1.6875, 0.375, second, 0)]
        for name in ("exp", "ln", "powf", "sin", "cos", "sinh", "cosh"):
            args = [a]
            if name == "exp":
                o = gf.fo.exp_o(g, a)
                scale = gf.exp_scale(g, a, o)
            elif name in {"ln", "powf"}:
                log = gf.fo.ln_o(g, a)
                o = (
                    log
                    if name == "ln"
                    else gf.fo.exp_o(g, [t * mp.mpf("1.375") for t in log])
                )
                if name == "powf":
                    args.append([mp.mpf("1.375")])
                    factor = max(abs(t) for t in o) * (
                        1 + mp.mpf("1.375") * (1 + max(abs(t) for t in log))
                    )
                    scale = [max(abs(t), factor) for t in o]
                else:
                    scale = [max(1, abs(o[0])), *[abs(t) for t in o[1:]]]
            else:
                o = et.closed(name, g, a, mp)
                scale = [max(1, abs(t)) for t in o]
            vf.value(
                gf.Row(name, "mixed_q_transition", gf.sig_field(g), args),
                o=o,
                scale=scale,
                k=16,
            )


def domain_points(gf: ModuleType, vf: ModuleType) -> None:
    """Probe exact domain ends, adjacent representable values, and finite extremes."""
    mp, np = gf.mpmath, gf.np
    tiny = float(np.nextafter(vf.ft(0), vf.ft(1)))
    functions = {
        "sin": mp.sin,
        "cos": mp.cos,
        "tan": mp.tan,
        "sinh": mp.sinh,
        "cosh": mp.cosh,
        "tanh": mp.tanh,
        "atan": mp.atan,
        "sqrt": mp.sqrt,
        "asin": mp.asin,
        "acos": mp.acos,
        "asinh": mp.asinh,
        "acosh": mp.acosh,
        "atanh": mp.atanh,
        "exp_m1": mp.expm1,
        "ln_1p": mp.log1p,
    }
    for name, function in functions.items():
        endpoints = {
            "sqrt": [0],
            "asin": [-1, 1],
            "acos": [-1, 1],
            "acosh": [1],
            "atanh": [-1, 1],
            "ln_1p": [-1],
        }.get(name, [])
        values = [0, -0.375, tiny, vf.minpos, vf.max]
        for end in endpoints:
            values.extend(
                [
                    end,
                    float(np.nextafter(vf.ft(end), vf.ft(-np.inf))),
                    float(np.nextafter(vf.ft(end), vf.ft(np.inf))),
                ]
            )
        for value in values:
            a, b = mp.mpf(float(vf.ft(value))), mp.mpf(".8125")
            args = [[a, b]]
            outside = (
                (name == "sqrt" and a <= 0)
                or (name in {"asin", "acos", "atanh"} and abs(a) >= 1)
                or (name == "acosh" and a <= 1)
                or (name == "ln_1p" and a <= -1)
            )
            if outside or (name in {"sinh", "cosh", "exp_m1"} and a > 10000):
                vf.error("dual_" + name, "domain_end", "-", args, "NoValue")
                continue
            o = [function(a), mp.diff(function, a, addprec=1200) * b]
            if any(not mp.isfinite(t) or abs(t) > vf.max for t in o):
                vf.error("dual_" + name, "domain_end", "-", args, "NoValue")
            else:
                vf.value(
                    gf.Row("dual_" + name, "domain_end", "-", args),
                    o=o,
                    scale=gf.scales_rel(vf, o),
                    k=16,
                )


def real_boundary_points(gf: ModuleType, vf: ModuleType) -> None:
    """Independent scalar references and exact domain/overflow variants at finite ends."""
    mp, np = gf.mpmath, gf.np
    tiny = float(np.nextafter(vf.ft(0), vf.ft(1)))
    for raw in (0, -0.375, tiny, vf.minpos, vf.max):
        a = mp.mpf(float(vf.ft(raw)))
        for name in (
            "mul",
            "conj",
            "norm",
            "inverse",
            "exp",
            "ln",
            "powf",
            "sin",
            "cos",
            "sinh",
            "cosh",
        ):
            args = [[a], [mp.mpf(1)]] if name == "mul" else [[a]]
            if name == "powf":
                args.append([mp.mpf("1.375")])
            outside = (
                (name in {"ln", "powf"} and a <= 0)
                or (name == "inverse" and (a == 0 or abs(1 / a) > vf.max))
                or (name in {"exp", "sinh", "cosh"} and a > mp.log(float(vf.max)))
            )
            if outside:
                vf.error(name, "real_boundary", "0:", args, "NoValue")
                continue
            functions = {
                "mul": lambda t: t,
                "conj": lambda t: t,
                "norm": lambda t: t * t,
                "inverse": lambda t: 1 / t,
                "exp": mp.exp,
                "ln": mp.log,
                "powf": lambda t: t ** mp.mpf("1.375"),
                "sin": mp.sin,
                "cos": mp.cos,
                "sinh": mp.sinh,
                "cosh": mp.cosh,
            }
            o = [functions[name](a)]
            if any(abs(t) > vf.max for t in o):
                vf.error(name, "real_boundary", "0:", args, "NoValue")
                continue
            scale = gf.exp_scale([], [a], o) if name == "exp" else gf.scales_rel(vf, o)
            if name == "ln":
                scale = [max(1, abs(o[0]))]
            if name == "powf":
                scale = [abs(o[0]) * (1 + mp.mpf("1.375") * (1 + abs(mp.log(a))))]
            if name == "inverse":
                scale = [2 * abs(o[0])]
            vf.value(gf.Row(name, "real_boundary", "0:", args), o=o, scale=scale, k=16)


def existing_keys(vf: ModuleType, candidates: list) -> set:
    """Retain rounded-input novelty against all original fixtures and candidates."""
    existing = {key(r, vf.ft) for r in candidates}
    for path in (ROOT / "tests/fixtures").glob("*.tsv"):
        for line in path.read_text().splitlines():
            if not line.startswith(("#", "function")):
                existing.add(key(line.split("\t"), vf.ft))
    return existing


class _Seeded(random.Random):
    """Seeded generator for reproducible audit points; not used for security."""


def _fmt(values: list) -> str:
    return ";".join(repr(float(v)) for v in values)


def _unit(v: list[Any]) -> list[Any]:
    n = mp.sqrt(sum(x * x for x in v))
    return [x / n for x in v]


def _qmul(a: list[Any], b: list[Any]) -> list[Any]:
    return [
        a[0] * b[0] - a[1] * b[1] - a[2] * b[2] - a[3] * b[3],
        a[0] * b[1] + a[1] * b[0] + a[2] * b[3] - a[3] * b[2],
        a[0] * b[2] - a[1] * b[3] + a[2] * b[0] + a[3] * b[1],
        a[0] * b[3] + a[1] * b[2] - a[2] * b[1] + a[3] * b[0],
    ]


def _axis_q(axis: list[Any], angle: float) -> list[Any]:
    n = _unit([mp.mpf(x) for x in axis])
    h = mp.mpf(angle) / 2
    return [mp.cos(h)] + [mp.sin(h) * x for x in n]


def _emit(
    rows: list[str], fn: str, case: str, cols: dict[str, str], o: list[Any]
) -> None:
    row = {"type": "added", "function": fn, "case": case, "sig": "-", "error": "-"}
    row.update(cols)
    row["o"] = _fmt(o)
    row["scale"] = ";".join(repr(float(max(1, abs(x)))) for x in o)
    row["k"] = "256"
    row["route_x"] = "-"
    names = [
        "type",
        "function",
        "case",
        "sig",
        *INPUTS,
        "error",
        "o",
        "scale",
        "k",
        "route_x",
    ]
    rows.append("\t".join(row.get(c, "-") for c in names))


def _vec(rnd: random.Random, n: int, lo: float = -3.0, hi: float = 3.0) -> list[float]:
    return [rnd.uniform(lo, hi) for _ in range(n)]


def _angle_rows(rnd: random.Random, rows: list[str], ang: float) -> None:
    axis = _vec(rnd, 3)
    q = _axis_q(axis, ang)
    _emit(rows, "from_axis_angle", "range", {"a": _fmt(axis), "b": repr(ang)}, q)
    qn = [float(x) for x in q]
    un = _unit([mp.mpf(x) for x in axis])
    if ang < math.pi:
        _emit(rows, "to_axis_angle", "range", {"a": _fmt(qn)}, [*un, ang])
        _emit(
            rows, "to_rotation_vector", "range", {"a": _fmt(qn)}, [x * ang for x in un]
        )
    r = [float(x) for x in _vec(rnd, 3, -1, 1)]
    v = _vec(rnd, 3)
    qq = [mp.mpf(x) for x in qn]
    w = _qmul(
        _qmul(qq, [mp.mpf(0)] + [mp.mpf(x) for x in v]), [qq[0], -qq[1], -qq[2], -qq[3]]
    )
    n2 = sum(x * x for x in qq)
    _emit(
        rows, "rotate", "range", {"a": _fmt(qn), "b": _fmt(v)}, [x / n2 for x in w[1:]]
    )
    _emit(rows, "rotation_to_matrix", "range", {"a": _fmt(qn)}, _matrix(qq))
    t = mp.sqrt(sum(mp.mpf(x) ** 2 for x in r))
    _emit(rows, "from_rotation_vector", "range", {"a": _fmt(r)}, _axis_q(r, t))


def _pair_rows(rnd: random.Random, rows: list[str]) -> None:
    a = [float(x) for x in _unit([mp.mpf(x) for x in _vec(rnd, 4)])]
    b = [float(x) for x in _unit([mp.mpf(x) for x in _vec(rnd, 4)])]
    d = sum(mp.mpf(x) * mp.mpf(y) for x, y in zip(a, b, strict=True))
    if d < 0:
        b = [-x for x in b]
        d = -d
    _emit(
        rows,
        "angle_between",
        "range",
        {"a": _fmt(a), "b": _fmt(b)},
        [2 * mp.acos(min(d, 1))],
    )
    ww = mp.acos(d)
    s = mp.sin(ww)
    for t in (0.0, 0.25, 0.5, 1.0):
        out = [
            (mp.sin((1 - t) * ww) * mp.mpf(x) + mp.sin(t * ww) * mp.mpf(y)) / s
            for x, y in zip(a, b, strict=True)
        ]
        _emit(rows, "slerp", "range", {"a": _fmt(a), "b": _fmt(b), "c": repr(t)}, out)


def _edge_rows(rnd: random.Random, rows: list[str]) -> None:
    for eps in (1e-5, 1e-3):
        a = [1.0, 0.0, 0.0, 0.0]
        b = [float(x) for x in _axis_q([1.0, 2.0, 2.0], eps)]
        _emit(rows, "angle_between", "near_equal", {"a": _fmt(a), "b": _fmt(b)}, [eps])
    for _ in range(10):
        ang3 = _vec(rnd, 3, -1.4, 1.4)
        axes = ([1, 0, 0], [0, 1, 0], [0, 0, 1])
        qx, qy, qz = (_axis_q(ax, g) for ax, g in zip(axes, ang3, strict=True))
        _emit(rows, "from_euler", "xyz", {"a": _fmt(ang3)}, _qmul(qz, _qmul(qy, qx)))


def added_points() -> list[str]:
    """Rows of type `added`: the rotation family, computed with mpmath at 50 digits.

    The bound of docs/rotation.md is 256 eps max(1, |reference|) per component.
    """
    rnd = _Seeded(20261226)
    rows: list[str] = []
    with mp.workdps(50):
        angles = [0.3, 1.1, 2.7, 3.1, 1e-9, math.pi - 1e-9, 1e-5]
        angles += [rnd.uniform(0.01, 3.1) for _ in range(12)]
        for ang in angles:
            _angle_rows(rnd, rows, ang)
        for _ in range(14):
            _pair_rows(rnd, rows)
        _edge_rows(rnd, rows)
    return rows + family_points()


def covariance_budget(
    rows: list[str], name: str, x: float, value: SupportsAbs[Any], cov: SupportsAbs[Any]
) -> None:
    """Record central-difference error for the two numerically differentiated APIs."""
    if name not in {"exp_u", "ln_u"}:
        return
    variance = mp.mpf("0.015625")
    f = mp.exp if name == "exp_u" else mp.log
    # Taylor's central-difference remainder is h^2 max|f'''|/6.
    # The roundoff reserve includes libm and rounded x +/- h,
    # followed by division by 2h. Squaring J amplifies its error.
    eps = mp.mpf(2) ** -52
    h = mp.mpf(6e-6 * max(1, x))
    if name == "exp_u":
        third = mp.exp(x + h)
        rounding = 32 * eps * third * max(1, x) / h
    else:
        third = 2 / (mp.mpf(x) - h) ** 3
        rounding = (
            32 * eps * max(1, abs(mp.log(x - h)), abs(mp.log(x + h)))
            + 4 * eps * max(1, x) / (x - h)
        ) / h
    delta = h * h * third / 6 + rounding
    derivative = abs(mp.diff(f, mp.mpf(x)))
    bound = variance * (2 * derivative * delta + delta * delta)
    bound += 16 * eps * max(1, abs(cov))
    fields = rows[-1].split("\t")
    fields[-3] = _fmt([max(1, abs(value)), bound / (256 * eps)])
    rows[-1] = "\t".join(fields)


def family_points() -> list[str]:
    """Independent fresh probes: exact Hamilton products and 50-digit derivatives.

    Integer and rational outputs are checked exactly. Rotation components use
    256 eps max(1, |o|). The exp/ln covariance budgets include central-difference
    truncation and cancellation, not just final arithmetic rounding.
    """
    rows: list[str] = []
    rnd = _Seeded(734019)
    with mp.workdps(50):
        for order in (
            "xyz",
            "xzy",
            "yxz",
            "yzx",
            "zxy",
            "zyx",
            "xyx",
            "xzx",
            "yxy",
            "yzy",
            "zxz",
            "zyz",
        ):
            angles = [rnd.uniform(-1, 1), rnd.uniform(0.2, 1.2), rnd.uniform(-1, 1)]
            q = [mp.mpf(1), mp.mpf(0), mp.mpf(0), mp.mpf(0)]
            for letter, angle in zip(order, angles, strict=True):
                axis = [int(letter == c) for c in "xyz"]
                q = _qmul(_axis_q(axis, angle), q)
            _emit(rows, "euler_all", order, {"a": _fmt(angles)}, q)
        for i in range(4):
            a = [rnd.randrange(-8, 9) for _ in range(4)]
            b = [rnd.randrange(1, 7) for _ in range(4)]
            for name in ("exact_mul", "interval_mul"):
                _emit(rows, name, str(i), {"a": _fmt(a), "b": _fmt(b)}, _qmul(a, b))
            da, db = [[2 * x for x in v] for v in (a, b)]
            _emit(
                rows,
                "hurwitz_mul",
                str(i),
                {"a": _fmt(da), "b": _fmt(db)},
                [x // 2 for x in _qmul(da, db)],
            )
            x, y = rnd.uniform(0.5, 2), rnd.uniform(0.5, 2)
            variance = mp.mpf("0.015625")
            functions = {
                "mul_u": lambda t, y=y: t * y,
                "div_right_u": lambda t, y=y: t / y,
                "div_left_u": lambda t, y=y: t / y,
                "inverse_u": lambda t: 1 / t,
                "norm_u": lambda t: t * t,
                "exp_u": mp.exp,
                "ln_u": mp.log,
            }
            for name, f in functions.items():
                value = f(mp.mpf(x))
                cov = mp.diff(f, mp.mpf(x)) ** 2 * variance
                _emit(rows, name, str(i), {"a": repr(x), "b": repr(y)}, [value, cov])
                covariance_budget(rows, name, x, value, cov)
            q1 = [float(t) for t in _unit([mp.mpf(v) for v in a])]
            q2 = [float(t) for t in _unit([mp.mpf(v) for v in b])]
            mat = mp.matrix(4)
            for r in range(4):
                for c in range(4):
                    mat[r, c] = mp.mpf(q1[r]) * q1[c] + 2 * mp.mpf(q2[r]) * q2[c]
            _, eigenvectors = mp.eigsy(mat)
            _emit(
                rows,
                "mean_rotation",
                str(i),
                {"a": _fmt(q1), "b": _fmt(q2)},
                [eigenvectors[r, 3] for r in range(4)],
            )
            f = Fraction(rnd.randrange(20, 90), rnd.randrange(3, 20))
            g = Fraction(rnd.randrange(20, 90), rnd.randrange(3, 20))
            h = f / g
            _emit(
                rows,
                "big_quotient",
                str(i),
                {
                    "a": _fmt([f.numerator, f.denominator]),
                    "b": _fmt([g.numerator, g.denominator]),
                },
                [h.numerator, h.denominator],
            )
        for n in range(1, 9):
            count = math.comb(2 * (n - 1), n - 1) // n
            _emit(rows, "expression_count", str(n), {"a": str(n)}, [count])
    return [line.replace("added\t", "family\t", 1) for line in rows]


def _matrix(q: list[Any]) -> list[Any]:
    n = sum(x * x for x in q)
    w, x, y, z = (a for a in q)
    return [
        (w * w + x * x - y * y - z * z) / n,
        2 * (x * y - w * z) / n,
        2 * (x * z + w * y) / n,
        2 * (x * y + w * z) / n,
        (w * w - x * x + y * y - z * z) / n,
        2 * (y * z - w * x) / n,
        2 * (x * z - w * y) / n,
        2 * (y * z + w * x) / n,
        (w * w - x * x - y * y + z * z) / n,
    ]


def main() -> None:
    """Write only fresh rows, with bounds inherited from the original generators."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", default=dt.datetime.now(dt.UTC).date().isoformat())
    parser.add_argument("--upstream-src", type=pathlib.Path)
    parser.add_argument(
        "--added-only",
        action="store_true",
        help="keep the rows of the earlier check and replace only the rows of type added",
    )
    args = parser.parse_args()
    if args.upstream_src is not None:
        parser.error(
            "PROVENANCE.md permits upstream documentation and values, not source code"
        )
    if args.added_only:
        destination = ROOT / "tests/sverif/generated/fresh_points.tsv"
        old = destination.read_text().splitlines()
        kept = [
            line for line in old[1:] if not line.startswith(("added\t", "family\t"))
        ]
        head = (
            f"# generator: tools/sverif/fresh_points.py 4.0 {args.date} "
            f"Python {platform.python_version()} mpmath {mp.__version__} "
            "(added/family: mpmath 50 digits or exact integers; "
            "core rows: generator 2.0 of 2026-12-06)"
        )
        destination.write_text("\n".join([head, *kept, *added_points()]) + "\n")
        return
    gf = load("gen_fixtures")
    lines = [
        (
            f"# generator: tools/sverif/fresh_points.py 4.0 {args.date} "
            f"Python {platform.python_version()} mpmath {gf.mpmath.__version__} "
            f"numpy {gf.np.__version__} scipy {gf.scipy.__version__} sympy {gf.sympy.__version__}"
        ),
        "\t".join(
            [
                "type",
                "function",
                "case",
                "sig",
                *INPUTS,
                "error",
                "o",
                "scale",
                "k",
                "route_x",
            ]
        ),
    ]
    lines.insert(
        1,
        "# |y-o| <= k eps scale; original PLAN scales and k retained; "
        "new rows k=16; X: sympy Quaternion or cmath null coordinates; "
        "errors name the exact variant/argument; inputs rounded before oracle",
    )
    for dtype in ("f64", "f32"):
        vf, rnd = gf.Values(dtype), gf.FixtureRandom(927413)
        with gf.mpmath.workdps(90):
            for build in (
                gf.float_core,
                gf.float_division,
                gf.float_exp_log,
                gf.float_split,
                gf.float_split_quaternion,
                gf.float_dual,
            ):
                build(vf, rnd)
            extra = supplements(gf, dtype)
        candidates = vf.rows + extra
        for i, j in ((1, 2), (2, 3), (3, 1)):
            sign, index = gf.fo.basis_product_o([0, 1, -1, 0, 1], i, j)
            candidates.append(
                [
                    "basis_product",
                    "new",
                    "5:0,1,-1,0,1",
                    f"{i}|{j}",
                    "-",
                    f"{sign};{index}",
                    "1;1",
                    "16",
                    "-",
                ]
            )
        # Property inputs differ by signature only; retain signatures absent from fixtures below.
        for g in ([0, 1, -1, 0, 1], [1, 0, 1, -1, 0], [0, -1, 0, 1, -1]):
            props = gf.fo.props_o(g)
            for fn, value in props.items():
                candidates.append(
                    [
                        fn,
                        "new_signature",
                        gf.sig_field(g),
                        "-",
                        "-",
                        str(int(value)),
                        "1",
                        "16",
                        "-",
                    ]
                )
        lines.extend(separate(line) for line in select(vf.ft, candidates, dtype))
        existing = existing_keys(vf, candidates)
        with gf.mpmath.workdps(90):
            extra = verification_points(gf, dtype)
        for row in extra:
            identity = key(row, vf.ft)
            if identity not in existing:
                existing.add(identity)
                lines.append(separate("\t".join([dtype, *row])))
    destination = ROOT / "tests/sverif/generated/fresh_points.tsv"
    lines.extend(added_points())
    destination.write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    main()
