# Exact numbers use integer fractions; cited marks measurements, exact-ok marks limits/tables.
"""Check Rust decimal tokens without changing any library arithmetic."""

from __future__ import annotations

import argparse
import re
import sys
from fractions import Fraction
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
LEXEME = re.compile(
    r'//[^\n]*|/\*|(?:br|cr|r)\#*"|(?:b|c)?"(?:\\[\s\S]|[^"\\])*"'
    r"|(?:b)?'(?:\\(?:u\{[0-9a-fA-F_]+\}|x[0-9a-fA-F]{2}|.)|[^'\\\n])'"
    r"|(?:r\#)?[^\W\d]\w*",
)
NUMBER = re.compile(
    r"(?<!\w)(?:0[xob][0-9a-fA-F_]+(?:[iu](?:8|16|32|64|128|size))?"
    r"|[0-9][0-9_]*(?:\.(?![^\W\d]|\.)[0-9_]*)?"
    r"(?:[eE][+-]?[0-9][0-9_]*)?(?:_?(?:f32|f64|[iu](?:8|16|32|64|128|size)))?)",
)
FLOAT_SUFFIX = re.compile(r"_?f(?:32|64)$")
INTEGER_SUFFIX = re.compile(r"[iu](?:8|16|32|64|128|size)$")


def block_end(text: str, start: int) -> int:
    """Find the end of a Rust block comment, including nested comments."""
    depth = 1
    position = start + 2
    while depth:
        token = re.search(r"/\*|\*/", text[position:])
        if token is None:
            return len(text)
        position += token.end()
        depth += 1 if token.group() == "/*" else -1
    return position


def literal_end(text: str, match: re.Match[str]) -> int:
    """Find the end of a comment or quoted token."""
    lexeme = match.group()
    if lexeme == "/*":
        return block_end(text, match.start())
    if re.fullmatch(r'(?:br|cr|r)\#*"', lexeme):
        terminator = '"' + "#" * lexeme.count("#")
        end = text.find(terminator, match.end())
        return len(text) if end < 0 else end + len(terminator)
    return match.end()


def code_and_comments(text: str) -> tuple[str, dict[int, str]]:
    """Mask non-code with spaces, preserving lines and real line comments."""
    masked = list(text)
    comments: dict[int, str] = {}
    position = 0
    while match := LEXEME.search(text, position):
        position = literal_end(text, match)
        token = match.group()
        if token.startswith("//"):
            comments[text.count("\n", 0, match.start()) + 1] = token[2:].lstrip()
        if '"' in token or token.startswith(("//", "/*", "'", "b'")):
            masked[match.start() : position] = [
                "\n" if char == "\n" else " " for char in text[match.start() : position]
            ]
    return "".join(masked), comments


def update_marks(comment: str, active: set[str]) -> tuple[bool, str]:
    """Validate annotations and update the active citation and table regions."""
    allowed = False
    for kind in ("cited", "exact-ok"):
        if comment.strip() == f"{kind}-end":
            active.discard(kind)
        for suffix in ("", "-begin"):
            prefix = f"{kind}{suffix}:"
            if not comment.startswith(prefix):
                continue
            if not comment[len(prefix) :].strip():
                return False, f"mark {kind}{suffix} requires text after the colon"
            if suffix:
                active.add(kind)
            else:
                allowed = True
    return allowed or bool(active), ""


def is_decimal(token: str) -> bool:
    """Distinguish decimal float literals from integers of every radix."""
    if token.startswith(("0x", "0o", "0b")) or INTEGER_SUFFIX.search(token):
        return False
    return bool(FLOAT_SUFFIX.search(token) or "." in token or "e" in token.lower())


def exact_decimal(token: str) -> bool:
    """Test the exact decimal value, without first rounding it to binary float."""
    value = Fraction(FLOAT_SUFFIX.sub("", token).replace("_", ""))
    denominator = value.denominator
    return denominator & (denominator - 1) == 0


def line_errors(line: str, path: str, number: int) -> list[str]:
    """Report inexact decimal tokens, excluding tuple field indices."""
    errors = []
    for match in NUMBER.finditer(line):
        prefix = line[: match.start()].rstrip()
        if prefix.endswith(".") and not prefix.endswith(".."):
            continue
        token = match.group()
        if is_decimal(token) and not exact_decimal(token):
            errors.append(
                f"{path}:{number}: literal {token} is not exact; use a fraction or mark",
            )
    return errors


