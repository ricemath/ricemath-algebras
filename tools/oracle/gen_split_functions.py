"""Generate independent split-function values with --date YYYY-MM-DD."""
import argparse
import math
import pathlib
import platform
from collections.abc import Callable
from importlib import import_module
from importlib.metadata import PackageNotFoundError, version
from types import ModuleType

import numpy as np

try:
    mp = import_module("mpmath")
except ImportError as exc:
    msg = "split-function generation requires mpmath in the oracle environment"
    raise SystemExit(msg) from exc

Number = mp.mpf | np.floating | float
try:
    SYMPY_VERSION = version("sympy")
except PackageNotFoundError:
    SYMPY_VERSION = "not-installed (not used)"


def stable(fn: str, a: Number, b: Number, backend: ModuleType,
           cast: Callable[[Number], Number]) -> list[Number]:
    """Evaluate the stated method in mpmath or the target numpy float type."""
    if fn == "split_sqrt":
        r = cast(backend.sqrt(cast(a + b)) + backend.sqrt(cast(a - b)))
        return [cast(r * cast(0.5)), cast(b / r)] if r else [cast(0), cast(0)]
    if fn == "split_sin":
        return [cast(backend.sin(a) * backend.cos(b)),
                cast(backend.cos(a) * backend.sin(b))]
    return [cast(backend.cos(a) * backend.cos(b)),
            cast(-cast(backend.sin(a) * backend.sin(b)))]


def main() -> None:
    """Check independent routes and write the two assigned values.tsv-style files."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    target = pathlib.Path(__file__).resolve().parents[2] / "tests" / "data"
    target.mkdir(exist_ok=True)
    with mp.workdps(90):
        for dtype, suffix in ((np.float64, ""), (np.float32, "_f32")):
            info = np.finfo(dtype)
            big, small = (1e300, 1e-300) if dtype == np.float64 else (1e37, 1e-37)
            roots = [("inside", 5, 3),
                     ("near_null", 1, -(1 - 2**-20)), ("null_plus", 2, 2),
                     ("null_minus", 2, -2), ("zero", 0, 0),
                     ("big", big, big / 2), ("small", small, -small / 2),
                     ("outside", 1, 2),
                     ("sum_overflow", info.max, info.max),
                     ("difference_overflow", info.max, -info.max)]
            angles = [("zero", 0, 0), ("small", 1e-6, -2e-6), ("ordinary", 2, -1),
                      ("null", 3, 3), ("hundred", 100, -20), ("million", 1e6, -1e6)]
            lines = [(f"# gen_split_functions.py 1.0; date {args.date}; "
                      f"Python {platform.python_version()}"),
                     (f"# mpmath {mp.__version__}; numpy {np.__version__}; "
                      f"scipy {version('scipy')}; "
                      f"sympy {SYMPY_VERSION}"),
                     ("# O: stable; S: 90-digit null basis, relative 1e-40; "
                      "X: numpy null, 1e-9 max(1,|O|)"),
                     ("# |y-o|<=k eps scale; scale=max(|o|,MIN_POSITIVE); "
                      "k=2^n>=max(16,8*mirror_error)"),
                     "function\tcase\tsig\targs\terror\to\tscale\tk\tx"]
            for fn in ("split_sqrt", "split_sin", "split_cos"):
                for label, real, vector in (roots if fn == "split_sqrt" else angles) + [
                        ("nan_real", math.nan, 0), ("inf_vector", 0, math.inf)]:
                    a, b = dtype(real), dtype(vector)
                    prefix = [fn, label, "1:1", f"{float(a)!r};{float(b)!r}"]
                    error = "-"
                    if not (np.isfinite(a) and np.isfinite(b)):
                        error = "InvalidInput:z"
                    elif fn == "split_sqrt":
                        with np.errstate(over="ignore"):
                            if a < abs(b) or not (np.isfinite(a + b) and np.isfinite(a - b)):
                                error = "NoValue"
                    if error != "-":
                        lines.append("\t".join([*prefix, error, "-", "-", "-", "-"]))
                        continue
                    ma, mb = mp.mpf(float(a)), mp.mpf(float(b))
                    oracle = stable(fn, ma, mb, mp, mp.mpf)
                    # S and X evaluate the two idempotent coordinates independently of O.
                    routes = []
                    for backend, ca, cb in ((mp, ma, mb), (np, np.float64(a), np.float64(b))):
                        f = {"split_sqrt": backend.sqrt, "split_sin": backend.sin,
                             "split_cos": backend.cos}[fn]
                        plus, minus = f(ca + cb), f(ca - cb)
                        routes.append([(plus + minus) / 2, (plus - minus) / 2])
                    second, x = routes
                    if any(abs(o - s) > mp.mpf("1e-40") *
                           max(abs(o), mp.mpf(float(info.tiny)))
                           for o, s in zip(oracle, second, strict=True)):
                        msg = f"S disagreement: {fn} {label}"
                        raise ValueError(msg)
                    if any(abs(float(o) - v) > 1e-9 * max(1, abs(float(o)))
                           for o, v in zip(oracle, x, strict=True)):
                        msg = f"X disagreement: {fn} {label}"
                        raise ValueError(msg)
                    scales = [max(abs(float(o)), float(info.tiny)) for o in oracle]
                    mirror = stable(fn, a, b, np, dtype)
                    worst = max(float(abs(mp.mpf(float(y)) - o) / (float(info.eps) * scale))
                                for y, o, scale in zip(mirror, oracle, scales, strict=True))
                    k = 2**math.ceil(math.log2(max(16, 8 * worst)))
                    fields = [";".join(map(repr, map(float, values)))
                              for values in (oracle, scales, x)]
                    lines.append("\t".join([*prefix, "-", *fields[:2], str(k), fields[2]]))
            text = "\n".join(lines) + "\n"
            (target / f"split_functions{suffix}.tsv").write_text(text, encoding="utf-8")


if __name__ == "__main__":
    main()
