"""Check .github/workflows/nuget.yml with plain text rules (standard library only).

Rules: only a v* tag publishes; the publish job names the environment nuget; every `uses:` line is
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
TAG_IF = "    if: github.event_name == 'push' && startsWith(github.ref, 'refs/tags/v')"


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
        (lines.count(TAG_IF) == 1, "the publish job lacks the v* tag condition"),
        (
            sum(1 for ln in lines if ln.startswith("    if:")) == 1,
            "only the publish job may have a job condition",
        ),
        (
            lines.count("    environment: nuget")
            == sum(1 for ln in lines if "environment:" in ln)
            == 1,
            "the publish job must name exactly one environment, nuget",
        ),
        ("tags: ['v*']" in text, "the push trigger must be the tag v*"),
        ("branches:" not in text, "a branch push must not start the workflow"),
        (
            "NUGET_API_KEY is not set" in text,
            "the publish job lacks the message for a missing secret",
        ),
        (
            "already on NuGet" in text,
            "the publish job lacks the check for a version already on NuGet",
        ),
    ]
    return [msg for ok, msg in checks if not ok] + _line_problems(lines)


def self_test(text: str) -> None:
    """Each change below must be caught."""
    cases = [
        ("tag condition", TAG_IF, ""),
        ("environment", "    environment: nuget", ""),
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
