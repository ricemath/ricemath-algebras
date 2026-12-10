"""Check workflow action pins: no known-bad pin, and every hex ref is a full 40-character sha.

Offline on purpose: this script never calls GitHub. Run as python3 -I tools/check_action_pins.py
or with --self-test.
"""

import pathlib
import re
import sys
import tempfile

BAD_PINS = ("pypa/gh-action-pypi-publish@aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b",)
USES = re.compile(r"uses:\s+([A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+(?:/[-A-Za-z0-9_./]+)?)@(\S+)")
FULL_SHA = re.compile(r"[0-9a-f]{40}")
HEX_REF = re.compile(r"[0-9a-fA-F]+")


def line_errors(name: str, number: int, line: str) -> list[str]:
    """Return the errors for one workflow line, naming the file and line number."""
    if line.lstrip().startswith("#"):
        return []
    errors = [
        f"{name}:{number}: known-bad action pin {bad}" for bad in BAD_PINS if bad in line
    ]
    match = USES.search(line)
    if match is not None:
        ref = match.group(2)
        if HEX_REF.fullmatch(ref) and not FULL_SHA.fullmatch(ref):
            errors.append(
                f"{name}:{number}: action sha must be 40 lowercase hex characters: {ref}"
            )
    return errors


def check_text(name: str, text: str) -> list[str]:
    """Return the errors for a whole workflow text."""
    errors: list[str] = []
    for number, line in enumerate(text.splitlines(), 1):
        errors.extend(line_errors(name, number, line))
    return errors


def self_test() -> None:
    """Check the bad pin, a short sha and a correct file, each in a temporary file."""
    bad = "jobs:\n  p:\n    steps:\n      - uses: " + BAD_PINS[0] + " # v1.14.3\n"
    short = "      - uses: pypa/gh-action-pypi-publish@7245906 # v1.14.3\n"
    good = (
        "      - uses: pypa/gh-action-pypi-publish@7245906fb61fa33a13554f9d5fb856fe61758086"
        " # v1.14.3\n"
    )
    cases = (("bad pin", bad, 1), ("short sha", short, 1), ("correct file", good, 0))
    for label, text, expected in cases:
        with tempfile.TemporaryDirectory() as directory:
            path = pathlib.Path(directory) / "wf.yml"
            path.write_text(text, encoding="utf-8")
            found = check_text(str(path), path.read_text(encoding="utf-8"))
        if len(found) != expected:
            msg = f"check_action_pins self-test failed: {label}: {found!r}"
            raise SystemExit(msg)
    print("check_action_pins self-test: ok")


def main() -> None:
    """Check every workflow in .github/workflows; exit with an error on any bad pin."""
    if "--self-test" in sys.argv[1:]:
        self_test()
        return
    errors: list[str] = []
    for workflow in sorted(pathlib.Path(".github/workflows").glob("*.yml")):
        errors.extend(check_text(str(workflow), workflow.read_text(encoding="utf-8")))
    if errors:
        raise SystemExit("gate: ERROR: " + "\n".join(errors))
    print("action pins: ok")


if __name__ == "__main__":
    main()
