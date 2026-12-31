"""Check the text that a user reads for plan rows, task names and task-row wording.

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
WORK_NOTES: dict[str, str] = {}

TEXT_SUFFIXES = {".md", ".txt", ".html", ".json", ".yaml", ".yml"}

CITE_KEYS = re.compile(r"^\s*(?:-\s+)?(source|via|read|locator|note)\s*:\s*(.*)$")

RULES = [
    (re.compile(r"\bplan rows?\b", re.IGNORECASE),
     "`plan row`: a word of the work on the library; say what the user can do"),
    (re.compile(r"\bALGEBRAS(?:-[A-Z0-9]+){3,}"),
     "task name: remove it from the text"),
    (re.compile(r"\b(?:Row|task) `?ALGEBRAS-"),
     "`Row` or `task` before a task name: remove the words"),
    (re.compile(
        r"\bnot\s+(?:yet\s+)?(?:on|in)\s+(?:NuGet|Maven Central|npm|CPAN|PyPI|crates\.io)\b",
        re.IGNORECASE),
     ("registry absence: say the install command and the build steps, "
      "not that the package is absent")),
]


def scan_lines(lines: list[str], mode: str) -> list[tuple[int, str]]:
    """Return (line number, message) for each finding. mode is md, doc or cite."""
    found: list[tuple[int, str]] = []
    fenced = False
    for number, line in enumerate(lines, start=1):
        if mode == "doc":
            stripped = line.lstrip()
            if not stripped.startswith(("//!", "///")):
                continue
            text = stripped[3:]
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


def _doc_files() -> list[tuple[Path, str]]:
    """Return (path, mode) for the Markdown and text pages a user reads."""
    files = [(ROOT / name, "md")
             for name in ("README.md", "CHANGELOG.md") if (ROOT / name).is_file()]
    files += [(path, "md") for path in sorted(ROOT.glob("*/README.md"))
              if path.parent.name != "cobol"]
    files += [(path, "md") for path in sorted((ROOT / "docs").glob("*.md"))]
    for folder in ("docs/pages", "docs/guide", "docs/validation"):
        files += [(path, "md") for path in sorted((ROOT / folder).rglob("*"))
                  if path.is_file() and path.suffix in TEXT_SUFFIXES]
    return files


def targets() -> list[tuple[Path, str]]:
    """Return (path, mode) for every file that a user reads."""
    files = _doc_files()
    files += [(path, "cite") for path in sorted((ROOT / "spec").glob("*.yaml"))]
    # Generated forms inherit the documentation of the plain function.
    files += [(path, "doc") for path in sorted((ROOT / "src").rglob("*.rs"))
              if "generated" not in path.relative_to(ROOT / "src").parts]
    return files


def run_repository() -> tuple[list[str], int]:
    """Check every user-facing file; return the findings and the file count."""
    problems: list[str] = []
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


def _expect(failures: list[str], name: str, lines: list[str], mode: str,
            *, hits: bool) -> None:
    """Record a failure when the scan finds a problem differently from `hits`."""
    got = len(scan_lines(lines, mode))
    if (got > 0) != hits:
        expected = "a finding" if hits else "no finding"
        failures.append(f"{name}: expected {expected}, got {got}")


def self_test() -> int:
    """Run the built-in cases; return 0 when all pass."""
    failures: list[str] = []
    cases = [
        ("plan row fails", ["Each plan row is checked."], "md", True),
        ("plan rows fails", ["Two plan rows."], "md", True),
        ("task name fails", ["See ALGEBRAS-HYPER-BIG-FRACTIONS for it."], "md", True),
        ("Row before task name fails", ["Row `ALGEBRAS-HYPER-BIG`."], "md", True),
        ("task before task name fails", ["task ALGEBRAS-HYPER-BIG."], "md", True),
        ("COBOL name passes", ["The paragraph RM-ADD-OK is run."], "md", False),
        ("two words after prefix pass", ["ALGEBRAS-HYPER-BIG only."], "md", False),
        ("code block passes", ["```", "plan row", "```"], "md", False),
        ("doc comment fails", ["//! Row `ALGEBRAS-OCT-X-Y-Z`."], "doc", True),
        ("doc comment without marker passes", ["plan row"], "doc", False),
        ("citation source fails", ["  source: ALGEBRAS-OCT-X-Y-Z"], "cite", True),
        ("row key passes", ["row: ALGEBRAS-OCT-X-Y-Z"], "cite", False),
        ("registry absence fails", ["The package is not on NuGet yet."], "md", True),
        ("registry absence, not yet on PyPI, fails", ["Not yet on PyPI."], "md", True),
        ("install command passes",
         ["dotnet add package RiceMath.Algebras --version 0.1.2"], "md", False),
    ]
    for name, lines, mode, hits in cases:
        _expect(failures, name, lines, mode, hits=hits)

    if failures:
        for failure in failures:
            print(f"self-test FAIL: {failure}", file=sys.stderr)
        return 1
    print("self-test ok")
    return 0


def main(argv: list[str]) -> int:
    """Run the self-test, then check the repository; return the exit status."""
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
