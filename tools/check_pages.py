"""Check docs/pages/functions.md and each page with `<!-- user-page -->`. Use --self-test."""

import pathlib
import re
import sys

B = "https://github.com/ricemath/ricemath-algebras/blob/main/"
U = B + "docs/pages/under-construction.md#"
_LANGS = [
    ("Rust", B + "README.md"),
    ("Go", B + "go/README.md"),
    ("Python", B + "python/README.md"),
    ("JavaScript and TypeScript", B + "wasm/js/README.md"),
    ("C", B + "docs/c-api.md"),
    ("R", B + "r/README.md"),
    ("Perl", B + "docs/perl.md"),
    ("Java", B + "java/README.md"),
    ("Ada (under construction)", U + "ada"),
    ("Kotlin", B + "kotlin/README.md"),
    ("Fortran", B + "fortran/README.md"),
    ("COBOL", B + "cobol/README.md"),
    ("MATLAB and Octave", B + "docs/matlab.md"),
    ("C# and .NET", B + "csharp/README.md"),
    ("Excel", B + "docs/excel.md"),
    ("PHP", B + "php/README.md"),
    ("Swift", B + "swift/README.md"),
    ("Visual Basic", B + "vb/README.md"),
]
LANGUAGES = "**Languages:** " + " | ".join(f"[{n}]({u})" for n, u in _LANGS)
ADA_LANGUAGES = LANGUAGES.replace(
    f"[Ada (under construction)]({U}ada)", f"[Ada]({B}docs/ada.md)"
)
FOOTER = (
    "---\n"
    "**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, "
    "who makes this library.\n\n"
    "Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence]("
    + B
    + "LICENSE-MIT) or the "
    "[Apache Licence 2.0](" + B + "LICENSE-APACHE), at your option.\n\n"
    "<!-- user-page -->"
)
MARK = "<!-- user-page -->"
REGISTRY_ABSENCE = re.compile(
    r"\bnot\s+(?:yet\s+)?(?:on|in)\s+(NuGet|Maven Central|npm|CPAN|PyPI|crates\.io)\b",
    re.IGNORECASE,
)
PREP = "<!-- package: in preparation -->"
BANNED = [
    "factory-progress",
    "dev-0",
    "PLAN.md",
    "mutants",
    "lint standard",
    "fixture",
    "route O",
    "route X",
    "not yet published",
    "names no overlap",
]
PAGES = [
    "README.md",
    "python/README.md",
    "wasm/js/README.md",
    "go/README.md",
    "r/README.md",
    "fortran/README.md",
    "cobol/README.md",
    "java/README.md",
    "csharp/README.md",
    "kotlin/README.md",
    "php/README.md",
    "swift/README.md",
    "vb/README.md",
]
MODULES = [
    "src/exact.rs",
    "src/big/ratio.rs",
    "src/exact_scalar.rs",
    "src/interval.rs",
    "src/expression.rs",
    "src/uncertainty.rs",
    "src/zero_divisors.rs",
    "src/integral.rs",
    "src/octonion_symmetry.rs",
    "src/octonion_table.rs",
    "src/fast.rs",
    "src/rotation.rs",
]
# Modules that are complete on the page only for the listed names (the rest is in the rustdoc).
PART_MODULES = {
    "src/matrix.rs": [
        "two_term_zero_divisors",
        "is_zero_divisor_pair",
        "zero_divisor_quartic",
        "left_determinant",
        "is_zero_divisor",
        "is_zero_divisor_float",
        "annihilator",
        "annihilator_float",
        "zero_divisor_planes",
    ],
    "src/cd.rs": ["basis_sign"],
    "src/division.rs": ["moufang_left", "moufang_right", "moufang_middle"],
    "src/exp_log.rs": ["sin", "cos", "sinh", "cosh"],
    "src/dual.rs": ["dual_asin", "dual_acos", "dual_asinh", "dual_acosh", "dual_atanh"],
    "src/split_complex.rs": ["split_sqrt", "split_sin", "split_cos"],
}
PUB_FN = re.compile(r"^( *)pub (?:const )?fn (\w+)", re.MULTILINE)
NO_RELEASE_NOTES = ("functions.md", "under-construction.md")
NOT_IN = re.compile(r"^Not in this language:\s*(.+)$", re.MULTILINE)
PLAIN = re.compile(r"^\*\*In plain words:\*\*[^\n]*(?:\n(?!\n)[^\n]*)*", re.MULTILINE)


def norm(name: str) -> str:
    """Compare names without case and without underscores."""
    return name.replace("_", "").lower()


