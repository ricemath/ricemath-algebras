# Copyright (c) 2026 Kevin J. Rice
"""Given the PyPI page documents, then they exist, link correctly and their code runs."""

import re
import subprocess
import sys
import tomllib
from pathlib import Path
from unittest import TestCase

verify = TestCase().assertTrue

ROOT = Path(__file__).resolve().parents[2]
PYTHON = ROOT / "python"
DOCS = ROOT / "docs"
NAMES = ("python-install.md", "python-wheels.md", "python-notes.md")
BASE = "https://github.com/ricemath/ricemath-algebras/blob/main/"
URL_KEYS = {"Install": "python-install.md", "Wheels": "python-wheels.md"}
URL_KEYS["Python notes"] = "python-notes.md"
FORBIDDEN = ("factory-progress", "dev-0", "owner", "path/to/")
LINK = re.compile(r"\]\(([^)]*)\)")


def text_of(name: str) -> str:
    """Return the text of a document in docs/."""
    return (DOCS / name).read_text(encoding="utf-8")


def test_the_documents_exist_and_start_with_a_title() -> None:
    """Given the three documents, when read, then each exists and starts with a heading."""
    for name in NAMES:
        verify((DOCS / name).is_file(), name)
        verify(text_of(name).startswith("# "), name)


def test_relative_links_point_to_existing_files() -> None:
    """Given the documents, when their links are listed, then each relative link has a file."""
    for name in NAMES:
        for link in LINK.findall(text_of(name)):
            if link.startswith(("https://", "#")):
                continue
            target = (DOCS / link.split("#", 1)[0]).resolve()
            verify(target.exists(), (name, link))


def test_pyproject_has_the_url_keys() -> None:
    """Given pyproject.toml, when parsed, then the new URL keys are absolute main-branch URLs."""
    with (PYTHON / "pyproject.toml").open("rb") as handle:
        urls = tomllib.load(handle)["project"]["urls"]
    for key, name in URL_KEYS.items():
        verify(urls[key] == BASE + "docs/" + name, key)
    verify((ROOT / "CHANGELOG.md").is_file())
    verify(urls["Changelog"] == BASE + "CHANGELOG.md")
    for key in ("Homepage", "Documentation", "Repository", "Issues"):
        verify(urls[key].startswith("https://"), key)


def test_the_readme_links_the_documents() -> None:
    """Given python/README.md, when read, then it links the three documents."""
    readme = (PYTHON / "README.md").read_text(encoding="utf-8")
    for name in NAMES:
        verify(BASE + "docs/" + name in readme, name)


def test_no_work_text_in_the_documents() -> None:
    """Given the documents, when searched, then no repository work text occurs."""
    for name in NAMES:
        document = text_of(name)
        for word in FORBIDDEN:
            verify(word not in document, (name, word))


def test_the_python_blocks_run() -> None:
    """Given the install and notes documents, when each python block runs, then none fails."""
    count = 0
    for name in ("python-install.md", "python-notes.md"):
        for block in re.findall(r"```python\n(.*?)```", text_of(name), re.DOTALL):
            if block.startswith("# not run"):
                continue
            count += 1
            completed = subprocess.run(
                [sys.executable, "-"],
                input=block,
                capture_output=True,
                text=True,
                timeout=20,
                check=False,
            )
            verify(completed.returncode == 0, (name, completed.stderr))
    verify(count >= 2)
