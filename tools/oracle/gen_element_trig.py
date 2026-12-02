"""Generate element trigonometric references; --date YYYY-MM-DD is required."""
import argparse
import math
import pathlib
import platform
from importlib import import_module
from importlib.metadata import distributions, version
from types import ModuleType

import numpy as np

mp = import_module("mpmath")
SYMPY_VERSION = next((d.version for d in distributions() if d.name == "sympy"), "not-installed")


def basis(g: list[int], i: int, j: int) -> int:
    """Basis sign from (a,b)(c,d)=(ac+g conjugate(d)b,da+b conjugate(c))."""
    if not g:
        return 1
    h = 1 << (len(g) - 1)
    low_i, low_j = i % h, j % h
    if i < h:
        return basis(g[:-1], low_i, low_j) if j < h else basis(g[:-1], low_j, low_i)
    return ((-1 if low_j else 1) * basis(g[:-1], low_i, low_j) if j < h else
            g[-1] * (-1 if low_j else 1) * basis(g[:-1], low_j, low_i))


def closed(fn: str, g: list[int], a: list, backend: ModuleType) -> list:
    """Evaluate O or the target-type mirror in the documented operation order."""
    cast = type(a[0])
    m = max(abs(v) for v in a[1:])
    e = math.frexp(float(m))[1] - 1 if m else 0
    u = [cast(backend.ldexp(v, -e)) for v in a[1:]]
    q = sum((cast(cast(math.prod(-v for k, v in enumerate(g) if i & (1 << k))) * cast(v * v))
             for i, v in enumerate(u, 1)), cast(0))
    hyper = fn in {"sinh", "cosh"}
    sr, cr = (backend.sinh(a[0]), backend.cosh(a[0])) if hyper else (
        backend.sin(a[0]), backend.cos(a[0]))
    real, derivative = (sr, cr) if fn in {"sin", "sinh"} else (cr, sr if hyper else -sr)
    c = s = cast(1)
    if q:
        t = cast(backend.ldexp(backend.sqrt(abs(q)), e))
        c, s = (backend.cosh(t), cast(backend.sinh(t) / t)) if (q > 0) != hyper else (
            backend.cos(t), cast(backend.sin(t) / t))
    return [cast(real * c), *[cast(derivative * cast(s * v)) for v in a[1:]]]


def reference(fn: str, g: list[int], a: list) -> list:
    """Route X applies matrix functions of left multiplication to the identity."""
    n = len(a)
    matrix = mp.matrix([[basis(g, i ^ j, j) * a[i ^ j] for j in range(n)]
                        for i in range(n)])
    if fn in {"sin", "cos"}:
        result = getattr(mp, fn + "m")(matrix)
    else:
        result = (mp.expm(matrix) + (1 if fn == "cosh" else -1) * mp.expm(-matrix)) / 2
    return [mp.re(result[i, 0]) for i in range(n)]


def generate(dtype: type, date: str) -> list[str]:
    """Generate seven signatures, null/small/huge vectors and input errors."""
    signatures = [[-1], [-1, -1], [-1] * 3, [-1] * 4, [1], [-1, 1], [0]]
    cases = [(f"unit{i}", g, [0.3] + [(-1)**j * 0.2 for j in range(1, 1 << len(g))])
             for i, g in enumerate(signatures)]
    cases += [("small", [-1], [1e-6, -2e-6]), ("null", [-1, 1], [0.3, 0.5, 0.5, 0]),
              ("huge", [-1, -1], [0, np.finfo(dtype).max, np.finfo(dtype).max, 0]),
              ("nan", [-1], [math.nan, 0]), ("length", [-1], [0]),
              ("out", [-1], [0, 0])]
    lines = [f"# gen_element_trig.py 1.0; date {date}; Python {platform.python_version()}",
             (f"# mpmath {mp.__version__}; numpy {np.__version__}; "
              f"scipy {version('scipy')}; sympy {SYMPY_VERSION}"),
             "# O: 60-digit closed forms; X: matrix functions, agreement 1e-40 max(1,|O|)",
             "# |y-o|<=k eps scale; scale=max(1,|O|); k=power of two >=max(16,8*mirror_error)",
             "function\tcase\tsig\targs\terror\to\tscale\tk\tx"]
    for fn in ("sin", "cos", "sinh", "cosh"):
        for label, g, raw in cases:
            if fn != "sin" and label in {"small", "null", "nan", "length", "out"}:
                continue
            a = [dtype(v) for v in raw]
            prefix = [fn, label, f"{len(g)}:" + ",".join(map(str, g)),
                      ";".join(repr(float(v)) for v in a)]
            error = {"nan": "InvalidInput:a", "length": "InvalidInput:a",
                     "out": "InvalidInput:out", "huge": "NoValue"}.get(label, "-")
            if error != "-":
                lines.append("\t".join([*prefix, error, "-", "-", "-", "-"]))
                continue
            exact = [mp.mpf(float(v)) for v in a]
            o, x = closed(fn, g, exact, mp), reference(fn, g, exact)
            scales = [max(mp.mpf(1), abs(v)) for v in o]
            if any(abs(v - w) > mp.mpf("1e-40") * s for v, w, s in zip(o, x, scales, strict=True)):
                msg = f"independent routes disagree: {fn} {label}"
                raise ArithmeticError(msg)
            mirror = closed(fn, g, a, np)
            units = max(abs(mp.mpf(float(v)) - w) / s / float(np.finfo(dtype).eps)
                        for v, w, s in zip(mirror, o, scales, strict=True))
            k = 2 ** math.ceil(math.log2(max(16, float(8 * units))))
            fields = [";".join(repr(float(v)) for v in values) for values in (o, scales, x)]
            lines.append("\t".join([*prefix, "-", fields[0], fields[1], str(k), fields[2]]))
    return lines


def main() -> None:
    """Write only the two assigned reference files."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    target = pathlib.Path(__file__).resolve().parents[2] / "tests" / "data"
    with mp.workdps(60):
        for dtype, suffix in ((np.float64, ""), (np.float32, "_f32")):
            (target / f"element_trig{suffix}.tsv").write_text(
                "\n".join(generate(dtype, parser.parse_args().date)) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
