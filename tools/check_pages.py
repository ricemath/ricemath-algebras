"""Check the user pages: docs/pages/functions.md and each page with the line `<!-- user-page -->`.

Standard library only. Run with --self-test to check that each fault is found.
"""

import pathlib
import re
import sys

B = "https://github.com/ricemath/ricemath-algebras/blob/main/"
U = B + "docs/pages/under-construction.md#"
_LANGS = [
    ("Rust", B + "README.md"), ("Go", B + "go/README.md"), ("Python", B + "python/README.md"),
    ("JavaScript and TypeScript", B + "wasm/js/README.md"), ("C", B + "docs/c-api.md"),
    ("R (under construction)", U + "r"), ("Perl", B + "docs/perl.md"),
    ("Java (under construction)", U + "java"), ("Ada (under construction)", U + "ada"),
    ("Kotlin (under construction)", U + "kotlin"), ("Fortran (under construction)", U + "fortran"),
    ("MATLAB and Octave", B + "docs/matlab.md"), ("C# and .NET (under construction)", U + "csharp"),
    ("Excel", B + "docs/excel.md"), ("PHP (under construction)", U + "php"),
    ("Swift (under construction)", U + "swift"), ("Visual Basic (under construction)", U + "vb"),
]
LANGUAGES = "**Languages:** " + " | ".join(f"[{n}]({u})" for n, u in _LANGS)
FOOTER = (
    "---\n"
    "**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, "
    "who makes this library.\n\n"
    "Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence]("
    + B + "LICENSE-MIT) or the "
    "[Apache Licence 2.0](" + B + "LICENSE-APACHE), at your option.\n\n"
    "<!-- user-page -->"
)
MARK = "<!-- user-page -->"
BANNED = ["factory-progress", "dev-0", "PLAN.md", "mutants", "lint standard", "fixture", "route O",
          "route X", "not yet published", "names no overlap"]
PAGES = ["README.md", "python/README.md", "wasm/js/README.md", "go/README.md"]
NO_RELEASE_NOTES = ("functions.md", "under-construction.md")
NOT_IN = re.compile(r"^Not in this language:\s*(.+)$", re.MULTILINE)
PLAIN = re.compile(r"^\*\*In plain words:\*\*[^\n]*(?:\n(?!\n)[^\n]*)*", re.MULTILINE)


def norm(name: str) -> str:
    """Compare names without case and without underscores."""
    return name.replace("_", "").lower()


def root_functions(lib: str) -> list[str]:
    """Return the function names that the crate root re-exports."""
    names: list[str] = []
    for body in re.findall(r"^pub use [\w:]+::(\{[^}]*\}|\w+);", lib, re.MULTILINE | re.DOTALL):
        names.extend(i for i in re.findall(r"\w+", body) if i[0].islower())
    return names


def sections(text: str) -> dict[str, str]:
    """Map the normalised name of each heading to the text of its section."""
    found: dict[str, str] = {}
    parts = re.split(r"^(#{1,6}) +(.+)$", text, flags=re.MULTILINE)
    for i in range(1, len(parts) - 2, 3):
        words = re.findall(r"\w+", parts[i + 1])
        if words:
            found[norm(words[0])] = parts[i + 2]
    return found


def plain_of(section: str) -> str | None:
    """Return the In plain words paragraph of a section."""
    found = PLAIN.search(section)
    return found.group(0).strip() if found else None


def check_functions(text: str, names: list[str]) -> tuple[list[str], dict[str, str]]:
    """Check functions.md against the public names; return the errors and the paragraphs."""
    errors: list[str] = []
    heads = [norm(h) for h in re.findall(r"^### +`?(\w+)", text, re.MULTILINE)]
    paras: dict[str, str] = {}
    secs = sections(text)
    for name in names:
        if heads.count(norm(name)) != 1:
            errors.append(f"functions.md: no single ### section for {name}")
            continue
        para = plain_of(secs.get(norm(name), ""))
        if para is None:
            errors.append(f"functions.md: {name} has no In plain words paragraph")
        else:
            paras[norm(name)] = para
    return errors, paras


