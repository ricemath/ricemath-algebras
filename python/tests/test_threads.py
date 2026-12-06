#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given concurrent fixture calls, then their values and errors equal serial calls."""

from concurrent.futures import ThreadPoolExecutor
from itertools import chain, repeat
from time import monotonic
from unittest import TestCase

import ricemath_algebras as algebra
from test_replay import (
    CAUGHT,
    TABLE,
    Line,
    bits,
    decode,
    flatten,
    read_lines,
    results_text,
)

verify = TestCase().assertTrue
LIMIT_SECONDS = 20


def outcome(line: Line) -> tuple[object, ...]:
    """Call with fresh arguments and retain result bits or the complete error identity."""
    args, _ = decode(line)
    try:
        result = getattr(algebra, line.name)(*args)
    except CAUGHT as error:
        return (type(error), getattr(error, "status", None), getattr(error, "name", None))
    return ("value", *bits(flatten(line, args, result)))


def test_threads_equal_serial_bits() -> None:
    """Given eight threads, when every fixture runs four times, then serial bits agree in 20 s."""
    started = monotonic()
    lines, end = read_lines(results_text())
    verify(len(lines) == end)
    verify({line.name for line in lines} == set(TABLE))
    serial = [outcome(line) for line in lines]
    # The C library has no state. Each call makes its own detail struct, and ctypes.CDLL
    # releases the interpreter lock during the C call. No output buffer is shared here.
    with ThreadPoolExecutor(max_workers=8) as pool:
        concurrent = pool.map(outcome, chain.from_iterable(repeat(lines, 4)))
        for index, actual in enumerate(concurrent):
            verify(actual == serial[index % len(lines)], lines[index % len(lines)].at)
    verify(monotonic() - started < LIMIT_SECONDS)
