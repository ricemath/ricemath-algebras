"""Check .github/workflows/npm.yml with plain text rules (standard library only).

The workflow cannot publish in the factory, so the gate checks its structure offline:
a real "npm publish" (without --dry-run) runs only in a job whose if: allows a tag npm-v*
and that job has environment: npm; the tag pattern is npm-v*; the tag/version check
("npm-v" + the version of wasm/js/package.json) is in the publish job; id-token: write
appears only in the publish job; and every uses: line is pinned by a 40-character commit
sha with a version comment.

Usage:
  python3 -I tools/check_npm_workflow.py [WORKFLOW]   (default .github/workflows/npm.yml)
  python3 -I tools/check_npm_workflow.py --self-test
"""

import pathlib
import re
import sys

WORKFLOW = pathlib.Path(".github/workflows/npm.yml")
PIN = re.compile(
    r"^\s*(?:-\s+)?uses:\s+[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+(?:/[-A-Za-z0-9_./]+)?"
    r"@[0-9a-f]{40} # v\d+(?:\.\d+)*\s*$"
)
USES = re.compile(r"^\s*(?:-\s+)?uses:")
JOB = re.compile(r"^  ([A-Za-z0-9_-]+):\s*$")
PUBLISH = re.compile(r"\bnpm publish\b")
DRY_RUN = "--dry-run"
TAGS = re.compile(r"^\s*tags:")
TAG_PATTERN = re.compile(r"^\s*tags:\s*\[\s*['\"]npm-v\*['\"]\s*\]\s*$")
TAG_GUARD = "github.ref_type == 'tag'"
TAG_PREFIX = "startsWith(github.ref_name, 'npm-v')"
TAG_CHECK = re.compile(r'if \[ "\$TAG" != "npm-v\$version" \]')
ENVIRONMENT = re.compile(r"^    environment:\s*npm\s*$")
ID_TOKEN = re.compile(r"id-token:\s*write")


def at(name: str, number: int, message: str) -> str:
    """Return one error line with the file and the line number."""
    return f"{name}:{number}: {message}"


def is_real_publish(line: str) -> bool:
    """Return True for a line that runs npm publish without --dry-run."""
    return not line.lstrip().startswith("#") and bool(PUBLISH.search(line)) and DRY_RUN not in line


def job_names(lines: list[str]) -> list[str | None]:
    """Return the job name of each line (None outside the jobs: block)."""
    names: list[str | None] = []
    current: str | None = None
    in_jobs = False
    for line in lines:
        if line == "jobs:":
            in_jobs = True
            current = None
        elif line[:1] not in ("", " ", "#"):
            in_jobs = False
        match = JOB.match(line) if in_jobs else None
        if match:
            current = match.group(1)
        names.append(current if in_jobs else None)
    return names


def job_block(lines: list[str], names: list[str | None], job: str) -> list[str]:
    """Return the lines that belong to one job."""
    return [line for line, owner in zip(lines, names, strict=True) if owner == job]


def publish_jobs(lines: list[str], names: list[str | None]) -> set[str | None]:
    """Return the names of the jobs that hold a real npm publish."""
    return {names[i] for i, line in enumerate(lines) if is_real_publish(line)}


def check_publishes(lines: list[str], names: list[str | None], name: str) -> list[str]:
    """Check each real npm publish: tag-only job guard and environment npm."""
    errors: list[str] = []
    found = 0
    for index, line in enumerate(lines):
        if not is_real_publish(line):
            continue
        found += 1
        number = index + 1
        job = names[index]
        if job is None:
            errors.append(at(name, number, "npm publish without --dry-run is outside any job"))
            continue
        block = job_block(lines, names, job)
        guards = [b for b in block if b.startswith("    if:")]
        if not any(TAG_GUARD in g and TAG_PREFIX in g for g in guards):
            errors.append(
                at(
                    name,
                    number,
                    "npm publish without --dry-run can run on workflow_dispatch: its job "
                    "must have if: github.ref_type == 'tag' and "
                    "startsWith(github.ref_name, 'npm-v')",
                )
            )
        if not any(ENVIRONMENT.match(b) for b in block):
            errors.append(at(name, number, "the job that publishes has no environment: npm"))
    if found == 0:
        errors.append(at(name, 1, "no npm publish without --dry-run: the tag publish is missing"))
    return errors


def check_tags(lines: list[str], name: str) -> list[str]:
    """Check that the push trigger uses the tag pattern npm-v*."""
    tag_lines = [i for i, line in enumerate(lines) if TAGS.match(line)]
    if not tag_lines:
        return [at(name, 1, "no tag trigger: push tags must be npm-v*")]
    return [
        at(name, i + 1, "tag pattern is not npm-v*")
        for i in tag_lines
        if not TAG_PATTERN.match(lines[i])
    ]


