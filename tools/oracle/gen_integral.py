"""Generate the fixture of the integral quaternions and octonions (route S: Python fractions).

Elements are lists of doubled coordinates. Products use the rational vector doubling of
`gen_zero_divisors.vector_product`; the lattice, the nearest point and the division are written
here from the definitions in `src/integral.rs` (no code of the crate is run).
"""

import argparse
import hashlib
import pathlib
import platform
import sys
from collections.abc import Callable
from fractions import Fraction
from math import floor

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from gen_zero_divisors import vector_product

G4, G8 = (-1, -1), (-1, -1, -1)
LINES = [0b0000_1110, 0b0011_0010, 0b1100_0010, 0b0101_0100, 0b1010_0100, 0b1001_1000, 0b0110_1000]
COSETS = [0, 0xFF] + [m | 1 for m in LINES] + [(~(m | 1)) & 0xFF for m in LINES]


class Lcg:
    """A seeded linear congruential generator; the values only need to vary."""

    def __init__(self, seed: int) -> None:
        """Start from `seed`."""
        self.state = seed

    def below(self, n: int) -> int:
        """Return the next value in range(n)."""
        self.state = (self.state * 6364136223846793005 + 1442695040888963407) % 2**64
        return (self.state >> 33) % n


def odd(x: list[int]) -> int:
    """Mask of the odd places."""
    return sum(1 << i for i, v in enumerate(x) if v % 2)


def swap(x: list, k: int) -> list:
    """Exchange the places 0 and k."""
    y = list(x)
    y[0], y[k] = y[k], y[0]
    return y


def is_h(x: list[int]) -> bool:
    """Hurwitz membership."""
    return odd(x) in (0, 0b1111)


def is_o(k: int, x: list[int]) -> bool:
    """Membership of the order k."""
    return odd(swap(x, k)) in COSETS


def mul(g: tuple, a: list[int], b: list[int]) -> list[Fraction]:
    """Product of doubled coordinates, halved."""
    p = vector_product(g, [Fraction(v) for v in a], [Fraction(v) for v in b])
    return [v / 2 for v in p]


def conj(a: list[int]) -> list[int]:
    """Conjugate."""
    return [a[0], *(-v for v in a[1:])]


def rnd(x: Fraction) -> int:
    """Round half up."""
    return floor(x + Fraction(1, 2))


def nearest(p: list[Fraction], masks: list[int]) -> list[int]:
    """Nearest point of the union of cosets; ties: first coset."""
    best = None
    for m in masks:
        cand, dist = [], Fraction(0)
        for i, c in enumerate(p):
            h = Fraction(m >> i & 1, 2)
            r = rnd(c - h)
            dist += (c - h - r) ** 2
            cand.append(2 * r + (m >> i & 1))
        if best is None or dist < best[0]:
            best = (dist, cand)
    return best[1]


def onearest(k: int, p: list[Fraction]) -> list[int]:
    """Nearest integral octonion of the order k."""
    return swap(nearest(swap(p, k), COSETS), k)


def units(n: int, member: Callable[[list[int]], bool], count: int) -> list[list[int]]:
    """All members of norm n in the order of the walk (value 0.., sign + then -)."""
    out: list[list[int]] = []
    x = [0] * count

    def walk(i: int, rest: int) -> None:
        if i == count:
            if rest == 0 and member(x):
                out.append(list(x))
            return
        v = 0
        while v * v <= rest:
            for s in ([v] if v == 0 else [v, -v]):
                x[i] = s
                walk(i + 1, rest - v * v)
            v += 1
        x[i] = 0

    walk(0, 4 * n)
    return out


def sigma(n: int, power: int, *, odd_only: bool) -> int:
    """Sum of the divisors to a power."""
    return sum(d**power for d in range(1, n + 1) if n % d == 0 and (not odd_only or d % 2))


def anything(_x: list[int]) -> bool:
    """Accept every element."""
    return True


def ints(x: list) -> str:
    """Format a list."""
    return ";".join(str(int(v)) for v in x)


def rand_h(rng: Lcg) -> list[int]:
    """Return a random Hurwitz quaternion."""
    par = rng.below(2)
    return [2 * (rng.below(7) - 3) + par for _ in range(4)]


def rand_o(rng: Lcg, k: int) -> list[int]:
    """Return a random integral octonion of the order k."""
    m = COSETS[rng.below(16)]
    return swap([2 * (rng.below(7) - 3) + (m >> i & 1) for i in range(8)], k)


Add = Callable[[str, int, str, str], None]