def root_functions(lib: str) -> list[str]:
    """Return the function names that the crate root re-exports."""
    names: list[str] = []
    for body in re.findall(
        r"^pub use [\w:]+::(\{[^}]*\}|\w+);", lib, re.MULTILINE | re.DOTALL
    ):
        names.extend(i for i in re.findall(r"\w+", body) if i[0].islower())
    # Generated forms use the documentation of their plain functions.
    generated = set()
    for path in (pathlib.Path(__file__).resolve().parent.parent / "src/generated").glob("*.rs"):
        generated.update(re.findall(r"^pub fn (\w+)", path.read_text(), re.MULTILINE))
    return [name for name in names if name not in generated]


def sections(text: str) -> dict[str, str]:
    """Map the normalised name of each heading to the text of its section."""
    found: dict[str, str] = {}
    parts = re.split(r"^(#{1,6}) +(.+)$", text, flags=re.MULTILINE)
    for i in range(1, len(parts) - 2, 3):
        words = re.findall(r"\w+", parts[i + 1])
        if words:
            found[norm(words[0])] = parts[i + 2]
    return found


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
        found = PLAIN.search(secs.get(norm(name), ""))
        if found is None:
            errors.append(f"functions.md: {name} has no In plain words paragraph")
        else:
            paras[norm(name)] = found.group(0).strip()
    return errors, paras


def check_module(
    text: str, source: str, label: str, only: list[str] | None = None
) -> list[str]:
    """Check that each pub fn of a module has a section (function) or a table row (method).

    With `only`, check just those names, and report a name that the module does not have.
    """
    errors: list[str] = []
    heads = [norm(h) for h in re.findall(r"^### +`?(\w+)", text, re.MULTILINE)]
    found = sorted(set(PUB_FN.findall(source)))
    if only is not None:
        have = {name for _, name in found}
        errors += [
            f"{label}: {name} is not a pub fn of the module"
            for name in only
            if name not in have
        ]
        found = [(i, n) for i, n in found if n in only]
    for indent, name in found:
        if indent:
            if not re.search(rf"^\| `{name}\b", text, re.MULTILINE):
                errors.append(
                    f"functions.md: method {name} of {label} has no table row"
                )
        elif heads.count(norm(name)) != 1:
            errors.append(f"functions.md: no single ### section for {name} of {label}")
    return errors


def check_page(label: str, text: str, paras: dict[str, str]) -> list[str]:
    """Check one page; return the errors. A page without the user-page line is skipped."""
    if MARK not in text:
        return []
    errors = check_registry_claims(label, text)
    errors += check_page_header(label, text)
    if label.endswith(NO_RELEASE_NOTES) or PREP in text:
        return errors
    return errors + check_page_functions(label, text, paras)


def check_registry_claims(label: str, text: str) -> list[str]:
    """Find registry absence claims, except documented Python wheel rows."""
    return [
        f"{label}: registry availability claim {line.strip()!r}"
        for line in text.splitlines()
        if is_registry_claim(line) and not is_python_wheel_row(label, line)
    ]


def is_registry_claim(line: str) -> bool:
    """Return whether line claims a package is absent from a registry."""
    return REGISTRY_ABSENCE.search(line) is not None


def is_python_wheel_row(label: str, line: str) -> bool:
    """Keep the documented platform-specific Python wheel exceptions."""
    return label == "python/README.md" and line.startswith(
        ("| Other systems with Rust", "| Free-threaded Python")
    )


def check_page_header(label: str, text: str) -> list[str]:
    """Check shared page headings and user-facing text rules."""
    errors = []
    if LANGUAGES not in text and ADA_LANGUAGES not in text:
        errors.append(f"{label}: the Languages line is missing")
    if FOOTER not in text:
        errors.append(f"{label}: the footer text is missing")
    if not label.endswith(NO_RELEASE_NOTES) and "\n## Release notes" not in "\n" + text:
        errors.append(f"{label}: ## Release notes is missing")
    head, _, _ = text.partition("\n## Technical notes")
    errors += [f"{label}: banned text {w!r}" for w in BANNED if w in head]
    return errors


def check_page_functions(label: str, text: str, paras: dict[str, str]) -> list[str]:
    """Check function documentation and language omissions on a page."""
    left_out = {
        norm(n.removeprefix("New") if n.startswith("New") else n)
        for m in NOT_IN.finditer(text)
        for n in re.findall(r"[\w]+", m.group(1))
    }
    secs = {
        k[3:] if k.startswith("new") and k[3:] in paras else k: v
        for k, v in sections(text).items()
    }
    return check_documented_functions(label, text, paras, secs, left_out)


