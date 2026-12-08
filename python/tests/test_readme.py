#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given the PyPI readme, then its example runs and its text is written for package users."""

import re
import subprocess
import sys
import tomllib
from pathlib import Path
from unittest import TestCase

verify = TestCase().assertTrue

PYTHON = Path(__file__).resolve().parents[1]
README = PYTHON / "README.md"
FORBIDDEN = ("factory-progress", "dev-0", "owner", "path/to/")


def readme_text() -> str:
    """Return the text of python/README.md."""
    return README.read_text(encoding="utf-8")


def example_and_output(document: str) -> tuple[str, str]:
    """Return the first python block and the first text block after it."""
    _, python_open, rest = document.partition("```python\n")
    verify(python_open)
    code, python_close, rest = rest.partition("```")
    verify(python_close and code.strip())
    _, text_open, rest = rest.partition("```text\n")
    verify(text_open)
    output, text_close, _ = rest.partition("```")
    verify(text_close and output.strip())
    return code, output


def test_readme_example_output() -> None:
    """Given the readme example, when run, then stdout equals the output block after it."""
    code, expected = example_and_output(readme_text())
    completed = subprocess.run(
        [sys.executable, "-c", code],
        check=True,
        capture_output=True,
        text=True,
        timeout=10,
    )
    verify(completed.stdout == expected, completed.stdout)
    verify(not completed.stderr, completed.stderr)


def test_readme_sections() -> None:
    """Given the readme, when read, then the title and the required sections are present."""
    document = readme_text()
    verify(document.startswith("# pyrmathalgebras\n"))
    for section in ("Install", "Example", "Rust core", "Licence"):
        verify(f"\n## {section}\n" in document, section)
    install = document.split("\n## Install\n", 1)[1].split("\n## ", 1)[0]
    verify("pip install pyrmathalgebras" in install)


def test_readme_links_are_absolute() -> None:
    """Given the readme, when its links are listed, then every link starts with https://."""
    document = readme_text()
    links = re.findall(r"\]\(([^)]*)\)", document) + re.findall(r"<([a-z]+:[^>]*)>", document)
    verify(links)
    for link in links:
        verify(link.startswith("https://"), link)


def test_readme_has_no_repository_work_text() -> None:
    """Given the readme, when searched, then no repository work text occurs."""
    document = readme_text()
    for word in FORBIDDEN:
        verify(word not in document, word)


def test_pyproject_uses_readme_file() -> None:
    """Given pyproject.toml, when parsed, then the readme is the file and the urls are set."""
    text = (PYTHON / "pyproject.toml").read_text(encoding="utf-8")
    verify('readme = "README.md"' in text)
    project = tomllib.loads(text)["project"]
    verify(project["readme"] == "README.md")
    verify(len(project["description"]) <= 120)
    urls = project["urls"]
    for key in ("Homepage", "Documentation", "Repository", "Issues"):
        verify(urls[key].startswith("https://"), key)
