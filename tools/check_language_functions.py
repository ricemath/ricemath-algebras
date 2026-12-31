"""Check that each language folder has each function of the C header.

Usage: check_language_functions.py [--write | --self-test | --exports LIBRARY.so]
docs/language-coverage.md has the exceptions: a table with rows `| language | function | reason |`.
The function may be a pattern (`*_u`). A reason such as "later" is refused.
tools/language_gaps/LANGUAGE.txt lists one absent function per line for that language.
The lists only become shorter: --write changes only affected files, removes empty files,
and initializes the lists only when the folder does not exist.
--exports compares the header with the names in the compiled C library.
"""

import re
import shutil
import struct
import subprocess
import sys
import tempfile
from collections import Counter
from fnmatch import fnmatch
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
TABLE = "docs/language-coverage.md"
GAPS = "tools/language_gaps"
GAP_HEADER = (
    "# Functions of the C header that this language does not have yet. Write them; add no line.\n"
)
LANGUAGES = {  # folder: the endings of its source files
    "wasm": (".rs", ".js", ".ts", ".mjs"),
    "python": (".py", ".pyi", ".rs"),
    "go": (".go",),
    "ada": (".ads", ".adb"),
    "r": (".R", ".r", ".c"),
    "java": (".java",),
    "csharp": (".cs",),
    "fortran": (".f90", ".F90", ".inc"),
    "cobol": (".cpy", ".cob", ".cbl", ".md"),
    "perl": (".pm", ".pl"),
    "matlab": (".m", ".c"),
    "excel": (".ts", ".js", ".mjs", ".json"),
    "excel-xll": (".c", ".h", ".rs"),
}
SKIP = re.compile(r"(^|/)(tests?|t|examples?|package-tests|target|node_modules|build|obj|man)/")
TEST = re.compile(r"_test\.go$|Test\.java$|(^|/)test_|\.test\.")
NAME = re.compile(r"\b(rm_\w+)\s*\(")
WORD = re.compile(r"[A-Za-z0-9_]+")
HELPER = re.compile(
    r"((status|detail|note|error)_?(message|text|name|kind|kind_name)|status|abi_version"
    r"|settings_(align|size|apply_env\w*)|(scratch|work)_len\w*|last_error\w*)$"
)
ENDINGS = {
    "_u": ("u", "uncertain", "uncertainty", "withuncertainty", "measured"),
    "_propagate": ("propagate", "propagated", "p"),
    "_f32": ("f32", "float32", "single", "f"),
}
BAD_REASON = re.compile(
    r"not written|to ?do|tbd|later|missing|not done|under construction", re.IGNORECASE
)
SHT_DYNSYM = 11
Row = tuple[str, str, str]


def plain(name: str) -> str:
    """Return a name in lower case without underscores."""
    return name.lower().replace("_", "")


def c_names(root: Path) -> set[str]:
    """Return the names of the functions in the C headers."""
    found: set[str] = set()
    for path in root.glob("capi/include/*.h"):
        text = path.read_text(encoding="utf-8")
        text = re.sub(r"/\*.*?\*/|//[^\n]*|^\s*#.*?$", " ", text, flags=re.DOTALL | re.MULTILINE)
        found |= set(NAME.findall(text))
    return found


def functions(root: Path) -> list[str]:
    """Return the functions without the common start of their C names and without helpers."""
    parts = [name.split("_")[1:] for name in c_names(root)]
    own = {plain(p.stem.removesuffix("_uncertain")) for p in root.glob("capi/include/*.h")}
    own |= {name.removeprefix("ricemath") for name in own}
    for pieces in parts:  # the start `rm_LIBRARY_`, where LIBRARY can have underscores
        size = next((i for i in (3, 2, 1) if "".join(pieces[:i]) in own and len(pieces) > i), 0)
        del pieces[:size]
    while parts:  # another start that nine of ten names have
        first, count = Counter(p[0] for p in parts).most_common(1)[0]
        if count < max(0.9 * len(parts), 3):
            break
        parts = [p[1:] if p[0] == first and len(p) > 1 else p for p in parts]
    return sorted({n for p in parts if not HELPER.fullmatch(n := "_".join(p))})


def spellings(name: str) -> set[str]:
    """Return the names that another language can have for a function."""
    out = {""}
    again = True
    while again:
        again = False
        for ending, words in ENDINGS.items():
            if name.endswith(ending):
                name, again = name.removesuffix(ending), True
                out = {word + rest for word in words for rest in out}
    return {plain(name) + rest for rest in out}


def names(root: Path, language: str) -> set[str]:
    """Return the names in the sources of a language, also without the start of the C name."""
    found: set[str] = set()
    folder = root / language
    for path in folder.rglob("*"):
        name = str(path.relative_to(folder))
        if path.suffix not in LANGUAGES[language] or SKIP.search(name) or TEST.search(name):
            continue
        for word in {path.stem, *WORD.findall(path.read_text(encoding="utf-8", errors="replace"))}:
            pieces = word.split("_")
            found |= {plain("_".join(pieces[i:])) for i in range(min(len(pieces), 6))}
    return found


