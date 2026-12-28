"""Check .github/workflows/nuget.yml with plain text rules (standard library only).

Rules: the workflow publishes nothing and holds no key; a v* tag or a nuget/** branch starts it;
the package job uploads the artifact nuget-package from the ubuntu-24.04 leg; every `uses:` line is
pinned to a full commit id with a tag comment; no `uses:` line names a workflow of another
repository or of ricemath. Run from the repository root:
python3 -I csharp/check_workflow.py [--self-test]
"""

import pathlib
import re
import sys

WORKFLOW = pathlib.Path(".github/workflows/nuget.yml")
PINNED = re.compile(
    r"^\s*(-\s+)?uses:\s+[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+(/[-A-Za-z0-9_./]+)?"
    r"@[0-9a-fA-F]{40} # \S.*$"
)
UPLOAD_IF = "        if: matrix.os == 'ubuntu-24.04'"


def _line_problems(lines: list[str]) -> list[str]:
    """Rule violations of the `uses:` lines."""
    found: list[str] = []
    for ln in lines:
        if ln.lstrip().startswith("#") or not re.search(r"(^|\s)uses:", ln):
            continue
        if not PINNED.match(ln):
            found.append(
                f"action must use a full commit id and a tag comment: {ln.strip()}"
            )
        if ".github/workflows/" in ln or "ricemath/" in ln:
            found.append(f"must not call a workflow of another repository: {ln.strip()}")
    return found


def problems(text: str) -> list[str]:
    """Return the rule violations of a workflow text."""
    lines = text.splitlines()
    checks = [
        ("publish" not in text.lower(), "the workflow must not publish"),
        ("NUGET_API_KEY" not in text and "secrets." not in text,
         "the workflow must hold no key or secret"),
        ("nuget push" not in text, "the workflow must not push a package"),
        ("tags: ['v*']" in text, "the push trigger must include the tag v*"),
        ("branches: ['nuget/**']" in text, "the push trigger must include the branch nuget/**"),
        (
            lines.count(UPLOAD_IF) == 1 and "name: nuget-package" in text,
            "the package job must upload nuget-package from the ubuntu-24.04 leg only",
        ),
        ("path: target/csharp/pkg/*.nupkg" in text, "the artifact must be the tested .nupkg"),
    ]
    return [msg for ok, msg in checks if not ok] + _line_problems(lines)


def self_test(text: str) -> None:
    """Each change below must be caught."""
    cases = [
        ("branch trigger", "branches: ['nuget/**']", "branches: ['main']"),
        ("upload leg", UPLOAD_IF, "        if: always()"),
        ("key", "name: nuget-package", "name: nuget-package\n      env:\n        K: ${{ secrets.NUGET_API_KEY }}"),
        (
            "pin",
            "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1",
            "actions/checkout@v4",
        ),
        ("foreign workflow", "actions/checkout@", "other/repo/.github/workflows/build.yml@"),
        ("ricemath action", "actions/checkout@", "ricemath/build@"),
        ("secret message", "NUGET_API_KEY is not set", "x"),
    ]
    for name, before, after in cases:
        if before not in text or not problems(text.replace(before, after, 1)):
            sys.exit(f"check_workflow: self-test failed for {name}")


def main() -> None:
    """Check the workflow file and run the self-test when asked."""
    text = WORKFLOW.read_text()
    found = problems(text)
    if found:
        sys.exit("check_workflow: " + "; ".join(found))
    if "--self-test" in sys.argv:
        self_test(text)


if __name__ == "__main__":
    main()
