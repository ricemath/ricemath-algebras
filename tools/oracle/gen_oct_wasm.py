"""Generate the replay fixture of the integral, zero-divisor and octonion-symmetry calls.

Each row is one wire call of the group (docs/wasm.md): the function name, a case number, the
argument slots and the oracle result. The inputs come from a seeded generator. The oracle is exact
integer arithmetic in Python (Hamilton product, divisor sums, theta-series counts); a result with
no independent oracle is written as `-` and is checked bit for bit against the native build.
A leading `~` in the result marks a float oracle that the replay compares within 64 eps.
"""

import argparse
import pathlib
import platform
from collections.abc import Callable

ROOT = pathlib.Path(__file__).resolve().parents[2]
G5 = [-1] * 5


class Lcg:
    """A seeded linear congruential generator; the values only need to vary."""

    def __init__(self, seed: int) -> None:
        """Start from `seed`."""
        self.state = seed

    def below(self, n: int) -> int:
        """Return the next value in range(n)."""
        self.state = (self.state * 6364136223846793005 + 1442695040888963407) % 2**64
        return (self.state >> 33) % n

    def signed(self, n: int) -> int:
        """Return a value in -n..n."""
        return self.below(2 * n + 1) - n


def qmul(a: list[int], b: list[int]) -> list[int]:
    """Hamilton product of two integer quaternions."""
    a0, a1, a2, a3 = a
    b0, b1, b2, b3 = b
    return [
        a0 * b0 - a1 * b1 - a2 * b2 - a3 * b3,
        a0 * b1 + a1 * b0 + a2 * b3 - a3 * b2,
        a0 * b2 - a1 * b3 + a2 * b0 + a3 * b1,
        a0 * b3 + a1 * b2 - a2 * b1 + a3 * b0,
    ]


def hurwitz(rng: Lcg) -> list[int]:
    """Return a Hurwitz quaternion in doubled coordinates (all even or all odd)."""
    odd = rng.below(2)
    return [2 * rng.signed(3) + odd for _ in range(4)]


