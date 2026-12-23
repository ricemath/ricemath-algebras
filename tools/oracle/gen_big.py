"""Generate big integer and big fraction fixtures from Python integers and Fraction.

Definitions only, read: none; no upstream implementation is used. Python's built-in int and
the standard-library Fraction supply independent arbitrary precision arithmetic; a float is
made from a fraction by Python's correctly rounded int / int true division.
Existing fixtures and their manifest entries are never rewritten.
"""

import hashlib
import pathlib
import platform
import struct
from fractions import Fraction
from itertools import starmap

ROOT = pathlib.Path(__file__).resolve().parents[2]
SELF = "tools/oracle/gen_big.py"
FIXTURE = "tests/fixtures/big.tsv"
BOUND = "# bound: exact equality; quot and rem truncate toward zero; f64_round is exact int / int"
SIZES = (1, 31, 32, 33, 64, 100, 500, 1024, 1100, 2048, 4000)


class Samples:
    """Fixed integer recurrence for reproducible arithmetic test inputs."""

    def __init__(self) -> None:
        """Start with the generator seed."""
        self.state = 91823

    def word(self) -> int:
        """Return the next 32-bit sample; this is fixture enumeration, not security."""
        self.state = (1664525 * self.state + 1013904223) % (1 << 32)
        return self.state

    def bits(self, n: int) -> int:
        """Return an integer of exactly n bits (n >= 1), top bit set."""
        v = 0
        for _ in range((n + 31) // 32):
            v = (v << 32) | self.word()
        v &= (1 << n) - 1
        return v | (1 << (n - 1))

    def signed(self, n: int) -> int:
        """Return a random integer of n bits with a random sign."""
        v = self.bits(n)
        return -v if self.word() & 1 else v


def gcd(a: int, b: int) -> int:
    """Return the greatest common divisor of magnitudes."""
    a, b = abs(a), abs(b)
    while b:
        a, b = b, a % b
    return a


def tquot(a: int, b: int) -> tuple[int, int]:
    """Return the quotient truncated toward zero, and the remainder with the sign of a."""
    q = abs(a) // abs(b)
    q = -q if (a < 0) != (b < 0) else q
    return q, a - q * b


def frac(f: Fraction) -> str:
    """Write a fraction as numerator/denominator."""
    return f"{f.numerator}/{f.denominator}"


def float_bits(x: float) -> str:
    """Return the IEEE bits of a double, as 16 hex digits."""
    return f"{struct.unpack('>Q', struct.pack('>d', x))[0]:016x}"


def int_rows(s: Samples) -> list[tuple[str, ...]]:
    """Return rows of the integer operations."""
    rows: list[tuple[str, ...]] = []
    for na in SIZES:
        for nb in (SIZES[0], SIZES[(SIZES.index(na) * 3) % len(SIZES)], na):
            a, b = s.signed(na), s.signed(nb)
            q, r = tquot(a, b)
            ops = (("add", a + b), ("sub", a - b), ("mul", a * b),
                   ("quot", q), ("rem", r), ("gcd", gcd(a, b)))
            rows.extend((op, str(a), str(b), str(v)) for op, v in ops)
    # shared factors, so the gcd is large
    for n in (64, 500, 2000):
        g = s.bits(n)
        a, b = g * s.bits(n // 2), g * s.bits(n // 3)
        rows.append(("gcd", str(a), str(b), str(gcd(a, b))))
    rows.append(("mul", "0", str(s.bits(100)), "0"))
    rows.append(("add", "-5", "5", "0"))
    return rows


def frac_rows(s: Samples) -> list[tuple[str, ...]]:
    """Return rows of the fraction operations."""
    rows: list[tuple[str, ...]] = []
    for n in (8, 70, 300, 1500):
        for _ in range(3):
            x = Fraction(s.signed(n), s.bits(n - n // 4))
            y = Fraction(s.signed(n // 2 + 1), s.bits(n))
            ops = (("fadd", x + y), ("fsub", x - y), ("fmul", x * y), ("fdiv", x / y))
            rows.extend((op, frac(x), frac(y), frac(v)) for op, v in ops)
    return rows


def float_rows(s: Samples) -> list[tuple[str, ...]]:
    """Return rows of f64 -> fraction (exact) and fraction -> f64 (nearest, ties to even)."""
    rows: list[tuple[str, ...]] = []
    patterns = [0x3FF0000000000000, 0xBFF0000000000000, 0x3FB999999999999A, 0x0000000000000001,
                0x000FFFFFFFFFFFFF, 0x0010000000000000, 0x7FEFFFFFFFFFFFFF, 0xFFEFFFFFFFFFFFFF,
                0x4340000000000000, 0x3CA0000000000000, 0x8000000000000001, 0x0000000000000000]
    for _ in range(60):
        hi, lo = s.word(), s.word()
        bits = (hi << 32) | lo
        patterns.extend(b for b in (bits,) if (b >> 52) & 0x7FF != 0x7FF)
    xs = [(b, struct.unpack(">d", struct.pack(">Q", b))[0]) for b in patterns]
    rows.extend(("f64_exact", f"{b:016x}", "-", frac(Fraction(x))) for b, x in xs)
    # ties and near ties around 2^53, subnormals, and long random fractions
    cases = [Fraction(2**53 + 1), Fraction(2**53 + 3), Fraction(2**54 + 2, 1), Fraction(1, 3),
             Fraction(2**53 + 1, 2**10), Fraction(1, 2**1075), Fraction(3, 2**1075),
             Fraction(1, 2**1074), Fraction(-3, 2**1076), Fraction(2**1023 * 3, 2),
             Fraction(1, 2**1080), Fraction(10**30, 7)]
    pairs = [(s.signed(s.word() % 600 + 1), s.bits(s.word() % 600 + 1)) for _ in range(30)]
    cases.extend(starmap(Fraction, pairs))
    rows.extend(("f64_round", frac(x), "-", float_bits(x.numerator / x.denominator))
                for x in cases)
    return rows


def main() -> None:
    """Write the fixture and only this generator's manifest rows, deterministically."""
    s = Samples()
    rows = ["\t".join(r) for r in int_rows(s) + frac_rows(s) + float_rows(s)]
    header = [f"# generator: {SELF} version 1",
              f"# Python: {platform.python_version()}; int and fractions: standard library",
              "# mpmath/numpy/scipy/sympy: unused; date: 2026-12-23",
              BOUND,
              "kind\ta\tb\texpected"]
    (ROOT / FIXTURE).write_text("\n".join(header + rows) + "\n", encoding="utf-8")
    manifest = ROOT / "tests/fixtures/MANIFEST"
    entries = [line for line in manifest.read_text(encoding="utf-8").splitlines()
               if not line.endswith((SELF, FIXTURE))]
    for path, count in ((SELF, 0), (FIXTURE, len(rows))):
        digest = hashlib.sha256((ROOT / path).read_bytes()).hexdigest()
        entries.append(f"{digest}  {count}  {path}")
    manifest.write_text("\n".join(entries) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
