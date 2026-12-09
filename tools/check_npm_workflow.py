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


def job_names(lines):
    """Return the job name that each line belongs to (None outside jobs:)."""
    names = []
    current = None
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


def check(text, name="npm.yml"):
    """Return a list of error strings, each with the file and the line."""
    lines = text.splitlines()
    names = job_names(lines)
    errors = []

    def err(number, message):
        errors.append(f"{name}:{number}: {message}")

    def job_lines(job):
        return [lines[i] for i in range(len(lines)) if names[i] == job]

    real_publishes = 0
    for index, line in enumerate(lines):
        number = index + 1
        if line.lstrip().startswith("#"):
            continue
        if PUBLISH.search(line) and DRY_RUN not in line:
            real_publishes += 1
            job = names[index]
            if job is None:
                err(number, "npm publish without --dry-run is outside any job")
                continue
            guards = [l for l in job_lines(job) if l.startswith("    if:")]
            if not any(TAG_GUARD in g and TAG_PREFIX in g for g in guards):
                err(number, "npm publish without --dry-run can run on workflow_dispatch: "
                    "its job must have if: github.ref_type == 'tag' and startsWith(github.ref_name, 'npm-v')")
            if not any(ENVIRONMENT.match(l) for l in job_lines(job)):
                err(number, "the job that publishes has no environment: npm")
    if real_publishes == 0:
        err(1, "no npm publish without --dry-run: the tag publish is missing")

    tag_lines = [i for i, l in enumerate(lines) if TAGS.match(l)]
    if not tag_lines:
        err(1, "no tag trigger: push tags must be npm-v*")
    for index in tag_lines:
        if not TAG_PATTERN.match(lines[index]):
            err(index + 1, "tag pattern is not npm-v*")

    checks = [i for i, l in enumerate(lines) if TAG_CHECK.search(l)]
    publish_jobs = {names[i] for i, l in enumerate(lines) if PUBLISH.search(l) and DRY_RUN not in l}
    if not checks:
        err(1, "the tag/version check is missing: tag must be npm-v + the wasm/js/package.json version")
    elif not any(names[i] in publish_jobs for i in checks):
        err(checks[0] + 1, "the tag/version check must be in the job that publishes")

    for index, line in enumerate(lines):
        if ID_TOKEN.search(line) and names[index] not in publish_jobs:
            err(index + 1, "id-token: write is allowed only in the publish job")
        if USES.match(line) and not PIN.match(line):
            err(index + 1, "action is not pinned by a 40-character commit sha with a version comment")
    return errors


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
    ("manual run publishes", "        run: npm publish --dry-run --access public",
     "        run: npm publish --access public", "workflow_dispatch"),
    ("publish job has no environment", "    environment: npm\n", "", "environment: npm"),
    ("tag pattern is not npm-v*", "tags: ['npm-v*']", "tags: ['v*']", "tag pattern is not npm-v*"),
    ("tag/version check missing", 'if [ "$TAG" != "npm-v$version" ]; then',
     'if [ "$TAG" != "$version" ]; then', "tag/version check is missing"),
    ("action not pinned by sha", "actions/upload-artifact@cf430e030ddbb5b0abf93d22962f4752f3646cd9 # v7.0.2",
     "actions/upload-artifact@v7", "40-character commit sha"),
)


def self_test():
    failures = []
    if check(GOOD):
        failures.append("good file was rejected: " + "; ".join(check(GOOD)))
    for label, old, new, expected in MUTANTS:
        if GOOD.count(old) != 1:
            failures.append(f"self-test case '{label}' does not match the sample once")
            continue
        errors = check(GOOD.replace(old, new), "sample")
        if not any(expected in e and re.match(r"sample:\d+: ", e) for e in errors):
            failures.append(f"'{label}' was not rejected with '{expected}': {errors}")
    if failures:
        for failure in failures:
            print("check_npm_workflow self-test: " + failure, file=sys.stderr)
        return 1
    print(f"check_npm_workflow self-test: {len(MUTANTS) + 1} cases passed")
    return 0


def main(argv):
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
