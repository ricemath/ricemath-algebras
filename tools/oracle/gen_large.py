"""Generate exact references for src/large.rs (standard library only, exact Python integers).

Route O: the doubling rule (a, b)(c, d) = (a c + g d* b, d a + b c*) on whole vectors, written
here without any code of the crate. Writes tests/fixtures/large.tsv and its MANIFEST lines.
"""

import argparse
import hashlib
import pathlib
import platform

ROOT = pathlib.Path(__file__).resolve().parents[2]
FIX = ROOT / "tests" / "fixtures"


def conj(x: list[int]) -> list[int]:
    """Conjugate: part 0 stays, the other parts change sign."""
    return [x[0]] + [-v for v in x[1:]]


def prod(gam: list[int], x: list[int], y: list[int]) -> list[int]:
    """Product by the doubling rule; gam[k] is the gamma of level k + 1."""
    if len(x) == 1:
        return [x[0] * y[0]]
    h = len(x) // 2
    g = gam[len(gam) - 1]
    sub = gam[:-1]
    a, b, c, d = x[:h], x[h:], y[:h], y[h:]

    def cat(u: list[int], v: list[int]) -> list[int]:
        return [p + q for p, q in zip(u, v, strict=True)]

    def sc(u: list[int], k: int) -> list[int]:
        return [k * p for p in u]

    lo = cat(prod(sub, a, c), sc(prod(sub, conj(d), b), g))
    hi = cat(prod(sub, d, a), prod(sub, b, conj(c)))
    return lo + hi


def vec(n: int, state: list[int]) -> list[int]:
    """Deterministic integers in -9..9."""
    out = []
    for _ in range(n):
        state[0] = (state[0] * 6364136223846793005 + 1442695040888963407) % (1 << 64)
        out.append((state[0] >> 33) % 19 - 9)
    return out


def join(v: list[int]) -> str:
    """Space separated integers."""
    return " ".join(map(str, v))


def weights(gam: list[int]) -> list[int]:
    """Pairing weights: w_0 = (1), w_k = (w_(k-1), -g_k w_(k-1))."""
    w = [1]
    for g in gam:
        w = w + [-g * v for v in w]
    return w


def calls(gam: list[int], per: int) -> int:
    """Real multiplications of the commutator part of level len(gam)."""
    n = len(gam)
    if n < 2:
        return 0
    h = 1 << (n - 1)
    total = 6 * (h - 1) * per
    if n >= 3:
        child = 3 if per == 3 or gam[-1] < 0 else 1
        total += (2 if per == 3 or gam[-1] > 0 else 1) * calls(gam[:-1], child)
    return total


def work_len(n: int) -> int:
    """Length of the work slice (derived table of the doc of large_work_len)."""
    lv = n.bit_length() - 1
    if lv < 3:
        return 2 * n
    return 2 * n + 3 * n + sum(4 * (1 << (k - 1)) for k in range(3, lv))


def main() -> None:
    """Write the fixture and the MANIFEST lines of this generator."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    state = [20261225]
    rows = []
    for lv in range(1, 11):
        variants = {
            "minus": [-1] * lv,
            "plus": [1] * lv,
            "mixed": [(-1) ** ((state[0] >> (3 * k)) % 3 + k) for k in range(lv)],
        }
        for name, gam in variants.items():
            if lv == 10 and name != "minus":
                continue
            x, y = vec(1 << lv, state), vec(1 << lv, state)
            z = prod(gam, x, y)
            lv_s, g_s = str(lv), join(gam)
            rows.append("\t".join(["mul_large", lv_s, name, g_s, join(x), join(y), join(z)]))
            if lv <= 5:
                rows.extend(
                    "\t".join([fn, lv_s, name, g_s, join(x), join(y), join(z)])
                    for fn in ("mul_large_fast", "mul_large_direct")
                )
            if lv <= 6:
                cj = join(conj(x))
                rows.append("\t".join(["conj_large", lv_s, name, g_s, join(x), "-", cj]))
                nrm = sum(w * v * v for w, v in zip(weights(gam), x, strict=True))
                rows.append("\t".join(["norm_large", lv_s, name, g_s, join(x), "-", str(nrm)]))
            fast_count = 1 + 3 * ((1 << lv) - 1) + calls(gam, 1)
            rows.append(
                "\t".join(
                    ["large_fast_multiplication_count", lv_s, name, g_s, "-", "-", str(fast_count)]
                )
            )
            rows.append(
                "\t".join(
                    [
                        "large_multiplication_count",
                        lv_s,
                        name,
                        g_s,
                        "-",
                        "-",
                        str(fast_count if lv > 2 else 4**lv),
                    ]
                )
            )
    for lv in range(1, 13):
        wl = str(work_len(1 << lv))
        rows.append("\t".join(["large_work_len", str(lv), "-", "-", "-", "-", wl]))
    pyv = platform.python_version()
    head = [
        f"# generator: tools/oracle/gen_large.py version 1; Python {pyv}; date {args.date}",
        "# mpmath/numpy/scipy/sympy: not used; exact Python integers only.",
        "# O: vector doubling rule on whole vectors (no code of the crate). Bound: exact equality.",
        "function\tlevels\tvariant\tgammas\ta\tb\tproduct",
    ]
    path = FIX / "large.tsv"
    path.write_text("\n".join(head + rows) + "\n", encoding="utf-8")
    manifest = FIX / "MANIFEST"
    keep = [
        line
        for line in manifest.read_text(encoding="utf-8").splitlines()
        if not line.endswith(("tests/fixtures/large.tsv", "tools/oracle/gen_large.py"))
    ]
    for rel, n in (("tests/fixtures/large.tsv", len(rows)), ("tools/oracle/gen_large.py", 0)):
        digest = hashlib.sha256((ROOT / rel).read_bytes()).hexdigest()
        keep.append(f"{digest}  {n}  {rel}")
    manifest.write_text("\n".join(keep) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
