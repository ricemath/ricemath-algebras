"""Leave out the gate steps of the languages that a change does not touch.

This is for a review (SKYBUILD_REVIEW_BASE names the base commit), not for the merge gate.
Usage: python3 -I tools/gate_scope.py OUT          write the shorter gate to OUT
       python3 -I tools/gate_scope.py --self-test  check the rules against tools/gate.sh

A step of tools/gate.sh starts at a line `step "..."`; the first words of its title name its
language. Exit code 3 means that the whole gate must run: a changed file is not known, or git or
the shell reports an error.
"""

import asyncio
import os
import re
import sys
from functools import cache
from pathlib import Path
from shlex import quote

ROOT = Path(__file__).resolve().parent.parent
GATE = ROOT / "tools/gate.sh"
WHOLE = 3
# Language: the start of its step titles, its folders, and the names of its pages and tools.
LANGUAGES = {
    "wasm": (r"WebAssembly|wasm", ("wasm/",), ("wasm",)),
    "excel": (r"Excel(?! XLL)", ("excel/",), ("excel",)),
    "xll": (
        r"XLL|Excel XLL",
        ("excel-xll/", "xll/"),
        ("excel-xll", "excel_xll", "xll"),
    ),
    "sheets": (r"Google Sheets", ("sheets/",), ("sheets",)),
    "libreoffice": (r"LibreOffice", ("libreoffice/",), ("libreoffice",)),
    "python": (r"Python", ("python/",), ("python",)),
    "go": (r"Go", ("go/",), ("go",)),
    "ada": (r"Ada", ("ada/",), ("ada",)),
    "r": (r"R|R package", ("r/",), ("r",)),
    "perl": (r"Perl", ("perl/",), ("perl",)),
    "java": (r"Java(?!Script)", ("java/",), ("java",)),
    "kotlin": (r"Kotlin", ("kotlin/",), ("kotlin",)),
    "csharp": (r"C#", ("csharp/",), ("csharp",)),
    "vb": (r"Visual Basic", ("vb/",), ("vb",)),
    "fortran": (r"Fortran", ("fortran/",), ("fortran",)),
    "cobol": (r"COBOL", ("cobol/",), ("cobol",)),
    "matlab": (r"MATLAB", ("matlab/",), ("matlab",)),
    "php": (r"PHP", ("php/",), ("php",)),
    "swift": (r"Swift", ("swift/",), ("swift",)),
}
# The steps of the key use what the steps of the value make or test.
NEEDS = {
    "excel": ("wasm",),
    "sheets": ("wasm",),
    "xll": ("excel",),
    "kotlin": ("java",),
    "vb": ("csharp",),
}
# Slow steps that a change of languages only does not need.
CORE = re.compile(
    r"(cargo (fmt|check|test|clippy|doc)|feature exact|SIMD|no_std|ARM64|Microcontroller|"
    r"(crate|crates\.io) package)\b"
)
NEUTRAL = ("CHANGELOG.d/", "PROVENANCE.d/", "docs/")
NEUTRAL_FILES = {"AGENTS.md", "CLAUDE.md", "README.md", "CHANGELOG.md", "PROVENANCE.md"}
LINT_OWNERS = {
    "ruff.toml": "python",
    "ruff-baseline.toml": "python",
    "clippy.toml": "rust",
    "tsconfig.lint.json": "wasm",
}
STEP = re.compile(r'^step "([^"]*)"')
PATH = re.compile(r"^(export )?PATH=", re.MULTILINE)
SETUP = re.compile(r"\s*(#.*|(export\s+)?[A-Za-z_]\w*=.*|export( \w+)+)?$")
ARRAY_SETUP = re.compile(
    r"(?m)^[A-Za-z_]\w*=\(\)\nwhile [^\n]*; do [^\n]*; done < <\(\n[^\n]*\n\)\n*$"
)
END = re.compile(r"^(# A step of a task|for \w+ in tools/gate\.d/|printf '\\nGATE GREEN)")