def hmul(a: list[int], b: list[int]) -> list[int]:
    """Product of doubled Hurwitz quaternions, in doubled coordinates."""
    return [v // 2 for v in qmul(a, b)]


def hnorm(a: list[int]) -> int:
    """Norm of a doubled Hurwitz quaternion."""
    return sum(v * v for v in a) // 4


def sigma_odd(n: int) -> int:
    """Sum of the odd divisors of n."""
    return sum(d for d in range(1, n + 1) if n % d == 0 and d % 2)


def sigma3(n: int) -> int:
    """Sum of the cubes of the divisors of n."""
    return sum(d**3 for d in range(1, n + 1) if n % d == 0)


def fmt(values: list) -> str:
    """Write a slot list."""
    return ",".join(str(v) for v in values) if values else "-"


def embed(q: list[int]) -> list[int]:
    """Embed a doubled quaternion in the first four places of an octonion."""
    return [*q, 0, 0, 0, 0]


def part_arith(rng: Lcg, add: Callable[..., None]) -> None:
    """Products and norms."""
    for _ in range(6):
        a, b = hurwitz(rng), hurwitz(rng)
        add("is_hurwitz", a, [1])
        add("is_hurwitz", [a[0] + 1, *a[1:]], [0])
        add("hurwitz_mul", a + b, hmul(a, b))
        add("hurwitz_norm", a, [hnorm(a)])
        add("is_integral_octonion", [1, *embed(a)], [1])
        add("is_integral_octonion", [2 + _ % 6, *embed(a)], None)
        add("integral_octonion_mul", [1, *embed(a), *embed(b)], embed(hmul(a, b)))
        add("octonion_norm", [1, *embed(a)], [hnorm(a)])
        x = [2 * rng.signed(3) for _ in range(8)]
        y = [2 * rng.signed(3) for _ in range(8)]
        add("integral_octonion_mul", [2 + _ % 6, *x, *y])
        add("octonion_norm", [2 + _ % 6, *x], [sum(v * v for v in x) // 4])


def part_counts(_rng: Lcg, add: Callable[..., None]) -> None:
    """Write counts and units."""
    for n in range(1, 7):
        add("hurwitz_count", [n], [24 * sigma_odd(n)])
        add("octonion_count", [n], [240 * sigma3(n)])
    add("hurwitz_count", [0])
    for n in (1, 2, 3):
        add("hurwitz_for_each", [n])
        add("octonion_for_each", [1, n])
    add("octonion_for_each", [0, 1])
    add("octonion_for_each", [2, 1])
    for i in (0, 5, 23, 24):
        add("hurwitz_unit", [i])
    for o in (0, 1, 2, 7, 8):
        for i in (0, 7, 239, 240):
            add("octonion_unit", [o, i])


def part_nearest(rng: Lcg, add: Callable[..., None]) -> None:
    """Nearest elements and division with remainder."""
    for _ in range(5):
        p = [rng.signed(40) / 8 for _ in range(4)]
        q = [rng.signed(40) / 8 for _ in range(8)]
        add("hurwitz_nearest", p)
        add("octonion_nearest", [1, *q])
        add("octonion_nearest", [2 + _ % 6, *q])
        num = [rng.signed(30) for _ in range(4)]
        den = [1 + rng.below(6) for _ in range(4)]
        add("hurwitz_nearest_exact", num + den)
        num8 = [rng.signed(30) for _ in range(8)]
        den8 = [1 + rng.below(6) for _ in range(8)]
        add("octonion_nearest_exact", [1, *num8, *den8])
        add("octonion_nearest_exact", [2 + _ % 6, *num8, *den8])
    add("hurwitz_nearest", [1.0, 2.0, float("nan"), 0.0])
    for _ in range(6):
        a, b = hurwitz(rng), hurwitz(rng)
        add("hurwitz_div_rem_right", a + b)
        add("hurwitz_div_rem_left", a + b)
        add("octonion_div_rem_right", [1, *embed(a), *embed(b)])
        add("octonion_div_rem_left", [1, *embed(a), *embed(b)])
    add("hurwitz_div_rem_right", [2, 0, 0, 0, 0, 0, 0, 0])
    add("hurwitz_div_rem_right", [*[2, 0, 0, 0, 0, 0, 0, 0][:4], 0, 0, 0, 0])
    add("octonion_div_rem_right", [1] + [2, 0, 0, 0, 0, 0, 0, 0] + [0] * 8)


def part_zero_divisors(rng: Lcg, add: Callable[..., None]) -> None:
    """Zero divisors."""
    for levels in range(1, 7):
        add("zero_divisor_work_len", [levels], [4**levels])
        add("two_term_zero_divisor_count", [levels])
        add("two_term_zero_divisor_planes", [levels])
    add("two_term_zero_divisor_count", [7])
    for levels in (4, 5, 6):
        dim = 2**levels
        sig = [levels] + [-1] * levels
        for _ in range(3):
            i, j = rng.below(dim), rng.below(dim)
            v = [0] * dim
            v[i] += 1
            v[j] += rng.signed(2) or 1
            for side in (0, 1):
                add("is_zero_divisor_in", [*sig, side, *v])
                add("is_zero_divisor_float_in", sig + [side] + [float(t) for t in v])
                add("annihilator_in", [*sig, side, *v])
                add("annihilator_float_in", sig + [side] + [float(t) for t in v])
    one = [0] * 32
    one[0] = 1
    add("is_zero_divisor_in", [5, *G5, 0, *one], [0])
    zero = [0] * 32
    add("is_zero_divisor_in", [5, *G5, 0, *zero], [0])
    add("is_zero_divisor_in", [5, *G5, 2, *one])
    add("is_zero_divisor_in", [5] + G5 + [0] + [0] * 31)
    for line in (
        (ROOT / "tests/fixtures/annihilator_angles.tsv").read_text(encoding="utf-8").splitlines()
    ):
        if line.startswith(("#", "case")):
            continue
        n, v, u, want = line.split("\t")
        if int(n) >= 25:
            break
        add("annihilator_angles", v.split(";") + u.split(";"), want.split(";"), "~")
    for i in range(7):
        j = (i + 1 + rng.below(6)) % 7
        add(
            "zero_divisor_from_octonions",
            [int(k == i) for k in range(7)] + [int(k == j) for k in range(7)],
        )
    add("zero_divisor_from_octonions", [rng.signed(4) for _ in range(14)])


def part_symmetry(rng: Lcg, add: Callable[..., None]) -> None:
    """Octonion symmetries."""
    e = [[int(i == j) for j in range(8)] for i in range(8)]
    ident = [v for r in e for v in r]
    zero8 = [0] * 64
    for i in range(1, 8):
        for j in range(i + 1, 8):
            add("derivation_matrix", e[i] + e[j])
            add("derivation_matrix_i64", e[i] + e[j])
    rnd = [rng.signed(2) for _ in range(64)]
    for m, want in ((ident, [0]), (zero8, [1]), (rnd, [0])):
        add("is_derivation", m, want if m is ident else None)
        add("is_derivation_i64", m, want if m is ident else None)
        add("is_automorphism", m)
        add("is_automorphism_i64", m)
    add("is_derivation", zero8, [1])
    add("is_derivation_i64", zero8, [1])
    add("is_automorphism", ident, [1])
    add("is_automorphism_i64", ident, [1])
    add("derivation_basis", [])
    add("derivation_basis_i64", [])
    for t in ((1, 2, 4), (1, 2, 3), (2, 4, 6), (1, 4, 5)):
        triple = [v for k in t for v in e[k]]
        add("automorphism_from_triple", triple)
        add("automorphism_from_triple_i64", triple)
        add("automorphism_from_triple_float", [*triple, 1e-09])
    for k in range(8):
        add("triality_matrices", e[k])
        add("triality_matrices_i64", e[k])
        add("triality_identity_holds", e[k] + e[(k + 1) % 8] + e[(k + 3) % 8])
        add("triality_identity_holds_i64", e[k] + e[(k + 1) % 8] + e[(k + 3) % 8])
    add("derivation_defect", zero8, ["~0"])
    add("derivation_defect", ident)
    add("automorphism_defect", ident, ["~0"])
    add("automorphism_defect", rnd)
    add("exp_derivation", zero8, ["~", *ident, "0"])
    add("exp_derivation", [0.0625 * v for v in rnd])
    add("derivation_defect", [1.0] * 63)


def main() -> None:
    """Write the fixture."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    rng = Lcg(20261225)
    rows: list[tuple[str, list, list | None, str]] = []

    def add(name: str, slots: list, want: list | None = None, mark: str = "") -> None:
        rows.append((name, slots, want, mark))

    for part in (part_arith, part_counts, part_nearest, part_zero_divisors, part_symmetry):
        part(rng, add)
    out = []
    counts: dict[str, int] = {}
    for name, slots, want, mark in rows:
        counts[name] = counts.get(name, 0) + 1
        if want is None:
            text = "-"
        elif want and want[0] == "~":
            text = "~" + fmt(want[1:]) if len(want) > 1 else "~0"
        else:
            text = mark + fmt(want)
        out.append(f"{name}\t{counts[name]}\t{fmt(slots)}\t{text}\n")
    header = (
        f"# generator: tools/oracle/gen_oct_wasm.py version 1; Python {platform.python_version()}; "
        f"date {args.date}\n# Route P: exact integer oracle where one exists; "
        "- means native bits only; ~ means float oracle within 64 eps.\n"
    )
    (ROOT / "tests/fixtures/oct_wasm.tsv").write_text(
        header + "function\tcase\targs\twant\n" + "".join(out), encoding="utf-8"
    )
    print(len(out), "rows")


if __name__ == "__main__":
    main()