def check_text(text: str, path: str) -> list[str]:
    """Return diagnostics for decimal literals before the test-only section."""
    code, comments = code_and_comments(text)
    active: set[str] = set()
    errors = []
    for number, line in enumerate(code.splitlines(), 1):
        if line.strip() == "#[cfg(test)]":
            break
        allowed, error = update_marks(comments.get(number, ""), active)
        if error:
            errors.append(f"{path}:{number}: {error}")
        if not allowed:
            errors.extend(line_errors(line, path, number))
    return errors


def passing_cases() -> tuple[str, ...]:
    """List the required passing Rust forms and lexical edge cases."""
    return (
        "1.0 / 3.0",
        "0.5 + 1.5 + 0.125 + 1e3 + 1e0 + 2.0e1",
        "0.1; // cited: Smith 1990",
        "// cited-begin: Smith 1990\n0.1\n0.2\n// cited-end",
        "1e-18; // exact-ok: stop limit",
        "// exact-ok-begin: formula 4/405\n0.3\n// exact-ok-end",
        "7; 0xFF; 0b1; 0o7; 1_000",
        "pair.0 + pair.1.0; 1..2; 1.max(2); 3u8",
        '"0.1"; // 0.1',
        "/* 0.1 /* 0.1 */ 0.1 */",
        'r#"0.3"#',
        "3f64 + 2_f32 + 1_000.5",
        "#[cfg(test)]\n0.3",
        "fn f<'a>(x: &'a f64) {}",
        "'x'; '\\n'; '\\x30'; '\\u{0030}'; b'0'; 2usize; 4_i64",
        'br##"0.1 " # 0.3"##; c"0.1"; cr#"0.1"#',
        '"escaped \\" 0.1"; 0.5',
        "// exact-ok-begin: table formula\n0.1\n// exact-ok-end\n0.5",
    )


def failing_cases() -> tuple[str, ...]:
    """List the required failing forms and annotation boundary cases."""
    return (
        "0.3333333333333333",
        "0.1_f64",
        "0.1f32",
        "1e-7",
        "2.5e-3",
        "3.1_41",
        "1_000.1",
        "1.1e0",
        "0.1; // cited:",
        "0.1; // exact-ok:",
        "// cited-begin:",
        "// cited-begin: source\n0.2\n// cited-end\n0.1",
        "0.1; // note: cited: x",
        "// exact-ok-begin:",
        "// exact-ok-begin: table\n0.3\n// exact-ok-end\n0.1",
        '"// cited: fake"; 0.1',
        "/* // cited-begin: fake */ 0.1",
        'r#"#[cfg(test)]"#;\n0.1',
        "/*\n#[cfg(test)]\n*/\n0.1",
        "1..0.1",
        "fn f<'a>(x: &'a f64) { 0.1; }",
        "// exact-ok:   ",
    )


def self_test() -> None:
    """Check passing forms, failing forms and the exact diagnostic contract."""
    for source in passing_cases():
        errors = check_text(source, "sample.rs")
        if errors:
            message = f"expected pass for {source!r}: {errors!r}"
            raise AssertionError(message)
    for source in failing_cases():
        if not check_text(source, "sample.rs"):
            message = f"expected failure for {source!r}"
            raise AssertionError(message)
    expected = "sample.rs:2: literal 0.3333333333333333 is not exact; use a fraction or mark"
    actual = check_text("fn f() {\n0.3333333333333333\n}", "sample.rs")
    if actual != [expected]:
        message = f"expected {[expected]!r}, got {actual!r}"
        raise AssertionError(message)
    print("check_exact_numbers self-test: ok")


def check_scope(root: Path) -> list[str]:
    """Check every named file and refuse a missing or non-file scope entry."""
    errors = []
    for name in (root / "tools/exact_scope.txt").read_text(encoding="utf-8").splitlines():
        if not name.strip():
            continue
        path = root / name
        if not path.is_file():
            errors.append(f"{name}: scope path is not a file")
            continue
        errors.extend(check_text(path.read_text(encoding="utf-8"), name))
    return errors


def main() -> int:
    """Run the isolated self-test or the repository scope check."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    if args.self_test:
        self_test()
        return 0
    try:
        errors = check_scope(ROOT)
    except OSError as error:
        print(f"check_exact_numbers: {error}", file=sys.stderr)
        return 1
    if errors:
        print("\n".join(errors), file=sys.stderr)
        return 1
    print("check_exact_numbers: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main())