def exceptions(root: Path) -> list[Row]:
    """Return the rows of the table of exceptions."""
    path = root / TABLE
    text = path.read_text(encoding="utf-8") if path.is_file() else ""
    rows = [[c.strip(" `") for c in x.strip("| ").split("|", 2)] for x in text.splitlines()]
    return [(r[0], r[1], r[2]) for r in rows if len(r) == 3 and r[0] in LANGUAGES]


def absent(all_names: list[str], have: dict[str, set[str]]) -> set[tuple[str, str]]:
    """Return each language with each function that it does not have."""
    return {(x, n) for x, there in have.items() for n in all_names if not spellings(n) & there}


def check(lost: set[tuple[str, str]], rows: list[Row], gaps: set[tuple[str, str]]) -> list[str]:
    """Return the functions with no reason and no gap line, and the lines that are wrong."""
    out = [f"{x}: {f}: this is no reason: {why}" for x, f, why in rows if BAD_REASON.search(why)]
    excused = {(x, n) for x, n in lost if any(x == r[0] and fnmatch(n, r[1]) for r in rows)}
    out += [f"{x}: {n} is absent" for x, n in sorted(lost - excused - gaps)]
    out += [f"{x}: {n} is there: run --write" for x, n in sorted(gaps - (lost - excused))]
    unused = [r for r in rows if not any(x == r[0] and fnmatch(n, r[1]) for x, n in lost)]
    return out + [f"{r[0]}: {r[1]}: the exception is not necessary" for r in unused]


def read_gaps(path: Path) -> set[tuple[str, str]]:
    """Read one gap file per known language; reject the retired shared register."""
    old = path.with_suffix(".txt")
    if old.exists():
        message = (
            "tools/language_gaps.txt is obsolete: take the version of the base "
            "(when the base does not have the file, run `git rm tools/language_gaps.txt`), "
            "then run `python3 -I tools/check_language_functions.py --write`"
        )
        raise ValueError(message)
    gaps = set()
    if path.exists():
        for file in sorted(path.iterdir()):
            if file.suffix != ".txt" or file.stem not in LANGUAGES or not file.is_file():
                message = f"{file.name}: unknown language gap file"
                raise ValueError(message)
            for line in file.read_text(encoding="utf-8").splitlines():
                if line and not line.startswith("#"):
                    if not re.fullmatch(r"[A-Za-z0-9_]+", line):
                        message = f"{file.name}: invalid function name: {line}"
                        raise ValueError(message)
                    gaps.add((file.stem, line))
    return gaps


def write_gaps(path: Path, lost: set[tuple[str, str]], rows: list[Row]) -> None:
    """Shorten existing lists, touching only files whose function set changes."""
    previous = read_gaps(path)
    now = {(x, n) for x, n in lost if not any(x == r[0] and fnmatch(n, r[1]) for r in rows)}
    if path.exists():
        now &= previous
    path.mkdir(parents=True, exist_ok=True)
    for language in LANGUAGES:
        before = {name for lang, name in previous if lang == language}
        after = {name for lang, name in now if lang == language}
        file = path / f"{language}.txt"
        if not after:
            if file.exists():
                file.unlink()
        elif before != after:
            file.write_text(GAP_HEADER + "".join(n + "\n" for n in sorted(after)), encoding="utf-8")


def self_test(all_names: list[str], have: dict[str, set[str]]) -> list[str]:
    """Take one function away from each language; the check must name it."""
    out = []
    for language, there in have.items():
        name = next((n for n in all_names if spellings(n) & there), None)
        if name is None:
            out.append(f"self-test: {language}: no function was found")
            continue
        lost = absent(all_names, {language: there - spellings(name)})
        if f"{language}: {name} is absent" not in check(lost, [], set()):
            out.append(f"self-test: {language}: the absent function {name} was not found")
    return out


def gap_files_self_test() -> None:
    """Given gaps in two languages, check isolated writes and strict input validation."""
    with tempfile.TemporaryDirectory() as folder:
        path = Path(folder) / "tools/language_gaps"
        both = {("ada", "mul"), ("go", "mul")}
        write_gaps(path, both, [])
        assert read_gaps(path) == both, "two languages must retain the same function"
        assert {p.name for p in path.iterdir()} == {"ada.txt", "go.txt"}
        other = path / "go.txt"
        before, modified = other.read_bytes(), other.stat().st_mtime_ns
        lost = {("go", "mul"), ("ada", "norm")}
        assert "ada: mul is there: run --write" in check(lost, [], read_gaps(path))
        write_gaps(path, lost, [])
        assert not (path / "ada.txt").exists(), "empty language files must be removed"
        assert other.read_bytes() == before, "other languages must keep their bytes"
        assert other.stat().st_mtime_ns == modified, "unchanged files must not be written"
        assert read_gaps(path) == {("go", "mul")}, "--write must never add a line"
        assert "ada: norm is absent" in check(lost, [], read_gaps(path))
        write_gaps(path, both, [])
        assert not (path / "ada.txt").exists(), "removed language files must stay absent"
        write_gaps(path, {("go", "mul")}, [("go", "mul", "different API")])
        assert not other.exists(), "excepted functions must leave the gap register"
        wrong = path / "unknown.txt"
        wrong.write_text("mul\n", encoding="utf-8")
        for operation in (lambda: read_gaps(path), lambda: write_gaps(path, both, [])):
            message = ""
            try:
                operation()
            except ValueError as error:
                message = str(error)
            assert "unknown.txt" in message, "unknown language files must be rejected"
        wrong.unlink()
        old = path.with_suffix(".txt")
        old.write_text("mul: ada go\n", encoding="utf-8")
        for operation in (lambda: read_gaps(path), lambda: write_gaps(path, both, [])):
            message = ""
            try:
                operation()
            except ValueError as error:
                message = str(error)
            assert "git rm" in message, "the old register must be rejected"
            assert "python3 -I tools/check_language_functions.py --write" in message