def owner(name: str) -> str | None:
    """Return the language of a changed file, "" for a neutral file and None for each other file."""
    if name.startswith("tests/") or (
        name.startswith("tools/lint/") and Path(name).name in LINT_OWNERS
    ):
        return "rust" if name.startswith("tests/") else LINT_OWNERS[Path(name).name]
    if name.startswith(("tools/gate.d/", "tools/language_gaps/", "tools/lint/")):
        aliases = {stem: lang for lang, (_, _, stems) in LANGUAGES.items() for stem in stems}
        pattern = "|".join(sorted(aliases, key=len, reverse=True))
        found = {
            aliases[match[1]]
            for match in re.finditer(rf"(?:^|[-_.])({pattern})(?=[-_.]|$)", Path(name).name)
        }
        return found.pop() if len(found) == 1 else None
    for lang, (_, folders, stems) in LANGUAGES.items():
        if name.startswith(folders):
            return lang
        for stem in stems:
            own = (
                rf"(docs/{stem}\.md|docs/{stem}/.+|tools/{stem}/.+|"
                rf"tools/gen_{stem}(?:_\w+)?\.\w+|tools/{stem}_\w+\.md)"
            )
            if re.fullmatch(own, name):
                return lang
    if name in NEUTRAL_FILES or name.startswith(NEUTRAL):
        return ""
    return None


def kept(changed: list[str]) -> set[str] | None:
    """Return the languages whose steps run, or None for the whole gate."""
    owners = [owner(name) for name in changed]
    if not changed or None in owners:
        return None
    langs = {str(x) for x in owners if x}
    langs |= {lang for lang, uses in NEEDS.items() if langs & set(uses)}
    for _ in NEEDS:
        langs |= {use for lang in langs for use in NEEDS.get(lang, ())}
    return langs


def language(title: str) -> str | None:
    """Return the language of a step title; a title that names two languages belongs to none."""
    if title == "Python lint v1":
        return None  # This step reads tools/ and tests/ throughout the repository.
    found = [
        k for k, (words, _, _) in LANGUAGES.items() if re.match(rf"(?:{words})(?![\w+#])", title)
    ]
    listed = re.match(r"[^:(]*(,| and )[^:(]*:", title) and not title.startswith(
        "MATLAB and Octave"
    )
    return found[0] if len(found) == 1 and not listed else None


@cache
def sections(text: str) -> list[tuple[str, str]]:
    """Return (title, lines) for the start, for each step and for the end of the gate."""
    out = [("", "")]
    for line in text.splitlines(keepends=True):
        match = STEP.match(line)
        if match:
            out.append((match[1], ""))
        elif len(out) > 1 and out[-1][0] and END.match(line):
            out.append(("", ""))
        out[-1] = (out[-1][0], out[-1][1] + line)
    # A title inside an `if` or another block that is still open is not the start of a step.
    whole = [out[0]]
    for title, body in out[1:]:
        if valid(whole[-1][1]):
            whole.append((title, body))
        else:
            whole[-1] = (whole[-1][0], whole[-1][1] + body)
    return [part for title, body in whole for part in split_setup(title, body)]


def split_setup(title: str, body: str) -> list[tuple[str, str]]:
    """Return the step and, as a part with no title, the lines at its end that only set names."""
    array = ARRAY_SETUP.search(body)
    if title and array and valid(body[: array.start()]) and valid(array[0]):
        return [(title, body[: array.start()]), ("", array[0])]
    lines = body.splitlines(keepends=True)
    at = len(lines)
    while at > 1 and SETUP.match(lines[at - 1]):
        at -= 1
    step, setup = "".join(lines[:at]), "".join(lines[at:])
    if title and setup.strip() and valid(step) and valid(setup):
        return [(title, step), ("", setup)]
    return [(title, body)]


def names(body: str) -> set[str]:
    """Return the variables and functions that the lines set."""
    variables = re.findall(r"^\s*(?:export\s+)?([A-Za-z_]\w*)\+?=", body, re.MULTILINE)
    functions = re.findall(r"^\s*(?:function\s+)?([A-Za-z_]\w*)\s*\(\)", body, re.MULTILINE)
    return {*variables, *functions}


def uses(later: str, name: str) -> bool:
    """Tell whether the later lines use the name before they set it again."""
    use = re.search(
        rf"\$\{{?{name}\b|(?:^|[;&|(!]|\b(?:if|then|do|else)\b)\s*{name}(?![\w=+(-])",
        later,
        re.MULTILINE,
    )
    again = re.search(rf"^\s*(?:export\s+)?{name}(?:=|\s*\(\))[^\n]*", later, re.MULTILINE)
    # A later use in an error handler follows the new assignment, not the old value.
    reset = again.start() + len(re.split(r"\|\||;", again[0], maxsplit=1)[0]) if again else 0
    return bool(use and not (again and reset <= use.start()))


def folders(body: str) -> set[str]:
    """Return the build folders that the lines name, for example target/wasm."""
    named = set(re.findall(r"\btarget/([\w.-]+)", body)) - {"release", "debug"}
    return named | set(re.findall(r"--target[ =]([\w.-]+)", body))


