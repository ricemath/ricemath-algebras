# Copyright (c) 2026 Kevin J. Rice
"""Given the PyPI readme, then its examples run and its text is written for package users."""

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
SECTIONS = (
    "Install",
    "Quick start",
    "Functions",
    "Errors",
    "Number types",
    "Accuracy",
    "Release notes",
    "Help",
)
FUNCTION_PARTS = (
    "- **In plain words:**",
    "- **Call:**",
    "- **Inputs:**",
    "- **Result:**",
    "- **Errors:**",
    "- **Example:**",
    "- **Method:**",
)
EXAMPLE = re.compile(r"```python\n((?:(?!```).)*)```\n\nOutput:\n\n```text\n((?:(?!```).)*)```\n", re.DOTALL)


def readme_text() -> str:
    """Return the text of python/README.md."""
    return README.read_text(encoding="utf-8")


def examples(document: str) -> list[tuple[str, str]]:
    """Return each python block with the output block that follows it."""
    return EXAMPLE.findall(document)


def public_names() -> list[str]:
    """Return the public function names of the package, from its type stubs."""
    stub = (PYTHON / "pyrmathalgebras" / "__init__.pyi").read_text(encoding="utf-8")
    return re.findall(r"^def (\w+)\(", stub, re.MULTILINE)


def test_readme_examples_output() -> None:
    """Given each readme example, when run, then stdout equals the output block after it."""
    found = examples(readme_text())
    verify(len(found) > len(public_names()))
    for code, expected in found:
        completed = subprocess.run(
            [sys.executable, "-I", "-c", "import sys; sys.path.insert(0, sys.argv[1]); exec(sys.stdin.read())", str(PYTHON)],
            input=code,
            check=True,
            capture_output=True,
            text=True,
            timeout=20,
        )
        verify(completed.stdout == expected, f"{code}\n{completed.stdout}")
        verify(not completed.stderr, completed.stderr)


def test_readme_sections() -> None:
    """Given the readme, when read, then the title and the sections are in the new order."""
    document = readme_text()
    verify(document.startswith("# pyrmathalgebras\n"))
    heads = re.findall(r"^## (.+)$", document, re.MULTILINE)
    positions = [heads.index(name) for name in SECTIONS]
    verify(positions == sorted(positions), positions)
    install = document.split("\n## Install\n", 1)[1].split("\n## ", 1)[0]
    verify("pip install pyrmathalgebras" in install)
    verify("import pyrmathalgebras" in install)
    verify(document.rstrip().endswith("<!-- user-page -->"))
    verify("justanyone.com" in document)


def test_every_function_has_a_section() -> None:
    """Given the type stubs, when compared with the readme, then each function has all its parts."""
    document = readme_text()
    functions = document.split("\n## Functions\n", 1)[1].split("\n## Errors\n", 1)[0]
    for name in public_names():
        verify(f"\n### `{name}`\n" in functions, name)
        section = functions.split(f"\n### `{name}`\n", 1)[1].split("\n### ", 1)[0]
        for part in FUNCTION_PARTS:
            verify(part in section, f"{name}: {part}")
        verify(f"(#{name})" in functions, name)


def test_readme_links_are_absolute() -> None:
    """Given the readme, when its links are listed, then each is absolute or inside the page."""
    document = readme_text()
    links = re.findall(r"\]\(([^)]*)\)", document) + re.findall(r"<([a-z]+:[^>]*)>", document)
    verify(links)
    for link in links:
        verify(link.startswith(("https://", "#")), link)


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
    verify(project["keywords"])
    verify(not any(c.startswith("License ::") for c in project["classifiers"]))
    urls = project["urls"]
    for key in ("Homepage", "Documentation", "Repository", "Issues", "Changelog"):
        verify(urls[key].startswith("https://github.com/ricemath/ricemath-algebras"), key)
