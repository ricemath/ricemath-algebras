#!/usr/bin/env python3
"""Check the text that a user reads: no plan rows, no task names, no `Row` or `task` before a task name.

Reads README.md, CHANGELOG.md, */README.md (not cobol/), docs/*.md, docs/pages/, docs/guide/,
docs/validation/, the citation fields (source, via, read, locator, note) of spec/*.yaml, and the
doc comments (//! and ///) of src/. Lines inside fenced code blocks are skipped.
It does not read cobol/, PROVENANCE.md, PLAN.md, docs/planning/, docs/expansion/ or docs/sources/:
names such as RM-...-OK are real COBOL names there.

Fails, with file and line, on:
  - `plan row` and `plan rows`;
  - a task name: ALGEBRAS- and at least three more words in capitals joined by `-`;
  - `Row ` or `task ` before a task name that starts with ALGEBRAS-.

Usage: python3 -I tools/check_user_text.py          (check the repository)
       python3 -I tools/check_user_text.py --self-test
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

# Work notes in docs/ that no page links to. They are not user text. Each has a reason.
WORK_NOTES = {}

TEXT_SUFFIXES = {".md", ".txt", ".html", ".json", ".yaml", ".yml"}

CITE_KEYS = re.compile(r"^\s*(?:-\s+)?(source|via|read|locator|note)\s*:\s*(.*)$")

RULES = [
    (re.compile(r"\bplan rows?\b", re.IGNORECASE),
     "`plan row`: a word of the work on the library; say what the user can do"),
    (re.compile(r"\bALGEBRAS(?:-[A-Z0-9]+){3,}"),
     "task name: remove it from the text"),
    (re.compile(r"\b(?:Row|task) `?ALGEBRAS-"),
     "`Row` or `task` before a task name: remove the words"),
]


def scan_lines(lines, mode):
    """Return (line number, message) for each finding. mode is md, doc or cite."""
    found = []
    fenced = False
    for number, line in enumerate(lines, start=1):
        if mode == "doc":
            stripped = line.lstrip()
            if stripped.startswith("//!") or stripped.startswith("///"):
                text = stripped[3:]
            else:
                continue
        elif mode == "cite":
            match = CITE_KEYS.match(line)
            if not match:
                continue
            text = match.group(2)
        else:
            text = line
        if mode != "cite" and text.lstrip().startswith("```"):
            fenced = not fenced
            continue
        if fenced:
            continue
        for pattern, message in RULES:
            if pattern.search(text):
                found.append((number, message))
    return found


def targets():
    """Return (relative path, mode) for every file that a user reads."""
    files = []
    for name in ("README.md", "CHANGELOG.md"):
        if (ROOT / name).is_file():
            files.append((ROOT / name, "md"))
    for path in sorted(ROOT.glob("*/README.md")):
        if path.parent.name != "cobol":
            files.append((path, "md"))
    for path in sorted((ROOT / "docs").glob("*.md")):
        files.append((path, "md"))
    for folder in ("docs/pages", "docs/guide", "docs/validation"):
        for path in sorted((ROOT / folder).rglob("*")):
            if path.is_file() and path.suffix in TEXT_SUFFIXES:
                files.append((path, "md"))
    for path in sorted((ROOT / "spec").glob("*.yaml")):
        files.append((path, "cite"))
    for path in sorted((ROOT / "src").rglob("*.rs")):
        files.append((path, "doc"))
    return files


def run_repository():
    problems = []
    count = 0
    for path, mode in targets():
        rel = path.relative_to(ROOT).as_posix()
        if rel in WORK_NOTES:
            continue
        count += 1
        lines = path.read_text(encoding="utf-8").splitlines()
        for number, message in scan_lines(lines, mode):
            problems.append(f"{rel}:{number}: {message}")
    return problems, count


def self_test():
    failures = []

    def expect(name, lines, mode, hits):
        got = len(scan_lines(lines, mode))
        if (got > 0) != hits:
            failures.append(f"{name}: expected {'a finding' if hits else 'no finding'}, got {got}")

    expect("plan row fails", ["Each plan row is checked."], "md", True)
    expect("plan rows fails", ["Two plan rows."], "md", True)
    expect("task name fails", ["See ALGEBRAS-HYPER-BIG-FRACTIONS for it."], "md", True)
    expect("Row before task name fails", ["Row `ALGEBRAS-HYPER-BIG`."], "md", True)
    expect("task before task name fails", ["task ALGEBRAS-HYPER-BIG."], "md", True)
    expect("COBOL name passes", ["The paragraph RM-ADD-OK is run."], "md", False)
    expect("two words after prefix pass", ["ALGEBRAS-HYPER-BIG only."], "md", False)
    expect("code block passes", ["```", "plan row", "```"], "md", False)
    expect("doc comment fails", ["//! Row `ALGEBRAS-OCT-X-Y-Z`."], "doc", True)
    expect("doc comment without marker passes", ["plan row"], "doc", False)
    expect("citation source fails", ["  source: ALGEBRAS-OCT-X-Y-Z"], "cite", True)
    expect("row key passes", ["row: ALGEBRAS-OCT-X-Y-Z"], "cite", False)

    if failures:
        for failure in failures:
            print(f"self-test FAIL: {failure}", file=sys.stderr)
        return 1
    print("self-test ok")
    return 0


def main(argv):
    if "--self-test" in argv:
        return self_test()
    if self_test() != 0:
        return 1
    problems, count = run_repository()
    for problem in problems:
        print(problem, file=sys.stderr)
    if problems:
        print(f"check_user_text: {len(problems)} finding(s) in user text", file=sys.stderr)
        return 1
    print(f"check_user_text: ok ({count} files)")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
