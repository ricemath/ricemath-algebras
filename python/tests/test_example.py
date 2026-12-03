#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given the Python document, then its runnable example and public API stay current."""

import re
import subprocess
import sys
from pathlib import Path
from unittest import TestCase

import ricemath_algebras as algebra
from test_replay import TABLE as TABLE_NAMES

verify = TestCase().assertTrue

ROOT = Path(__file__).resolve().parents[2]


def expected_output(document: str, example: str) -> str:
    """Extract the nonempty text block immediately after the example marker."""
    marker = f"<!-- expected output of {example} -->"
    verify(document.count(marker) == 1)
    block = document.split(marker)[1].lstrip()
    verify(block.startswith("```text\n"))
    output, closing, _ = block.removeprefix("```text\n").partition("```")
    verify(closing and output.strip())
    return output


def test_example_output() -> None:
    """Given the example, when run, then stdout equals both Python and C document blocks."""
    document = (ROOT / "docs/python.md").read_text(encoding="utf-8")
    expected = expected_output(document, "python/examples/example.py")
    c_document = (ROOT / "docs/c-api.md").read_text(encoding="utf-8")
    verify(expected == expected_output(c_document, "capi/examples/example.c"))
    command = [sys.executable, str(ROOT / "python/examples/example.py")]
    completed = subprocess.run(
        command,
        check=True,
        capture_output=True,
        text=True,
        timeout=10,
        cwd=ROOT,
    )
    verify(completed.stdout == expected)
    verify(not completed.stderr)


def test_document_sections_and_api() -> None:
    """Given the document, when inspected, then required sections and every public name exist."""
    document = (ROOT / "docs/python.md").read_text(encoding="utf-8")
    for section in ("Status", "Why ctypes", "Setup", "API", "Threads", "Equal bits", "Example"):
        verify(f"## {section}\n" in document)
    api = document.split("## API\n", 1)[1].split("\n## ", 1)[0]
    names = re.findall(r"^\| `([a-z_0-9]+)\(.*?\)` \|", api, re.MULTILINE)
    verify(len(names) == len(set(names)))
    verify(set(algebra.__all__) <= set(names))
    verify(set(TABLE_NAMES) <= set(names))