def check_version(
    lines: list[str], names: list[str | None], name: str, jobs: set[str | None]
) -> list[str]:
    """Check that the tag/version check exists in the publish job."""
    checks = [i for i, line in enumerate(lines) if TAG_CHECK.search(line)]
    if not checks:
        return [
            at(
                name,
                1,
                "the tag/version check is missing: the tag must be npm-v + the "
                "wasm/js/package.json version",
            )
        ]
    if not any(names[i] in jobs for i in checks):
        return [at(name, checks[0] + 1, "the tag/version check must be in the publish job")]
    return []


def check_lines(
    lines: list[str], names: list[str | None], name: str, jobs: set[str | None]
) -> list[str]:
    """Check id-token placement and the commit pin of every uses: line."""
    errors: list[str] = []
    for index, line in enumerate(lines):
        number = index + 1
        if ID_TOKEN.search(line) and names[index] not in jobs:
            errors.append(at(name, number, "id-token: write is allowed only in the publish job"))
        if USES.match(line) and not PIN.match(line):
            errors.append(
                at(
                    name,
                    number,
                    "action is not pinned by a 40-character commit sha with a version comment",
                )
            )
    return errors


def check(text: str, name: str = "npm.yml") -> list[str]:
    """Return a list of error lines, each with the file and the line number."""
    lines = text.splitlines()
    names = job_names(lines)
    jobs = publish_jobs(lines, names)
    return (
        check_publishes(lines, names, name)
        + check_tags(lines, name)
        + check_version(lines, names, name, jobs)
        + check_lines(lines, names, name, jobs)
    )


GOOD = """name: npm
on:
  push:
    tags: ['npm-v*']
  workflow_dispatch:
permissions:
  contents: read
jobs:
  build:
    runs-on: ubuntu-24.04
    steps:
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
      - name: Build the package contents
        run: bash wasm/build-npm.sh
      - name: Dry run (manual run only)
        if: github.event_name == 'workflow_dispatch'
        working-directory: wasm/js
        run: npm publish --dry-run --access public
      - uses: actions/upload-artifact@cf430e030ddbb5b0abf93d22962f4752f3646cd9 # v7.0.2
        with:
          name: npm-package
          path: wasm/js
  publish:
    needs: build
    runs-on: ubuntu-24.04
    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')
    environment: npm
    permissions:
      contents: read
      id-token: write
    steps:
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
      - name: tag and version check
        shell: bash
        env:
          TAG: ${{ github.ref_name }}
        run: |
          version=$(node -p "require('./wasm/js/package.json').version")
          if [ "$TAG" != "npm-v$version" ]; then
            echo "tag '$TAG' does not match npm-v$version" >&2
            exit 1
          fi
      - name: Publish
        working-directory: wasm/js
        run: npm publish --provenance --access public
"""

MUTANTS = (
    (
        "manual run publishes",
        "        run: npm publish --dry-run --access public",
        "        run: npm publish --access public",
        "workflow_dispatch",
    ),
    ("publish job has no environment", "    environment: npm\n", "", "environment: npm"),
    ("tag pattern is not npm-v*", "tags: ['npm-v*']", "tags: ['v*']", "tag pattern is not npm-v*"),
    (
        "tag/version check missing",
        'if [ "$TAG" != "npm-v$version" ]; then',
        'if [ "$TAG" != "$version" ]; then',
        "tag/version check is missing",
    ),
    (
        "action not pinned by sha",
        "actions/upload-artifact@cf430e030ddbb5b0abf93d22962f4752f3646cd9 # v7.0.2",
        "actions/upload-artifact@v7",
        "40-character commit sha",
    ),
)


def self_test() -> int:
    """Check that the good sample passes and that each mutant is rejected."""
    failures: list[str] = []
    good_errors = check(GOOD, "sample")
    if good_errors:
        failures.append("good file was rejected: " + "; ".join(good_errors))
    for label, old, new, expected in MUTANTS:
        if GOOD.count(old) != 1:
            failures.append(f"self-test case '{label}' does not match the sample once")
            continue
        errors = check(GOOD.replace(old, new), "sample")
        located = [e for e in errors if re.match(r"sample:\d+: ", e)]
        if not any(expected in e for e in located):
            failures.append(f"'{label}' was not rejected with '{expected}': {errors}")
    if failures:
        for failure in failures:
            print("check_npm_workflow self-test: " + failure, file=sys.stderr)
        return 1
    print(f"check_npm_workflow self-test: {len(MUTANTS) + 1} cases passed")
    return 0


def main(argv: list[str]) -> int:
    """Check the workflow file named in argv, or run the self-test."""
    if argv[1:] == ["--self-test"]:
        return self_test()
    path = pathlib.Path(argv[1]) if len(argv) > 1 else WORKFLOW
    errors = check(path.read_text(encoding="utf-8"), str(path))
    for error in errors:
        print("check_npm_workflow: " + error, file=sys.stderr)
    if errors:
        return 1
    print(f"check_npm_workflow: {path} passed")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