def check_page(label: str, text: str, paras: dict[str, str]) -> list[str]:
    """Check one page; return the errors. A page without the user-page line is skipped."""
    if MARK not in text:
        return []
    errors: list[str] = []
    if LANGUAGES not in text:
        errors.append(f"{label}: the Languages line is missing")
    if FOOTER not in text:
        errors.append(f"{label}: the footer text is missing")
    if not label.endswith(NO_RELEASE_NOTES) and "\n## Release notes" not in "\n" + text:
        errors.append(f"{label}: ## Release notes is missing")
    head, _, _ = text.partition("\n## Technical notes")
    errors += [f"{label}: banned text {w!r}" for w in BANNED if w in head]
    if label.endswith(NO_RELEASE_NOTES):
        return errors
    left_out = {norm(n.removeprefix("New") if n.startswith("New") else n)
                for m in NOT_IN.finditer(text) for n in re.findall(r"[\w]+", m.group(1))}
    secs = {k[3:] if k.startswith("new") and k[3:] in paras else k: v
            for k, v in sections(text).items()}
    for key, para in paras.items():
        if key in secs:
            if para not in text:
                errors.append(f"{label}: In plain words of {key} differs from functions.md")
        elif key not in left_out:
            errors.append(f"{label}: function {key} is not documented and has no Not in this language")
    return errors


def run(root: pathlib.Path) -> list[str]:
    """Check the repository under root."""
    names = root_functions((root / "src/lib.rs").read_text())
    fpath = root / "docs/pages/functions.md"
    if not fpath.exists():
        return ["docs/pages/functions.md is missing"]
    ftext = fpath.read_text()
    errors, paras = check_functions(ftext, names)
    if MARK in ftext:
        errors += check_page("docs/pages/functions.md", ftext, paras)
    else:
        errors.append("functions.md: no user-page line")
    files = [root / p for p in PAGES]
    files += sorted((root / "docs").glob("*.md")) + sorted((root / "docs/pages").glob("*.md"))
    for path in files:
        if path.name == "functions.md" or not path.exists():
            continue
        errors += check_page(str(path.relative_to(root)), path.read_text(), paras)
    return errors


def self_test() -> int:
    """Check that each fault is found and a good page passes."""
    para = "**In plain words:** Tells you the size."
    p2 = "**In plain words:** Tells you the length."
    paras = {"norm": para, "rafterlength": p2}
    body = f"## Release notes\n\nNew.\n\n### RafterLength\n\n{p2}\n\n### Norm\n\n{para}"
    good = f"# X\n\n{LANGUAGES}\n\n{body}\n\n{FOOTER}\n"
    bad = {
        "missing function": good.replace("### Norm", "### Other"),
        "changed words": good.replace("the size.", "the width."),
        "missing footer": good.replace(FOOTER, MARK),
        "banned text": good + "\nSee PLAN.md.\n",
        "missing languages": good.replace(LANGUAGES, ""),
        "missing release notes": good.replace("## Release notes", "## News"),
    }
    failed = [k for k, t in bad.items() if not check_page("p.md", t, paras)]
    if check_page("p.md", good, paras):
        failed.append("good page rejected")
    if check_page("p.md", bad["missing function"] + "\nNot in this language: norm\n", paras):
        failed.append("Not in this language line ignored")
    exempt = bad["banned text"].replace("\n\nSee", "\n\n## Technical notes\n\nSee")
    if check_page("p.md", exempt, paras):
        failed.append("Technical notes section not exempt")
    if check_page("p.md", "no marker PLAN.md", paras):
        failed.append("page without marker checked")
    fe, _ = check_functions("### norm\n\nno plain words\n", ["norm", "mul"])
    if len(fe) != 2:
        failed.append("functions.md faults not found")
    if failed:
        print("self-test failed:", ", ".join(failed))
        return 1
    print("check_pages self-test ok")
    return 0


def main() -> int:
    """Run the check or the self-test."""
    if "--self-test" in sys.argv:
        return self_test()
    errors = run(pathlib.Path(__file__).resolve().parent.parent)
    for e in errors:
        print(e)
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