def gen_hurwitz_basic(rng: Lcg, add: Add) -> None:
    """Add the membership, product and norm rows of the Hurwitz order."""
    for _ in range(20):
        x = [rng.below(7) - 3 for _ in range(4)]
        add("is_hurwitz", 0, ints(x), str(is_h(x)))
    for _ in range(20):
        a, b = rand_h(rng), rand_h(rng)
        add("hurwitz_mul", 0, f"{ints(a)}|{ints(b)}", ints(mul(G4, a, b)))
        add("hurwitz_norm", 0, ints(a), str(sum(v * v for v in a) // 4))


def gen_octonion_basic(rng: Lcg, add: Add) -> None:
    """Add the product, norm and membership rows of the octonion orders."""
    for k in range(1, 8):
        for _ in range(8):
            a, b = rand_o(rng, k), rand_o(rng, k)
            assert is_o(k, a)
            assert is_o(k, b)
            add("integral_octonion_mul", k, f"{ints(a)}|{ints(b)}", ints(mul(G8, a, b)))
            add("octonion_norm", k, ints(a), str(sum(v * v for v in a) // 4))
            x = [rng.below(5) - 2 for _ in range(8)]
            add("is_integral_octonion", k, ints(x), str(is_o(k, x)))


def gen_counts_units(add: Add) -> None:
    """Add the count, unit and error rows."""
    for n in range(1, 13):
        add("hurwitz_count", 0, str(n), str(24 * sigma(n, 1, odd_only=True)))
        add("octonion_count", 0, str(n), str(240 * sigma(n, 3, odd_only=False)))
    us = units(1, is_h, 4)
    assert len(us) == 24
    for i in (0, 5, 23):
        add("hurwitz_unit", 0, str(i), ints(us[i]))
    add("hurwitz_unit", 0, "24", "InvalidInput:index")
    for k in (1, 4, 7):
        uo = [u for u in units(1, anything, 8) if is_o(k, u)]
        assert len(uo) == 240
        for i in (0, 100, 239):
            add("octonion_unit", k, str(i), ints(uo[i]))
        add("octonion_unit", k, "240", "InvalidInput:index")
    add("is_integral_octonion", 0, ints([0] * 8), "InvalidInput:order")
    add("hurwitz_count", 0, "0", "InvalidInput:n")
    add("hurwitz_norm", 0, "1;0;0;0", "InvalidInput:a")


def gen_nearest(rng: Lcg, add: Add) -> None:
    """Add the nearest point rows."""
    for _ in range(30):
        p = [Fraction(rng.below(81) - 40, 8) for _ in range(4)]
        add("hurwitz_nearest", 0, ";".join(str(v) for v in p), ints(nearest(p, [0, 15])))
    for k in (1, 3, 7):
        for _ in range(15):
            p = [Fraction(rng.below(81) - 40, 8) for _ in range(8)]
            add("octonion_nearest", k, ";".join(str(v) for v in p), ints(onearest(k, p)))


def gen_div_hurwitz(rng: Lcg, add: Add, *, left: bool) -> None:
    """Add the division rows of the Hurwitz order on one side."""
    name = "hurwitz_div_rem_left" if left else "hurwitz_div_rem_right"
    for _ in range(25):
        a, b = rand_h(rng), rand_h(rng)
        nb = sum(v * v for v in b) // 4
        if nb == 0:
            add(name, 0, f"{ints(a)}|{ints(b)}", "InvalidInput:b")
            continue
        t = mul(G4, conj(b), a) if left else mul(G4, a, conj(b))
        q = nearest([v / nb / 2 for v in t], [0, 15])
        prod = mul(G4, b, q) if left else mul(G4, q, b)
        r = [x - y for x, y in zip(a, prod, strict=True)]
        add(name, 0, f"{ints(a)}|{ints(b)}", f"{ints(q)}|{ints(r)}")


def gen_div_octonion(rng: Lcg, add: Add, *, left: bool) -> None:
    """Add the division rows of the octonion orders on one side."""
    name = "octonion_div_rem_left" if left else "octonion_div_rem_right"
    for k in (1, 2, 5, 7):
        for _ in range(10):
            a, b = rand_o(rng, k), rand_o(rng, k)
            nb = sum(v * v for v in b) // 4
            if nb == 0:
                add(name, k, f"{ints(a)}|{ints(b)}", "InvalidInput:b")
                continue
            t = mul(G8, conj(b), a) if left else mul(G8, a, conj(b))
            q = onearest(k, [v / nb / 2 for v in t])
            prod = mul(G8, b, q) if left else mul(G8, q, b)
            r = [x - y for x, y in zip(a, prod, strict=True)]
            assert all(x.denominator == 1 for x in r)
            add(name, k, f"{ints(a)}|{ints(b)}", f"{ints(q)}|{ints(r)}")


def main() -> None:
    """Write the fixture and its MANIFEST line."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    rng = Lcg(20261225)
    rows: list[tuple[str, str, str, str]] = []

    def add(fn: str, order: int, arg: str, res: str) -> None:
        rows.append((str(len(rows)), fn, f"{order}|{arg}", res))

    gen_hurwitz_basic(rng, add)
    gen_octonion_basic(rng, add)
    gen_counts_units(add)
    gen_nearest(rng, add)
    for left in (False, True):
        gen_div_hurwitz(rng, add, left=left)
        gen_div_octonion(rng, add, left=left)
    root = pathlib.Path(__file__).resolve().parents[2]
    header = (f"# generator: tools/oracle/gen_integral.py version 1; Python "
              f"{platform.python_version()}; date {args.date}\n"
              "# Route S: Python fractions; doubled coordinates; "
              "columns: order|arguments, result.\n")
    text = header + "case\tfn\targs\tresult\n" + "".join("\t".join(r) + "\n" for r in rows)
    path = root / "tests/fixtures/integral.tsv"
    path.write_text(text, encoding="utf-8")
    print(len(rows), "rows;", hashlib.sha256(text.encode()).hexdigest())


if __name__ == "__main__":
    main()
