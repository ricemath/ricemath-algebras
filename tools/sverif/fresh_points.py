"""Generate fresh audit points from permitted independent repository oracles."""

import argparse
import importlib.util
import pathlib
import sys
from collections import Counter
from itertools import combinations, product
from types import ModuleType

ROOT = pathlib.Path(__file__).resolve().parents[2]


def load(name: str) -> ModuleType:
    """Import an oracle without invoking its file-writing entry point."""
    spec = importlib.util.spec_from_file_location(name, ROOT / "tools/oracle" / f"{name}.py")
    assert spec is not None
    assert spec.loader is not None
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module


def key(row: list[str], cast: type) -> tuple:
    """Compare input tuples after rounding, including signature and argument boundaries."""
    args = tuple(tuple(float(cast(v)) for v in a.split(";"))
                 for a in row[3].split("|")) if row[3] != "-" else ()
    return row[0], row[2], args


def count_pairs(zd: ModuleType, g: list[int]) -> int:
    """Count zero products by independent sign-table cancellation."""
    count = 0
    pairs = list(combinations(range(1 << len(g)), 2))
    for (i, j), (k, last), s, t in product(pairs, pairs, (-1, 1), (-1, 1)):
        terms = [(i ^ k, zd.basis_sign(tuple(g), i, k)),
                 (i ^ last, t * zd.basis_sign(tuple(g), i, last)),
                 (j ^ k, s * zd.basis_sign(tuple(g), j, k)),
                 (j ^ last, s*t*zd.basis_sign(tuple(g), j, last))]
        count += all(sum(v for r, v in terms if r == q) == 0 for q, _ in terms)
    return count


def supplements(gf: ModuleType, dtype: str) -> list[list[str]]:
    """Draw new inputs for the modules added after the original oracle."""
    di, et, sf, mf, zd = (load(n) for n in ("gen_dual_inverse", "gen_element_trig",
                                          "gen_split_functions", "gen_moufang",
                                          "gen_zero_divisors"))
    vf = gf.Values(dtype)
    mp = gf.mpmath
    rnd = gf.FixtureRandom(927413)
    for index in range(6):
        a, b = vf.ft(rnd.uniform(0.1, 0.8)), vf.ft(rnd.uniform(-2, 2))
        for fn in ("asin", "acos", "asinh", "acosh", "atanh", "expm1", "log1p"):
            av = a + vf.ft(1) if fn == "acosh" else a
            o, x = di.oracle(fn, mp.mpf(float(av)), mp.mpf(float(b)))
            name = {"expm1": "exp_m1", "log1p": "ln_1p"}.get(fn, fn)
            vf.value(gf.Row("dual_" + name, str(index), "-", [[av, b]]),
                     o=o, x=x, scale=gf.scales_rel(vf, o), k=16)
        for g in ([-1], [0], [1]):
            v = [mp.mpf(float(a)), mp.mpf(float(b))]
            for fn in ("sin", "cos", "sinh", "cosh"):
                o = et.closed(fn, g, v, mp)
                vf.value(gf.Row(fn, str(index), gf.sig_field(g), [[a, b]]),
                         o=o, x=et.reference(fn, g, v), scale=[max(1, abs(t)) for t in o], k=16)
        for fn in ("split_sqrt", "split_sin", "split_cos"):
            av = vf.ft(3) + a if fn == "split_sqrt" else a
            o = sf.stable(fn, mp.mpf(float(av)), mp.mpf(float(b)), mp, mp.mpf)
            vf.value(gf.Row(fn, str(index), "-", [[av, b]]), o=o,
                     scale=gf.scales_rel(vf, o), k=16)
        g = [-1, -1, -1]
        vectors = [[rnd.randrange(-4, 5) for _ in range(8)] for _ in range(3)]
        for fn, o in mf.defects(mf.mul_o, g, *vectors).items():
            vf.value(gf.Row(fn, str(index), gf.sig_field(g), vectors),
                     o=o, scale=[max(1, abs(t)) for t in o], k=64)
        g = [rnd.choice([-1, 0, 1]) for _ in range(2)]
        a0, b0 = [[rnd.randrange(-3, 4) for _ in range(4)] for _ in range(2)]
        for fn, o in (("left_mul_matrix", gf.fo.left_matrix(g, a0)),
                      ("right_mul_matrix", gf.fo.right_matrix(g, a0))):
            vf.value(gf.Row(fn, str(index), gf.sig_field(g), [a0]),
                     o=o, scale=[max(1, abs(t)) for t in o], k=16)
        u, v = [[rnd.randrange(-3, 4) for _ in range(7)] for _ in range(2)]
        o = gf.fo.cross7(u, v)
        vf.value(gf.Row("cross7", str(index), "-", [u, v]),
                 o=o, scale=[max(1, abs(t)) for t in o], k=16)
        product = zd.vector_product(tuple(g), a0, b0)
        vf.value(gf.Row("is_zero_divisor_pair", str(index), gf.sig_field(g), [a0, b0]),
                 o=[int(any(a0) and any(b0) and not any(product))], scale=[1], k=16)
        count = count_pairs(zd, g)
        vf.value(gf.Row("two_term_zero_divisors", str(index), gf.sig_field(g), []),
                 o=[count], scale=[max(1, count)], k=16)
    return vf.rows


