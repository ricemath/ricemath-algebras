# Copyright (c) 2026 Kevin J. Rice
"""Given four threads, then rows equal the serial bits; the import keeps the GIL state."""

import os
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from unittest import TestCase

from test_replay import TABLE, read_lines, results_text
from test_threads import outcome

verify = TestCase().assertTrue
SOURCE = Path(__file__).resolve().parents[1]


def test_four_threads_equal_serial_bits() -> None:
    """Given four threads, when each replay row runs, then it has the serial bits."""
    lines, end = read_lines(results_text())
    verify(len(lines) == end)
    verify({line.name for line in lines} == set(TABLE))
    serial = [outcome(line) for line in lines]
    with ThreadPoolExecutor(max_workers=4) as pool:
        concurrent = list(pool.map(outcome, lines * 4))
    for index, actual in enumerate(concurrent):
        verify(actual == serial[index % len(lines)])


def test_import_keeps_the_gil_state() -> None:
    """Given a GIL-free interpreter, when the package is imported, then the GIL stays off."""
    env = dict(os.environ)
    if env.get("PYRMATHALGEBRAS_WHEEL") != "1":
        env["PYTHONPATH"] = str(SOURCE)
    done = subprocess.run(
        [
            sys.executable,
            "-c",
            "import sys\n"
            "check = getattr(sys, '_is_gil_enabled', None)\n"
            "before = None if check is None else check()\n"
            "import pyrmathalgebras\n"
            "after = None if check is None else check()\n"
            "print(before, after)\n",
        ],
        check=True,
        capture_output=True,
        text=True,
        timeout=30,
        env=env,
    )
    before, after = done.stdout.split()
    if before == "False":
        verify(after == "False")
