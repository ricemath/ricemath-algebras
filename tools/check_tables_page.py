"""Compare a block of docs/guide/multiplication-tables.md with the output of the example.

Usage: check_tables_page.py PAGE NAME OUTPUT_FILE

The block is the text between the lines `<!-- NAME:begin -->` and `<!-- NAME:end -->`. The
text before the end marker, without the first and last blank line, must equal OUTPUT_FILE
(the output of `cargo run --example tables [NAME]`). Standard library only.
"""

import sys
from pathlib import Path

HOWTO = (
    "The page block '{name}' differs from the output of the example.\n"
    "Make the block again: run `{command}` and paste its output between the lines\n"
    "`<!-- {name}:begin -->` and `<!-- {name}:end -->` of {page}."
)
COMMANDS = {
    "tables": "cargo run --offline --example tables",
    "triples": "cargo run --offline --example tables triples",
    "convert": "cargo run --offline --example tables convert",
}


def block(page_text: str, name: str) -> str | None:
    """Return the text between the markers of name, or None when a marker is missing."""
    lines = page_text.splitlines()
    begin, end = f"<!-- {name}:begin -->", f"<!-- {name}:end -->"
    if begin not in lines or end not in lines:
        return None
    inner = lines[lines.index(begin) + 1 : lines.index(end)]
    return "\n".join(inner).strip("\n")


def main() -> int:
    """Return 0 when the block equals the output, else print how to make it again."""
    page, name, output = sys.argv[1:4]
    found = block(Path(page).read_text(encoding="utf-8"), name)
    expected = Path(output).read_text(encoding="utf-8").strip("\n")
    if found == expected:
        return 0
    sys.stderr.write(HOWTO.format(name=name, command=COMMANDS.get(name, "?"), page=page) + "\n")
    return 1


sys.exit(main())
