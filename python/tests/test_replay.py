#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given every native fixture line, when replayed through the package, then bits and errors agree.

The native replay (`fixture_results.rs`) writes one `R` line per fixture row and `END <count>`.
Line fields: `R`, type, function number, function, case, wire slots, results, status, detail
field. Numbers are 16 hex digits of the big-endian `f64` bits, joined with `,` (`-` for none).
The helpers below are also meant to be imported by the thread test of the next part.
"""

import os
import re
import struct
from dataclasses import dataclass
from pathlib import Path

import pytest

import ricemath_algebras as algebra

ENV = "RICEMATH_ALGEBRAS_RESULTS"
MAX_SHOWN = 10
SIGNATURE_LIMIT = 7  # the native call reads at most seven signature values
FUNCTION_COUNT = 55
FIELDS = 9
# The native wire layer answers 100 for a malformed call (wrong slot count). The package has no
# wire layer, so for such a line it must refuse the same arguments with some error.
BAD_CALL = 100

# Token per package argument, in order. The wire holds the arguments after the signature:
#   S signature (count slot, then values)    n integer slot (basis index)
#   c capacity slot, decoded as a list of that many zero pairs for the output
#   L vector with a count slot               R vector with all remaining slots
#   f one float slot                         digit: vector of that many slots
#   O output of 2**levels floats             M output of 4**levels floats (not on the wire)
# `n` and `c` are the integer positions (and the signature values); other slots are floats.
TABLE = {
    "basis_product": "Snn",
    "mul": "SLRO",
    "conj": "SRO",
    "inverse": "SRO",
    "div_right": "SLRO",
    "div_left": "SLRO",
    "commutator": "SLRO",
    "associator": "SLLRO",
    "moufang_left": "SLLRO",
    "moufang_right": "SLLRO",
    "moufang_middle": "SLLRO",
    "norm": "SR",
    "dual_powf": "2f",
    "exp": "SRO",
    "ln": "SRO",
    "powf": "SLfO",
    "sin": "SRO",
    "cos": "SRO",
    "sinh": "SRO",
    "cosh": "SRO",
    "left_mul_matrix": "SRM",
    "right_mul_matrix": "SRM",
    "cross7": "7R",
    "two_term_zero_divisors": "Sc",
    "is_zero_divisor_pair": "SLR",
    "split_from_polar": "ff",
}
TABLE |= dict.fromkeys(
    (
        "dual_sin",
        "dual_cos",
        "dual_tan",
        "dual_sinh",
        "dual_cosh",
        "dual_tanh",
        "dual_atan",
        "dual_sqrt",
        "dual_asin",
        "dual_acos",
        "dual_asinh",
        "dual_acosh",
        "dual_atanh",
        "dual_exp_m1",
        "dual_ln_1p",
    ),
    "2",
)
TABLE |= dict.fromkeys(
    (
        "is_commutative",
        "is_associative",
        "is_alternative",
        "is_flexible",
        "is_composition",
    ),
    "S",
)
TABLE |= dict.fromkeys(
    (
        "split_polar",
        "to_null_basis",
        "from_null_basis",
        "split_sqrt",
        "split_sin",
        "split_cos",
        "split_quaternion_to_matrix",
        "split_quaternion_from_matrix",
        "split_quaternion_kind",
    ),
    "R",
)
CAUGHT = (algebra.AlgebrasError, ValueError, TypeError, OverflowError)


@dataclass
class Line:
    """One decoded `R` line."""

    kind: str
    number: int
    name: str
    case: str
    slots: list[float]
    want: list[float]
    status: int
    field: str

    @property
    def at(self) -> str:
        """Return the fixture file, function and case."""
        return f"{self.kind} {self.name} {self.case}"


def bits(values: list[float]) -> list[bytes]:
    """Return the exact bit pattern of each value."""
    return [struct.pack(">d", v) for v in values]


def from_hex(text: str) -> list[float]:
    """Decode comma separated 16 digit hex bit patterns; `-` is the empty list."""
    if text == "-":
        return []
    return [struct.unpack(">d", bytes.fromhex(h))[0] for h in text.split(",")]


def results_text() -> str:
    """Return the native results file, failing (not skipping) when the variable is unset."""
    path = os.environ.get(ENV)
    if not path:
        pytest.fail(
            f"{ENV} is unset: set it to the fixture_results.tsv of the pytest step"
        )
    return Path(path).read_text(encoding="utf-8")


def read_lines(text: str) -> tuple[list[Line], int]:
    """Split the results text into decoded `R` lines and the `END` count (-1 when missing)."""
    lines: list[Line] = []
    end = -1
    for raw in text.splitlines():
        if raw.startswith("END "):
            end = int(raw[4:])
        elif raw:
            f = raw.split("\t")
            if f[0] != "R" or len(f) != FIELDS:
                pytest.fail(f"bad results line: {raw[:80]}")
            lines.append(
                Line(
                    f[1],
                    int(f[2]),
                    f[3],
                    f[4],
                    from_hex(f[5]),
                    from_hex(f[6]),
                    int(f[7]),
                    f[8],
                ),
            )
    return lines, end


def decode(line: Line) -> tuple[list[object], int]:
    """Turn the wire slots of a line into package arguments and the signature length."""
    slots = list(line.slots)
    args: list[object] = []
    levels = 0
    for code in TABLE[line.name]:
        if code == "S":
            count = int(slots.pop(0))
            values, slots = slots[:count], slots[count:]
            sig = [
                int(v) if v in {-1.0, 0.0, 1.0} else 2 for v in values[:SIGNATURE_LIMIT]
            ]
            levels = len(sig)
            args.append(sig)
        elif code == "c":
            args.append([(0,) * 6] * int(slots.pop(0)))
        elif code == "n":
            value = slots.pop(0)
            args.append(int(value) if value >= 0 and value == int(value) else 64)
        elif code == "L":
            count = int(slots.pop(0))
            args.append(slots[:count])
            slots = slots[count:]
        elif code == "R":
            args.append(slots)
            slots = []
        elif code == "f":
            args.append(slots.pop(0))
        elif code.isdigit():
            args.append(slots[: int(code)])
            slots = slots[int(code) :]
        elif code in "OM":
            args.append([0.0] * (1 << (levels * (1 + (code == "M")))))
    return args, levels


def flatten(line: Line, args: list[object], result: object) -> list[float]:
    """Return the result of a package call in the wire order of the native results."""
    if line.name == "two_term_zero_divisors":
        count = int(result)  # type: ignore[call-overload]
        pairs = args[-1][:count]  # type: ignore[index]
        return [float(count), *(float(v) for pair in pairs for v in pair)]
    if result is None:
        result = args[-1]
    if isinstance(result, (bool, int, float)):
        return [float(result)]
    return [float(v) for v in result]  # type: ignore[attr-defined]


def compare_error(line: Line, error: Exception) -> str | None:
    """Compare a raised error with the status and detail field of the line."""
    if line.status == BAD_CALL:
        return None
    if not isinstance(error, algebra.AlgebrasError):
        return f"{line.at}: {type(error).__name__} {error}, native status {line.status}"
    field = error.name or "-"
    if (error.status, field) == (line.status, line.field):
        return None
    return f"{line.at}: error {error.status} {field!r}, native {line.status} {line.field!r}"


def compare(line: Line) -> str | None:
    """Replay one line through the package; return a difference text, or None when equal."""
    args, _ = decode(line)
    try:
        result = getattr(algebra, line.name)(*args)
    except CAUGHT as error:
        return compare_error(line, error)
    if line.status:
        return f"{line.at}: no error, native status {line.status} {line.field!r}"
    got = flatten(line, args, result)
    if bits(got) != bits(line.want):
        return f"{line.at}: bits {got!r}, native {line.want!r}"
    return None


def test_fixture_rows_replay() -> None:
    """Given the native results, when every line is replayed, then status, bits and field agree."""
    lines, _ = read_lines(results_text())
    differences = [d for line in lines if (d := compare(line)) is not None]
    if differences:
        shown = "\n".join(differences[:MAX_SHOWN])
        pytest.fail(
            f"{len(differences)} of {len(lines)} lines differ; first {MAX_SHOWN}:\n{shown}"
        )


def test_every_function_covered() -> None:
    """Given the results, then every function has a table entry and the count equals END."""
    lines, end = read_lines(results_text())
    names = {line.name for line in lines}
    missing = sorted(names - TABLE.keys())
    if missing:
        pytest.fail(f"functions without a table entry: {missing}")
    unused = sorted(TABLE.keys() - names)
    if unused:
        pytest.fail(f"table entries without a line: {unused}")
    absent = sorted(set(range(FUNCTION_COUNT)) - {line.number for line in lines})
    if absent:
        pytest.fail(f"function numbers without a line: {absent}")
    unknown = sorted(n for n in names if not callable(getattr(algebra, n, None)))
    if unknown:
        pytest.fail(f"table entries without a package function: {unknown}")
    if end != len(lines):
        pytest.fail(f"count {len(lines)} differs from END {end}")


ROOT = Path(__file__).resolve().parents[2]
FRESH = ROOT / "tests/sverif/generated/fresh_points.tsv"
CAPACITY = 64


def fresh_args(name: str, sig_text: str, arg_text: str) -> list[object]:
    """Build package arguments from a fresh oracle row, using the same token table."""
    gammas = sig_text.split(":", 1)[1] if ":" in sig_text else ""
    sig = [int(g) for g in gammas.split(",") if g]
    vectors = (
        [[float(v) for v in a.split(";")] for a in arg_text.split("|")]
        if arg_text != "-"
        else []
    )
    args: list[object] = []
    for code in TABLE[name]:
        if code == "S":
            args.append(sig)
        elif code == "n":
            args.append(int(vectors.pop(0)[0]))
        elif code == "c":
            args.append([(0,) * 6] * CAPACITY)
        elif code in "LR" or code.isdigit():
            args.append(vectors.pop(0))
        elif code == "f":
            args.append(vectors.pop(0)[0])
        elif code in "OM":
            args.append([0.0] * (1 << (len(sig) * (1 + (code == "M")))))
    return args


def test_fresh_oracle_points_replay() -> None:
    """Given fresh oracle points, when ctypes replays them, then all 55 functions meet the bound."""
    names: set[str] = set()
    failures: list[str] = []
    for raw in FRESH.read_text(encoding="utf-8").splitlines():
        f = raw.split("\t")
        if raw.startswith(("#", "type\t")) or f[0] not in {"f64", "f32"}:
            continue
        # Wide table: type function case sig a..j error o scale k route_x.
        _, name, case, sig = f[:4]
        error, want, scale, k = f[19:23]
        if error != "-":
            continue  # error rows are checked by the error-kind tests, not by value
        cells = [c for c in f[4:19] if c != "-"]
        arg_text = "|".join(cells) if cells else "-"
        eps = 2.0**-23 if f[0] == "f32" else 2.0**-52
        args = fresh_args(name, sig, arg_text)
        got = flatten(
            Line(f[0], 0, name, case, [], [], 0, ""),
            args,
            getattr(algebra, name)(*args),
        )
        expected = [float(v) for v in want.split(";")]
        scales = [float(v) for v in scale.split(";")]
        if name == "two_term_zero_divisors":
            got = got[:1]
        if len(got) != len(expected):
            failures.append(f"{name} {case}: length {len(got)} vs {len(expected)}")
            continue
        for i, (g, o) in enumerate(zip(got, expected, strict=True)):
            if abs(g - o) > float(k) * eps * scales[i % len(scales)]:
                failures.append(f"{f[0]} {name} {case}[{i}]: {g!r} vs oracle {o!r}")
        names.add(name)
    assert not failures, failures[:MAX_SHOWN]
    assert len(names) == FUNCTION_COUNT, sorted(TABLE.keys() - names)


def test_version_matches_core_and_c_names_declared() -> None:
    """Given core VERSION and the C header, then the package version and ctypes names match."""
    cargo = re.search(
        r'^version = "([^"]+)"', (ROOT / "Cargo.toml").read_text(), re.MULTILINE
    )
    assert cargo is not None
    assert algebra.__version__ == cargo.group(1)
    header = (ROOT / "capi/include/ricemath_algebras.h").read_text()
    assert "rm_algebras_version(" in header
    for name in TABLE:
        assert re.search(rf"rm_algebras_(cd_|division_)?{name}\(", header), name
