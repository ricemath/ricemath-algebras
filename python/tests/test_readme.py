# Copyright (c) 2026 Kevin J. Rice
"""Given the PyPI readme, then its example runs and its text is written for package users."""

import ast
import re
import runpy
import subprocess
import sys
import tomllib
from pathlib import Path
from unittest import TestCase

import pytest

verify = TestCase().assertTrue

PYTHON = Path(__file__).resolve().parents[1]
README = PYTHON / "README.md"
FORBIDDEN = ("factory-progress", "dev-0", "owner", "path/to/")


def readme_text() -> str:
    """Return the text of python/README.md."""
    return README.read_text(encoding="utf-8")


def examples_and_outputs(document: str) -> list[tuple[str, str]]:
    """Return every Python example with its immediately following output block."""
    blocks = re.findall(r"```(\w+)\n(.*?)```", document, re.DOTALL)
    examples = []
    for index, (language, code) in enumerate(blocks):
        if language == "python":
            verify(index + 1 < len(blocks), code)
            output_language, output = blocks[index + 1]
            verify(output_language == "text", code)
            examples.append((code, output))
    verify(examples)
    return examples


def test_readme_example_output() -> None:
    """Given every page example, when run, then stdout equals its output block."""
    for code, expected in examples_and_outputs(readme_text()):
        completed = subprocess.run(
            [sys.executable, "-"],
            input=code,
            check=True,
            capture_output=True,
            text=True,
            timeout=5,
        )
        verify(completed.stdout == expected, (code, completed.stdout, expected))
        verify(not completed.stderr, completed.stderr)


def test_readme_sections() -> None:
    """Given the readme, when read, then the title and the required sections are present."""
    document = readme_text()
    verify(document.startswith("# pyrmathalgebras\n"))
    sections = (
        "Install",
        "Quick start",
        "Functions",
        "Errors",
        "Number types",
        "Accuracy",
        "Release notes",
        "Help",
    )
    verify(tuple(re.findall(r"^## (.+)$", document, re.MULTILINE)) == sections)
    for section in sections:
        verify(f"\n## {section}\n" in document, section)
    install = document.split("\n## Install\n", 1)[1].split("\n## ", 1)[0]
    verify("pip install pyrmathalgebras" in install)


def test_readme_links_are_absolute() -> None:
    """Given page links, when listed, then each is absolute or names a page heading."""
    document = readme_text()
    links = re.findall(r"\]\(([^)]*)\)", document) + re.findall(r"<([a-z]+:[^>]*)>", document)
    verify(links)
    for link in links:
        verify(link.startswith(("https://", "#")), link)
        if link.startswith("#"):
            headings = re.findall(r"^#{2,3} (.+)$", document, re.MULTILINE)
            anchors = {heading.lower().replace(" ", "-") for heading in headings}
            verify(link[1:] in anchors, link)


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
    verify(project["description"].endswith("."))
    verify({"quaternion", "octonion", "dual-numbers"} <= set(project["keywords"]))
    classifiers = project["classifiers"]
    for version in ("3.11", "3.12", "3.13", "3.14"):
        verify(f"Programming Language :: Python :: {version}" in classifiers)
    verify("Intended Audience :: Science/Research" in classifiers)
    verify("Topic :: Scientific/Engineering :: Mathematics" in classifiers)
    verify(not any(item.startswith("License ::") for item in classifiers))
    urls = project["urls"]
    for key in ("Homepage", "Documentation", "Repository", "Issues", "Changelog"):
        base = "https://github.com/ricemath/ricemath-algebras"
        suffix = {
            "Documentation": "/blob/main/docs/python.md",
            "Issues": "/issues",
            "Changelog": "/blob/main/CHANGELOG.md",
        }.get(key, "")
        verify(urls[key] == base + suffix, key)


def test_each_public_function_has_a_complete_section() -> None:
    """Given the public stubs, when compared, then every function has a full section."""
    document = readme_text()
    stub = ast.parse((PYTHON / "pyrmathalgebras/__init__.pyi").read_text())
    functions = [node for node in stub.body if isinstance(node, ast.FunctionDef)]
    sections = dict(
        re.findall(r"^### (\w+)\n(.*?)(?=^### |^## |\Z)", document, re.MULTILINE | re.DOTALL)
    )
    verify(len(re.findall(r"^### ", document, re.MULTILINE)) == len(functions))
    verify(set(sections) == {node.name for node in functions})
    shared = (PYTHON.parent / "docs/pages/functions.md").read_text()
    plain = dict(re.findall(r"^### (\w+)\n\n(\*\*In plain words:\*\*[^\n]+)", shared, re.MULTILINE))
    for node in functions:
        body = sections[node.name]
        verify(f"[`{node.name}`](#{node.name})" in document, node.name)
        if node.name in plain:
            verify(plain[node.name] in body, node.name)
        for label in ("Call", "Inputs", "Result", "Errors", "Example", "Method"):
            verify(f"**{label}:**" in body, (node.name, label))
        signature = ast.unparse(node).split(":\n", 1)[0].removeprefix("def ")
        for alias, full in (
            ("_G", "Sequence[int]"),
            ("_V", "Sequence[float]"),
            ("_O", "MutableSequence[float]"),
        ):
            signature = signature.replace(alias, full)
        verify(f"`{signature}`" in body, node.name)
        verify("| Name | Type | Unit | Meaning | Limits |" in body, node.name)
        for arg in node.args.args:
            verify(f"| `{arg.arg}` |" in body, (node.name, arg.arg))
        verify(len(examples_and_outputs(body)) == 1, node.name)


def test_page_footer_release_notes_and_shared_checks() -> None:
    """Given the page, when checked, then its shared footer and release facts are present."""
    checks = runpy.run_path(str(PYTHON.parent / "tools/check_pages.py"))
    document = readme_text()
    verify(document.splitlines()[2] == checks["LANGUAGES"])
    verify(document.rstrip().endswith(checks["FOOTER"]))
    notes = document.split("## Release notes\n", 1)[1].split("## Help", 1)[0]
    verify("0.1.2" in notes and "2026-12-14" in notes)
    verify("0.1.1" in notes and "2026-12-09" in notes)
    verify("CHANGELOG.md" in notes)
    errors, paragraphs = checks["check_functions"](
        (PYTHON.parent / "docs/pages/functions.md").read_text(),
        checks["root_functions"]((PYTHON.parent / "src/lib.rs").read_text()),
    )
    verify(not errors, errors)
    verify(not checks["check_page"]("python/README.md", document, paragraphs))


def test_examples_require_output_and_pair_each_block() -> None:
    """Given missing or multiple outputs, when extracted, then gaps fail and pairs stay separate."""
    first = "```python\nprint(1)\n```\n```text\n1\n```"
    second = "```python\nprint(2)\n```\n```text\n2\n```"
    verify(
        examples_and_outputs(first + "\n" + second)
        == [("print(1)\n", "1\n"), ("print(2)\n", "2\n")]
    )
    for invalid in (
        "",
        "```python\nprint(1)\n```",
        "```python\nprint(1)\n```\n```python\nprint(2)\n```",
    ):
        with pytest.raises(AssertionError):
            examples_and_outputs(invalid)
