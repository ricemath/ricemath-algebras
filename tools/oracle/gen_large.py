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
        return [p + q for p, q in zip(u, v)]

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


def main() -> None:
    """Write the fixture and the MANIFEST lines of this generator."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    state = [20261225]
    rows = []
    for lv in range(1, 11):
        variants = {"minus": [-1] * lv, "plus": [1] * lv,
                    "mixed": [(-1) ** ((state[0] >> (3 * k)) % 3 + k) for k in range(lv)]}
        for name, gam in variants.items():
            if lv == 10 and name != "minus":
                continue
            x, y = vec(1 << lv, state), vec(1 << lv, state)
            z = prod(gam, x, y)
            join = lambda v: " ".join(map(str, v))  # noqa: E731
            rows.append("\t".join(["mul", str(lv), name, join(gam), join(x), join(y), join(z)]))
    head = [
        f"# generator: tools/oracle/gen_large.py version 1; Python {platform.python_version()}; date {args.date}",
        "# mpmath/numpy/scipy/sympy: not used; exact Python integers only.",
        "# O: vector doubling rule on whole vectors (no code of the crate). Bound: exact equality.",
        "function\tlevels\tvariant\tgammas\ta\tb\tproduct",
    ]
    path = FIX / "large.tsv"
    path.write_text("\n".join(head + rows) + "\n", encoding="utf-8")
    manifest = FIX / "MANIFEST"
    keep = [line for line in manifest.read_text(encoding="utf-8").splitlines()
            if not line.endswith(("tests/fixtures/large.tsv", "tools/oracle/gen_large.py"))]
    for rel, n in (("tests/fixtures/large.tsv", len(rows)), ("tools/oracle/gen_large.py", 0)):
        digest = hashlib.sha256((ROOT / rel).read_bytes()).hexdigest()
        keep.append(f"{digest}  {n}  {rel}")
    manifest.write_text("\n".join(keep) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