def select(vf: object, candidates: list, dtype: str) -> list[str]:
    """Reject existing rounded inputs and retain three to six rows per function."""
    lines = []
    seen = set()
    for path in (ROOT / "tests/fixtures").glob("*.tsv"):
        for line in path.read_text().splitlines():
            if not line.startswith(("#", "function")):
                seen.add(key(line.split("\t"), vf.ft))
    counts = Counter()
    for row in candidates:
        identity = key(row, vf.ft)
        if row[4] != "-" or identity in seen or counts[row[0]] >= 6:
            continue
        seen.add(identity)
        counts[row[0]] += 1
        lines.append("\t".join([dtype, *row]))
    assert len(counts) == 55, sorted(counts)
    assert min(counts.values()) >= 3, counts
    return lines


def main() -> None:
    """Write only fresh rows, with bounds inherited from the original generators."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    parser.add_argument("--upstream-src", type=pathlib.Path)
    args = parser.parse_args()
    if args.upstream_src is not None:
        parser.error("PROVENANCE.md permits upstream documentation and values, not source code")
    gf = load("gen_fixtures")
    lines = [(f"# generator: tools/sverif/fresh_points.py {args.date} "
             f"mpmath {gf.mpmath.__version__} upstream sympy {gf.sympy.__version__}"),
             "type\tfunction\tcase\tsig\targs\terror\to\tscale\tk\tx"]
    for dtype in ("f64", "f32"):
        vf, rnd = gf.Values(dtype), gf.FixtureRandom(927413)
        with gf.mpmath.workdps(90):
            for build in (gf.float_core, gf.float_division, gf.float_exp_log,
                          gf.float_split, gf.float_split_quaternion, gf.float_dual):
                build(vf, rnd)
            extra = supplements(gf, dtype)
        candidates = vf.rows + extra
        for i, j in ((1, 2), (2, 3), (3, 1)):
            sign, index = gf.fo.basis_product_o([0, 1, -1, 0, 1], i, j)
            candidates.append(["basis_product", "new", "5:0,1,-1,0,1", f"{i}|{j}", "-",
                               f"{sign};{index}", "1;1", "16", "-"])
        # Property inputs differ by signature only; retain signatures absent from fixtures below.
        for g in ([0, 1, -1, 0, 1], [1, 0, 1, -1, 0], [0, -1, 0, 1, -1]):
            props = gf.fo.props_o(g)
            for fn, value in props.items():
                candidates.append([fn, "new_signature", gf.sig_field(g), "-", "-",
                                   str(int(value)), "1", "16", "-"])
        lines.extend(select(vf, candidates, dtype))
    destination = ROOT / "tests/sverif/generated/fresh_points.tsv"
    destination.write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    main()
