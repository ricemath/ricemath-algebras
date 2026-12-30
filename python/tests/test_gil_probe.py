"""Given a fresh process, then the import of the package does not turn the GIL on."""

import json
import os
import subprocess
import sys
import sysconfig
from pathlib import Path
from unittest import TestCase

SOURCE = Path(__file__).resolve().parents[1]
PROBE = Path(__file__).with_name("gil_probe.py")
verify = TestCase().assertTrue


def compare(values: list[bool], *, free_threaded: bool) -> bool:
    """Return True when the pair of values is right for this kind of Python."""
    before, after = values
    return (not before and not after) if free_threaded else before == after


def test_probe_in_fresh_process() -> None:
    """Given a fresh process, then the values are the same, or both False when free-threaded."""
    env = os.environ.copy()
    if env.get("PYRMATHALGEBRAS_WHEEL") != "1":
        env["PYTHONPATH"] = str(SOURCE)
    env["GIL_PROBE"] = str(PROBE)
    done = subprocess.run(
        [
            sys.executable,
            "-c",
            "import os, runpy; runpy.run_path(os.environ['GIL_PROBE'], run_name='__main__')",
        ],
        capture_output=True,
        text=True,
        check=True,
        env=env,
    )
    values = json.loads(done.stdout)
    free = bool(sysconfig.get_config_var("Py_GIL_DISABLED"))
    verify(compare(values, free_threaded=free))


def test_compare_rejects_wrong_pair() -> None:
    """Given a wrong pair, then compare says no."""
    verify(not compare([False, True], free_threaded=False))
    verify(not compare([False, True], free_threaded=True))
    verify(not compare([True, True], free_threaded=True))
    verify(compare([True, True], free_threaded=False))
    verify(compare([False, False], free_threaded=True))