def shorten(text: str, langs: set[str]) -> tuple[str, list[str]]:
    """Return the gate without the steps that are not needed, and the titles of these steps."""
    parts = sections(text)
    out = {
        i
        for i, (title, _) in enumerate(parts[:-1])
        if title
        and (language(title) not in {None, *langs} or ("rust" not in langs and CORE.match(title)))
    }
    # The setup lines before a step belong to it.
    out |= {i for i, (title, _) in enumerate(parts) if i and not title and i + 1 in out}
    # A program of a later step can need a change of PATH, and no text shows that.
    out -= {i for i in out if PATH.search(parts[i][1])}
    # A step that sets a name or fills a build folder for a later step stays in the gate.
    for i in reversed(range(len(parts))):
        later = "".join(body for k, (_, body) in enumerate(parts) if k > i and k not in out)
        body = parts[i][1]
        shared = folders(body) & folders(later)
        if i in out and (shared or any(uses(later, name) for name in names(body))):
            out.remove(i)
    short = "".join(body for i, (_, body) in enumerate(parts) if i not in out)
    short = scope_parts(short, langs)
    return short.replace("GATE GREEN", "GATE GREEN (SCOPED)"), [
        parts[i][0] for i in sorted(out) if parts[i][0]
    ]


def scope_parts(text: str, langs: set[str]) -> str:
    """Keep shared gate parts; skip parts owned by an unaffected language."""
    skipped = sorted(
        part.relative_to(ROOT).as_posix()
        for part in (ROOT / "tools/gate.d").glob("[0-9][0-9]-*.sh")
        if owner(part.relative_to(ROOT).as_posix()) not in {None, "", *langs}
    )
    if not skipped:
        return text
    patterns = "|".join(quote(name) for name in skipped)
    return re.sub(
        r"^(for \w+ in tools/gate\.d/[^\n]+; do)$",
        lambda match: f'{match[1]}\n    case "$part" in {patterns}) continue ;; esac',
        text,
        flags=re.MULTILINE,
    )


async def _run(program: str, *args: str, text: str = "") -> tuple[int, str]:
    """Run a program with a text as its input; return its exit code and its output."""
    pipe = asyncio.subprocess.PIPE
    done = await asyncio.create_subprocess_exec(
        program,
        *args,
        cwd=ROOT,
        stdin=pipe,
        stdout=pipe,
        stderr=asyncio.subprocess.DEVNULL,
    )
    out, _ = await done.communicate(text.encode())
    return done.returncode or 0, out.decode()


def changed_files(base: str) -> list[str]:
    """Return the changed files of base...HEAD; an empty list gives the whole gate."""
    if not re.fullmatch(r"[0-9a-f]{40}", base):
        return []
    code, out = asyncio.run(_run("git", "diff", "--name-only", f"{base}...HEAD"))
    return [] if code else out.splitlines()


@cache
def valid(text: str) -> bool:
    """Tell whether the shell can read the text."""
    return asyncio.run(_run("bash", "-n", text=text))[0] == 0


def scope_step_errors(text: str) -> list[str]:
    """Given scoped changes, check retained Rust steps, repository checks and gate parts."""
    errors = []
    rust, omitted = shorten(text, {"rust"})
    for title, _ in sections(text):
        if title and CORE.match(title) and title in omitted:
            errors.append(f"tests-only: Rust step left out: {title}")
        if title and language(title) is not None and title not in omitted:
            errors.append(f"tests-only: binding step retained: {title}")
    if not valid(rust):
        errors.append("tests-only: invalid shell")
    sample = (
        'step "cargo test"\ntrue\n'
        'step "PHP package tests"\ntrue\n'
        'step "Go: tests"\ntrue\n'
        'step "user pages: repository checks"\ntrue\n'
        "printf '\\nGATE GREEN\\n'\n"
    )
    for selected in ({"php"}, set()):
        short, omitted = shorten(sample, selected)
        if "user pages: repository checks" in omitted:
            errors.append("repository check left out")
        if "cargo test" not in omitted or "Go: tests" not in omitted:
            errors.append("unaffected language step retained")
        if ("PHP package tests" not in omitted) != ("php" in selected):
            errors.append("PHP selection differs from changed files")
        if not valid(short):
            errors.append("documentation/language scope: invalid shell")
    return errors