def gap_merge_self_test() -> None:
    """Given separate language files, removing the same function merges without a conflict."""
    git = shutil.which("git")
    if git is None:
        print("skip: gap merge self-test: git is absent")
        return
    with tempfile.TemporaryDirectory() as folder:
        root = Path(folder)

        def run(*args: str) -> str:
            """Run git only in the disposable test repository."""
            result = subprocess.run(
                [
                    "/usr/bin/env",
                    "git",
                    "-c",
                    "user.name=Test",
                    "-c",
                    "user.email=test@example.invalid",
                    "-c",
                    "commit.gpgsign=false",
                    "-c",
                    "core.hooksPath=/dev/null",
                    *args,
                ],
                cwd=root,
                capture_output=True,
                text=True,
                check=True,
                timeout=10,
            )
            return result.stdout.strip()

        run("init", "--quiet")
        path = root / "tools/language_gaps"
        both = {("ada", "mul"), ("go", "mul")}
        write_gaps(path, both, [])
        run("add", "tools")
        run("commit", "--quiet", "-m", "Two languages lack mul")
        initial = run("rev-parse", "HEAD")
        write_gaps(path, {("go", "mul")}, [])
        run("add", "tools")
        run("commit", "--quiet", "-m", "Ada has mul")
        first = run("rev-parse", "HEAD")
        run("checkout", "--quiet", "--detach", initial)
        write_gaps(path, {("ada", "mul")}, [])
        run("add", "tools")
        run("commit", "--quiet", "-m", "Go has mul")
        run("merge", "--quiet", "--no-edit", first)
        assert not run("ls-files", "--unmerged"), "language changes must merge cleanly"
        assert not read_gaps(path), "both completed functions must stay removed"


def elf_symbols(data: bytes) -> set[str]:
    """Return the names of the defined dynamic symbols of a little-endian ELF64 file."""
    if data[:5] != b"\x7fELF\x02" or data[5] != 1:
        sys.exit("the library is not a little-endian ELF64 file")
    shoff, shentsize, shnum = struct.unpack_from("<Q10xHH", data, 0x28)
    sections = [
        struct.unpack_from("<IIQQQQIIQQ", data, shoff + i * shentsize) for i in range(shnum)
    ]
    found: set[str] = set()
    for _, kind, _, _, offset, size, link, _, _, entsize in sections:
        if kind != SHT_DYNSYM or entsize == 0:
            continue
        strings = sections[link][4]
        for pos in range(offset, offset + size, entsize):
            name, _, _, shndx, _, _ = struct.unpack_from("<IBBHQQ", data, pos)
            end = data.index(b"\0", strings + name)
            if shndx != 0:
                found.add(data[strings + name : end].decode("ascii", "replace"))
    return found


def exports(root: Path, library: str) -> list[str]:
    """Compare the names in the header with the names in the compiled library."""
    there = {x for x in elf_symbols(Path(library).read_bytes()) if x.startswith("rm_")}
    want = c_names(root)
    out = [f"{n} is in the header and not in the library" for n in sorted(want - there)]
    return out + [f"{n} is in the library and not in the header" for n in sorted(there - want)]


def main() -> None:
    """Run the check that the arguments name."""
    all_names, rows, gap_file = functions(ROOT), exceptions(ROOT), ROOT / GAPS
    if not all_names:
        sys.exit("no function in capi/include/")
    have = {x: names(ROOT, x) for x in LANGUAGES if (ROOT / x).is_dir()}
    mode = sys.argv[1] if sys.argv[1:] else ""
    if mode == "--exports":
        errors = exports(ROOT, sys.argv[2])
    elif mode == "--self-test":
        errors = self_test(all_names, have)
        gap_files_self_test()
        gap_merge_self_test()
    else:
        lost = absent(all_names, have)
        try:
            if mode == "--write":
                write_gaps(gap_file, lost, rows)
            errors = check(lost, rows, read_gaps(gap_file))
        except ValueError as error:
            sys.exit(str(error))
    if errors:
        sys.exit("\n".join(errors))
    print(f"languages: good, {len(all_names)} functions, {len(have)} languages")


if __name__ == "__main__":
    main()