def check_documented_functions(
    label: str,
    text: str,
    paras: dict[str, str],
    secs: dict[str, str],
    left_out: set[str],
) -> list[str]:
    """Compare available function paragraphs with page sections."""
    errors = []
    for key, para in paras.items():
        if key in secs:
            if para not in text:
                errors.append(
                    f"{label}: In plain words of {key} differs from functions.md"
                )
        elif key not in left_out:
            errors.append(
                f"{label}: function {key} is not documented and has no Not in this language"
            )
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
    for module in MODULES:
        mpath = root / module
        if not mpath.exists():
            errors.append(f"{module} is missing")
        else:
            errors += check_module(ftext, mpath.read_text(), module)
    for module, names in PART_MODULES.items():
        mpath = root / module
        if not mpath.exists():
            errors.append(f"{module} is missing")
        else:
            errors += check_module(ftext, mpath.read_text(), module, names)
    files = [root / p for p in PAGES]
    files += sorted((root / "docs").glob("*.md")) + sorted(
        (root / "docs/pages").glob("*.md")
    )
    for path in files:
        if path.name != "functions.md" and path.exists():
            errors += check_page(str(path.relative_to(root)), path.read_text(), paras)
    return errors


def prep_faults(good: str, body: str, paras: dict[str, str]) -> list[str]:
    """Check the in-preparation rule: no function text is needed only with the marker line."""
    page = good.replace(body, "## Release notes\n\nNo release yet.")
    failed = []
    if not check_page("p.md", page, paras):
        failed.append("page without the in preparation line accepted")
    if check_page("p.md", page.replace("# X\n", "# X\n\n" + PREP + "\n"), paras):
        failed.append("in preparation page rejected")
    return failed


def self_test() -> int:
    """Check that each fault is found and a good page passes."""
    failed = page_self_test()
    failed += module_self_test()
    if failed:
        print("self-test failed:", ", ".join(failed))
        return 1
    print("check_pages self-test ok")
    return 0


def page_self_test() -> list[str]:
    """Check user-page failures and valid exceptions."""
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
        "registry absence claim": good.replace(
            "## Release notes", "The package is not on NuGet yet.\n\n## Release notes"
        ),
    }
    failed = [k for k, t in bad.items() if not check_page("p.md", t, paras)]
    registry_error = check_page(
        "example/README.md",
        good.replace("## Release notes", "The package is not on NuGet yet.\n\n## Release notes"),
        paras,
    )
    if not registry_error or "example/README.md" not in registry_error[0]:
        failed.append("registry absence check did not name page")
    ok = {
        "good page rejected": good,
        "Ada page link rejected": good.replace(LANGUAGES, ADA_LANGUAGES),
        "Not in this language line ignored": bad["missing function"]
        + "\nNot in this language: norm",
        "Technical notes not exempt": bad["banned text"].replace(
            "\n\nSee", "\n\n## Technical notes\n\nSee"
        ),
        "page without marker checked": "no marker PLAN.md",
    }
    failed += [k for k, t in ok.items() if check_page("p.md", t, paras)]
    failed += prep_faults(good, body, paras)
    return failed


def module_self_test() -> list[str]:
    """Check module-documentation failures."""
    failed = []
    if len(check_functions("### norm\n\nno plain words\n", ["norm", "mul"])[0]) != 2:
        failed.append("functions.md faults")
    page = "### Thing\n\n| `go()` | Goes. |\n\n### run_it\n\ntext\n"
    src = "pub fn run_it() {}\nimpl Thing {\n    pub const fn go(self) {}\n}\n"
    if check_module(page, src, "m.rs"):
        failed.append("module check rejects a good page")
    if len(check_module(page, src + "pub fn added() {}\n", "m.rs")) != 1:
        failed.append("missing function name")
    if len(check_module(page, src + "    pub fn added(self) {}\n", "m.rs")) != 1:
        failed.append("missing method name")
    if len(check_module(page, "pub const fn added() {}\n", "m.rs")) != 1:
        failed.append("missing const fn name")
    if check_module(page, src + "pub fn added() {}\n", "m.rs", ["run_it"]):
        failed.append("only list ignored")
    if len(check_module(page, src + "pub fn added() {}\n", "m.rs", ["added"])) != 1:
        failed.append("only list misses a name")
    if len(check_module(page, src, "m.rs", ["gone"])) != 1:
        failed.append("only list accepts an unknown name")
    return failed


def main() -> int:
    """Run the check or the self-test."""
    if "--self-test" in sys.argv:
        return self_test()
    errors = run(pathlib.Path(__file__).resolve().parent.parent)
    print(*errors, sep="\n")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