def scope_part_errors() -> list[str]:
    """Given gate parts, check scoped loops print only shared and selected part paths."""
    loop = 'for part in tools/gate.d/[0-9][0-9]-*.sh; do\n    printf "%s\\n" "$part"\ndone\n'
    errors = []
    parts = sorted((ROOT / "tools/gate.d").glob("[0-9][0-9]-*.sh"))
    for selected in ({"php"}, {"wasm"}, {"rust"}, set()):
        code, output = asyncio.run(_run("bash", text=scope_parts(loop, selected)))
        want = [
            part.relative_to(ROOT).as_posix()
            for part in parts
            if owner(part.relative_to(ROOT).as_posix()) in {None, "", *selected}
        ]
        if code or output.splitlines() != want:
            errors.append(f"{selected}: gate part selection differs from ownership")
    return errors


def self_test() -> int:
    """Check the rules for each language on the gate of this library."""
    text = GATE.read_text()
    errors = [
        f"{files}: wrong languages"
        for files, want in (
            (["perl/a.pm", "src/lib.rs"], None),
            (["CHANGELOG.md"], set()),
            ([], None),
            (["tests/gate_scope.rs"], {"rust"}),
            (["tests/fixtures/exact.tsv"], {"rust"}),
            (["php/src/a.php", "README.md", "AGENTS.md"], {"php"}),
            (["docs/guide/example.md"], set()),
            (["tools/gate.d/64-wasm-number-forms.sh"], {"wasm", "excel", "sheets"}),
            (["tools/gate.d/99-php-check.sh"], {"php"}),
            (["tools/gate.d/99-shared-check.sh"], None),
            (["tools/gate.d/99-php-go-check.sh"], None),
            (["tools/language_gaps/unknown.txt"], None),
            (["tools/lint/shared.toml"], None),
            (["docs/php.md"], {"php"}),
            (["tools/gen_vb_page.py", "tools/vb_page_head.md"], {"vb", "csharp"}),
            (["tools/gen_swift.py"], {"swift"}),
            (["tests/gate_scope.rs", "docs/guide/example.md"], {"rust"}),
            (["tools/language_gaps/go.txt"], {"go"}),
            (["tools/language_gaps/excel-xll.txt"], {"xll", "excel", "wasm"}),
            (["tools/lint/php.toml"], {"php"}),
            (["tools/lint/ruff.toml"], {"python"}),
            (["tools/lint/clippy.toml"], {"rust"}),
            (["tools/lint/tsconfig.lint.json"], {"wasm", "excel", "sheets"}),
            (["php/src/a.php", "capi/src/lib.rs"], None),
            (["php/src/a.php", "unknown.file"], None),
            (["perl/a.pm", "CHANGELOG.md"], {"perl"}),
            (["perl/a.pm", "r/b.R"], {"perl", "r"}),
        )
        if kept(files) != want
    ]
    errors.extend(scope_step_errors(text))
    errors.extend(scope_part_errors())
    if uses('out=$(true) || echo "$out"\n', "out"):
        errors.append("an assignment before an error handler must reset a temporary")
    if not uses('out="$out"\n', "out"):
        errors.append("a self-referencing assignment must retain its prerequisite")
    for lang, (_, folders, _) in LANGUAGES.items():
        selected = kept([folders[0] + "example"])
        if selected is None or lang not in selected:
            errors.append(f"{lang}: language folder is not recognized")
            continue
        short, left_out = shorten(text, selected)
        if not valid(short):
            errors.append(f"{lang}: the shell cannot read the shorter gate")
        if any(language(title) in selected for title in left_out):
            errors.append(f"{lang}: its own step or dependency is left out")
        remaining = {title for title, _ in sections(short) if title}
        if any(language(title) not in {None, *selected} for title in remaining):
            errors.append(f"{lang}: an unrelated binding step remains")
        if "GATE GREEN (SCOPED)" not in short:
            errors.append(f"{lang}: it does not print GATE GREEN (SCOPED)")
    print("\n".join(errors) or "gate_scope self-test: ok")
    return 1 if errors else 0


def main() -> int:
    """Write the shorter gate."""
    if sys.argv[1:] == ["--self-test"]:
        return self_test()
    langs = kept(changed_files(os.environ.get("SKYBUILD_REVIEW_BASE", "")))
    if langs is None or len(sys.argv) != 2:
        return WHOLE
    short, left_out = shorten(GATE.read_text(), langs)
    if not left_out or not valid(short):
        return WHOLE
    Path(sys.argv[1]).write_text(short)
    print("\n".join(f"STEP {re.sub(r'[^A-Za-z0-9]+', '-', t)[:70]} skipped 0" for t in left_out))
    return 0


if __name__ == "__main__":
    sys.exit(main())
