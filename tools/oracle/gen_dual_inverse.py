"""Generate dual inverse fixtures: closed derivatives O, numerical differentiation X."""
import argparse
import math
import pathlib
import platform
from importlib import import_module
from importlib.metadata import PackageNotFoundError, version

import numpy as np

mp = import_module("mpmath")
try:
    SYMPY_VERSION = version("sympy")
except PackageNotFoundError:
    SYMPY_VERSION = "not-installed (not used)"


def mirror(fn: str, a: np.floating, b: np.floating) -> list[np.floating]:
    """Evaluate the Rust operation order in the target numpy type."""
    cast = type(a)
    one, two = cast(1), cast(2)
    t = abs(a)
    if fn in {"asin", "acos"}:
        r = np.sqrt((one - a) * (one + a))
        return [np.arctan2(a, r), b / r] if fn == "asin" else [np.arctan2(r, a), -(b / r)]
    if fn == "asinh":
        h = np.hypot(one, t)
        v = (np.log(t) + np.log(two) if t > one / np.sqrt(cast(np.finfo(cast).eps))
             else np.log1p(t + t * (t / (one + h))))
        return [-v if a < 0 else v, b / h]
    if fn == "acosh":
        if a > one / np.sqrt(cast(np.finfo(cast).eps)):
            s = one / a
            return [np.log(a) + np.log(two), (b / a) / np.sqrt((one - s) * (one + s))]
        u = a - one
        r = np.sqrt(u) * np.sqrt(a + one)
        return [np.log1p(u + r), b / r]
    if fn == "atanh":
        return [np.arctanh(a), (b / (one + t)) / (one - t)]
    return [np.expm1(a), b * np.exp(a)] if fn == "expm1" else [np.log1p(a), b / (one + a)]


def oracle(fn: str, a: object, b: object) -> tuple[list[object], list[object]]:
    """Compare closed derivatives with independent mpmath numerical differentiation."""
    f = getattr(mp, fn)
    d = {"asin": lambda: 1 / mp.sqrt(1 - a*a), "acos": lambda: -1 / mp.sqrt(1 - a*a),
         "asinh": lambda: 1 / mp.sqrt(1 + a*a), "acosh": lambda: 1 / mp.sqrt(a*a - 1),
         "atanh": lambda: 1 / (1 - a*a), "expm1": lambda: mp.exp(a),
         "log1p": lambda: 1 / (1 + a)}[fn]()
    o, x = [f(a), b*d], [f(a), b*mp.diff(f, a, h=max(1, abs(a))*mp.mpf("1e-30"))]
    if any(abs(v - w) > mp.mpf("1e-40") * max(abs(v), mp.mpf("1e-1000"))
           for v, w in zip(o, x, strict=True)):
        msg = f"O/X disagreement: {fn} {a} {b}"
        raise ValueError(msg)
    return o, x


def rows(dtype: type[np.floating], date: str) -> list[str]:
    """Make finite, boundary, large and invalid-input rows for one float type."""
    info = np.finfo(dtype)
    big = 1e300 if dtype == np.float64 else 1e30
    edge = 1 - 2**-20
    circular = [-edge, -0.5, -1e-8, 0, 1e-8, 0.5, edge]
    cases = {"asin": circular, "acos": circular, "atanh": circular,
             "asinh": [-big, -2, -0.5, -1e-8, 0, 1e-8, 0.5, 2, big],
             "acosh": [1 + 2**-20, 1.5, 2, 10, 1e8, big],
             "expm1": [-20, -2, -0.5, -1e-8, 0, 1e-8, 0.5, 20],
             "log1p": [-edge, -0.5, -1e-8, 0, 1e-8, 0.5, 20]}
    lines = [f"# gen_dual_inverse.py 1.0; date {date}; Python {platform.python_version()}",
             (f"# mpmath {mp.__version__}; numpy {np.__version__}; "
              f"scipy {version('scipy')}; sympy {SYMPY_VERSION}"),
             "# O closed derivatives, X mp.diff at 60 digits; disagreement <= 1e-40 relative",
             "# |y-o|<=k eps scale; scale=max(|o|,MIN_POSITIVE); k=2^n>=max(16,8*mirror_error)",
             "# function\tcase\tsig\targs\terror\to\tscale\tk\tx"]
    for fn, values in cases.items():
        name = {"expm1": "exp_m1", "log1p": "ln_1p"}.get(fn, fn)
        bad = ([-1, 1, -2, 2, -1.01, 1.01] if fn in {"asin", "acos", "atanh"}
               else [-2, -1, 0, 0.5, 1, 1 - 2**-20] if fn == "acosh"
               else [-1, -2, -1.01] if fn == "log1p" else [])
        inputs = [(a, b, "-") for a in values for b in (0, 1, -2.5)]
        inputs += [(a, 0, "NoValue") for a in bad]
        inputs += [(math.nan, 0, "InvalidInput:x"), (math.inf, 0, "InvalidInput:x"),
                   (0, math.nan, "InvalidInput:x"), (0, -math.inf, "InvalidInput:x")]
        for i, (av, bv, error) in enumerate(inputs):
            a, b = dtype(av), dtype(bv)
            prefix = [f"dual_{name}", str(i), "1:0", f"{float(a)!r};{float(b)!r}", error]
            if error != "-":
                lines.append("\t".join([*prefix, "-", "-", "-", "-"]))
                continue
            o, x = oracle(fn, mp.mpf(float(a)), mp.mpf(float(b)))
            scales = [max(abs(v), mp.mpf(float(info.tiny))) for v in o]
            units = max(abs(mp.mpf(float(v)) - w) / (float(info.eps)*s)
                        for v, w, s in zip(mirror(fn, a, b), o, scales, strict=True))
            k = 2**max(4, math.ceil(math.log2(max(1, float(8*units)))))
            lines.append("\t".join([*prefix, encode(o), encode(scales), str(k), encode(x)]))
    return lines


def encode(vs: list[object]) -> str:
    """Serialize values computed by the independent oracle."""
    return ";".join(repr(float(v)) for v in vs)


def main() -> None:
    """Write only the two assigned data files from independently checked values."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    with mp.workdps(60):
        for dtype, suffix in ((np.float64, ""), (np.float32, "_f32")):
            folder = pathlib.Path(__file__).resolve().parents[2] / "tests" / "data"
            path = folder / f"dual_inverse{suffix}.tsv"
            path.write_text("\n".join(rows(dtype, args.date)) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
