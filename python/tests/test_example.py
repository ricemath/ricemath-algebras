# Copyright (c) 2026 Kevin J. Rice
"""Given the Python document, then its runnable example and public API stay current."""

import re
import subprocess
import sys
from pathlib import Path

import ricemath_algebras as algebra

ROOT = Path(__file__).resolve().parents[2]


def expected_output(document: str, example: str) -> str:
    """Extract the nonempty text block immediately after the example marker."""
    marker = f"<!-- expected output of {example} -->"
    assert document.count(marker) == 1
    block = document.split(marker)[1].lstrip()
    assert block.startswith("```text\n")
    output, closing, _ = block.removeprefix("```text\n").partition("```")
    assert closing and output.strip()
    return output


def test_example_output() -> None:
    """Given the example, when run, then stdout equals both Python and C document blocks."""
    document = (ROOT / "docs/python.md").read_text(encoding="utf-8")
    expected = expected_output(document, "python/examples/example.py")
    c_document = (ROOT / "docs/c-api.md").read_text(encoding="utf-8")
    assert expected == expected_output(c_document, "capi/examples/example.c")
    completed = subprocess.run(  # trusted repository example, no shell
        [sys.executable, str(ROOT / "python/examples/example.py")],
        check=True,
        capture_output=True,
        text=True,
        timeout=10,
        cwd=ROOT,
    )
    assert completed.stdout == expected
    assert not completed.stderr


def test_document_sections_and_api() -> None:
    """Given the document, when inspected, then required sections and every public name exist."""
    document = (ROOT / "docs/python.md").read_text(encoding="utf-8")
    for section in ("Status", "Why ctypes", "Setup", "API", "Threads", "Equal bits", "Example"):
        assert f"## {section}\n" in document
    api = document.split("## API\n", 1)[1].split("\n## ", 1)[0]
    names = re.findall(r"^\| `([a-z_0-9]+)\(.*?\)` \|", api, re.MULTILINE)
    assert len(names) == len(set(names))
    assert set(algebra.__all__) <= set(names)
    assert set(TABLE_NAMES) <= set(names)


# Include the named-import surface as well as the original wildcard exports.
from test_replay import TABLE as TABLE_NAMES
