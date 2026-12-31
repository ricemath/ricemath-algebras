"""Check the rustdoc sections of every public function.

Each `pub fn` in src/**/*.rs needs `# Usage`, `# Examples` and `# See also`, and
`# Errors` when it returns Result. Prints file:line and the missing sections;
exit 1 when any is missing.
"""
import pathlib
import re
import sys

FN = re.compile(r"^\s*pub\s+(?:const\s+)?fn\s+(\w+)")
SECTION = re.compile(r"^\s*///\s*#\s+(.+?)\s*$")


def signature(lines: list[str], start: int) -> str:
    """Return the text of the signature that starts at line index start."""
    text = ""
    for line in lines[start:start + 12]:
        text += line
        if "{" in line or line.rstrip().endswith(";"):
            break
    return text.split("{")[0]


def check(path: pathlib.Path) -> list[tuple[int, str, list[str]]]:
    """Return (line, name, missing sections) for each undocumented public function."""
    lines = path.read_text(encoding="utf-8").splitlines(keepends=True)
    bad = []
    for n, line in enumerate(lines):
        m = FN.match(line)
        if not m:
            continue
        sections = set()
        k = n - 1
        while k >= 0:
            s = lines[k].strip()
            if s.startswith("///"):
                h = SECTION.match(lines[k])
                if h:
                    sections.add(h.group(1))
            elif not s.startswith("#["):
                break
            k -= 1
        need = ["Usage", "Examples", "See also"]
        if re.search(r"->\s*Result\b", signature(lines, n)):
            need.append("Errors")
        missing = [x for x in need if x not in sections]
        if missing:
            bad.append((n + 1, m.group(1), missing))
    return bad


def main() -> int:
    """Check all files under src and return the exit code."""
    root = pathlib.Path(__file__).resolve().parents[2]
    failed = False
    for path in sorted((root / "src").rglob("*.rs")):
<<<<<<< HEAD
        # The generator supplies documentation for the derived forms.
        if path.is_relative_to(root / "src/generated"):
=======
        # Generated forms use the documentation of the plain function.
        if "generated" in path.relative_to(root / "src").parts:
>>>>>>> 1067aceda0e6cc214981b488601582a101a68ccb
            continue
        for line_no, name, missing in check(path):
            failed = True
            rel = path.relative_to(root)
            print(f"{rel}:{line_no}: pub fn {name}: missing # " + ", # ".join(missing))
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
