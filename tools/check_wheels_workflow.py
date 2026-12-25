"""Check .github/workflows/wheels.yml with plain text rules (standard library only).

The workflow cannot run in the factory, so the gate checks its structure offline:
the py-v* trigger, the job order (publish needs wheels; sdist and freethreaded upload only
extra- artifacts), the id-token permission only on publish, the version check before the
upload, and a 40-hex commit pin with a version comment on every uses: line. No workflow
file may name the retired runners macos-13 or macos-14.
Run with --self-test to check that each rule rejects a bad file.
"""

import pathlib
import re
import sys

WORKFLOW = pathlib.Path(".github/workflows/wheels.yml")
WORKFLOWS = pathlib.Path(".github/workflows")
# GitHub retired these runners: a job on macos-13 never gets a runner and a job on macos-14
# stops with "configuration not supported". Use macos-15-intel (x86_64) and macos-15 (arm64).
RETIRED_RUNNER = re.compile(r"\bmacos-1[34]\b")
ML = re.MULTILINE
PIN = re.compile(
    r"^\s*(?:-\s+)?uses:\s+[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+(?:/[-A-Za-z0-9_./]+)?"
    r"@[0-9a-f]{40} # (?:v\d+(?:\.\d+)*|stable)\s*$"
)
USES = re.compile(r"^\s*(?:-\s+)?uses:")
JOB = re.compile(r"^  ([A-Za-z0-9_-]+):\s*$")
PUBLISH_ACTION = "pypa/gh-action-pypi-publish@"
Jobs = list[tuple[str, list[str]]]

# Each rule of the publish job: a regular expression that must match, and the error text.
PUBLISH_RULES = (
    (r"^    needs:\s*\[?\s*wheels\s*\]?\s*$", "publish must need wheels"),
    (r"^    runs-on:\s*ubuntu-24\.04\s*$", "publish must run on ubuntu-24.04"),
    (
        r"^    if:\s*startsWith\(github\.ref,\s*'refs/tags/py-v'\)\s*$",
        "publish must run only when github.ref starts with refs/tags/py-v",
    ),
    (r"^    environment:\n      name: pypi\n", "publish must use the environment pypi"),
    (
        r"^      url: https://pypi\.org/p/pyrmathalgebras\s*$",
        "publish environment url must be https://pypi.org/p/pyrmathalgebras",
    ),
    (
        r"^    permissions:\n(?:      [a-z-]+: [a-z]+\n)*      id-token: write\n",
        "publish must have permissions id-token: write",
    ),
    (r"^      contents: read\s*$", "publish must have permissions contents: read"),
)


def split_jobs(lines: list[str]) -> tuple[list[str], Jobs]:
    """Return the top-level lines and an ordered list of (job name, job lines)."""
    top: list[str] = []
    jobs: Jobs = []
    current: tuple[str, list[str]] | None = None
    in_jobs = False
    for line in lines:
        if re.match(r"^\S", line):
            in_jobs = line.rstrip() == "jobs:"
            current = None
            top.append(line)
            continue
        match = JOB.match(line) if in_jobs else None
        if match:
            current = (match.group(1), [])
            jobs.append(current)
        elif current is not None:
            current[1].append(line)
        else:
            top.append(line)
    return top, jobs


def check_trigger(top: list[str], errors: list[str]) -> None:
    """Check the on: block and the workflow-level permissions."""
    text = "\n".join(top)
    if not re.search(r"^on:\s*$", text, ML):
        errors.append("no 'on:' block")
    tags = re.findall(r"^    tags:\s*\[(.*)\]\s*$", text, ML)
    if len(tags) != 1:
        errors.append("on.push needs exactly one 'tags: [...]' line")
    else:
        values = [v.strip().strip("\"'") for v in tags[0].split(",") if v.strip()]
        if values != ["py-v*"]:
            errors.append(f"on.push.tags must be exactly py-v*, found {values}")
    if not re.search(r"^  workflow_dispatch:\s*$", text, ML):
        errors.append("workflow_dispatch trigger missing")
    if "id-token" in text:
        errors.append("id-token permission must not be set at workflow level")


def check_jobs(jobs: Jobs, errors: list[str]) -> None:
    """Check the job order and the settings of the publish job."""
    names = [name for name, _ in jobs]
    if names != ["wheels", "sdist", "freethreaded", "publish"]:
        errors.append(f"jobs must be wheels, sdist, freethreaded, publish; found {names}")
        return
    if "id-token" in "\n".join("\n".join(lines) for _, lines in jobs[:3]):
        errors.append("id-token permission must be only on publish")
    check_extra_jobs(jobs[1:3], errors)
    publish_lines = jobs[3][1]
    publish = "\n".join(publish_lines) + "\n"
    errors.extend(message for rule, message in PUBLISH_RULES if not re.search(rule, publish, ML))
    if re.search(r"secrets\.|password:|api-token", publish):
        errors.append("publish must not use a token or a secret")
    check_publish_steps(publish_lines, errors)


def check_extra_jobs(jobs: Jobs, errors: list[str]) -> None:
    """Check that the jobs that publish does not need name every artifact with the prefix extra-."""
    for name, lines in jobs:
        text = "\n".join(lines)
        artifacts = re.findall(r"^          name: (.+?)\s*$", text, ML)
        if not artifacts or not all(a.startswith("extra-") for a in artifacts):
            errors.append(f"job {name} must upload only extra- artifacts")
    sdist = "\n".join(jobs[0][1])
    if re.search(r"capi|_lib|cargo build", sdist):
        errors.append("job sdist must not build or copy the C library")
    free = "\n".join(jobs[1][1])
    needed = (
        'python: ["3.14t"]',
        "fail-fast: false",
        "--no-default-features --features free-threaded",
    )
    errors.extend(f"job freethreaded needs '{n}'" for n in needed if n not in free)


def find_steps(lines: list[str]) -> tuple[int | None, int | None, int | None]:
    """Return the line numbers of the download, version check and upload steps."""
    download = version = upload = None
    for number, line in enumerate(lines):
        if "actions/download-artifact@" in line and download is None:
            download = number
        if "python/pyproject.toml" in line and version is None:
            rest = "\n".join(lines[number:])
            if "${TAG#py-v}" in rest and "exit 1" in rest:
                version = number
        if PUBLISH_ACTION in line:
            upload = number
    return download, version, upload


def check_publish_steps(lines: list[str], errors: list[str]) -> None:
    """Check the steps of publish: download, version check, then upload."""
    download, version, upload = find_steps(lines)
    text = "\n".join(lines)
    if download is None:
        errors.append("publish must download the wheels with actions/download-artifact")
    settings = ("pattern: wheels-*", "merge-multiple: true", "path: dist")
    errors.extend(f"download-artifact needs '{s}'" for s in settings if s not in text)
    if version is None:
        errors.append("publish needs the version check of python/pyproject.toml against the tag")
    if upload is None:
        errors.append("publish must run pypa/gh-action-pypi-publish")
    elif "packages-dir: dist" not in "\n".join(lines[upload:]):
        errors.append("pypa/gh-action-pypi-publish needs packages-dir: dist")
    if download is None or version is None or upload is None:
        return
    if not download < version < upload:
        errors.append("publish step order must be download, version check, upload")


def check_pins(lines: list[str], errors: list[str]) -> None:
    """Check that every uses: line pins a 40-hex commit with a version comment."""
    for number, line in enumerate(lines, 1):
        if re.match(r"^\s*#", line):
            continue
        if USES.match(line) and not PIN.match(line):
            errors.append(f"line {number}: uses: must pin a 40-hex commit with a version comment")
    if "owner: confirm the SHA" in "\n".join(lines):
        errors.append("remove the 'owner: confirm the SHA' comment")


def check_runners(name: str, text: str) -> list[str]:
    """Return one error for each line of a workflow that names a retired macOS runner."""
    return [
        f"{name}: line {number}: retired macOS runner (use macos-15-intel or macos-15)"
        for number, line in enumerate(text.splitlines(), 1)
        if RETIRED_RUNNER.search(line)
    ]


def check(text: str) -> list[str]:
    """Return the errors of the workflow text (empty when it is correct)."""
    lines = text.splitlines()
    errors: list[str] = []
    top, jobs = split_jobs(lines)
    check_trigger(top, errors)
    check_jobs(jobs, errors)
    check_pins(lines, errors)
    errors.extend(check_runners(str(WORKFLOW), text))
    return errors


MUTATIONS = (
    ('tags: ["py-v*"]', 'tags: ["v*"]'),
    ('tags: ["py-v*"]', 'tags: ["py-v*", "v*"]'),
    ("  workflow_dispatch:\n", ""),
    ("    needs: wheels\n", ""),
    ("      id-token: write\n", "      id-token: none\n"),
    ("permissions:\n  contents: read\n", "permissions:\n  contents: read\n  id-token: write\n"),
    ("    if: startsWith(github.ref, 'refs/tags/py-v')\n", ""),
    ("${TAG#py-v}", "${TAG}"),
    ("            exit 1\n", ""),
    ("pattern: wheels-*", "pattern: wheel"),
    ("packages-dir: dist", "packages-dir: wheelhouse"),
    ("      name: pypi\n", "      name: release\n"),
    ("9000827ccba6bdab643e8b6fd33ac0654aef8333", "v8"),
    (" # v7.0.2", ""),
    ("e97e2d8cc328f1b50210efc529dca0028893a2d9", "stable"),
    (" # stable", ""),
    ("  publish:\n", "  upload:\n"),
    ("          name: extra-sdist\n", "          name: wheels-sdist\n"),
    ("          name: extra-freethreaded-", "          name: freethreaded-"),
    ("--no-default-features --features free-threaded", "--features free-threaded"),
    ('        python: ["3.14t"]\n', '        python: ["3.12"]\n'),
    ("          cmp LICENSE-MIT python/LICENSE-MIT\n", "          cargo build --release -p x\n"),
    ("os: macos-15-intel,", "os: macos-13,"),
    ("os: macos-15,", "os: macos-14,"),
)


def self_test(text: str) -> list[str]:
    """Return the failures: the real file must pass and each mutation must fail."""
    failures = []
    if check(text):
        failures.append("the real workflow does not pass")
    for old, new in MUTATIONS:
        if old not in text:
            failures.append(f"mutation source not found: {old!r}")
        elif not check(text.replace(old, new, 1)):
            failures.append(f"mutation not rejected: {old!r} -> {new!r}")
    if not check_runners("other.yml", "runs-on: macos-13\n"):
        failures.append("a retired runner in another workflow file is not rejected")
    if check_runners("other.yml", "runs-on: macos-15\n"):
        failures.append("a current runner in another workflow file is rejected")
    return failures


def main() -> int:
    """Check the workflow, or run the self-test with --self-test."""
    text = WORKFLOW.read_text(encoding="utf-8")
    if "--self-test" in sys.argv[1:]:
        failures = self_test(text)
        for failure in failures:
            print(f"check_wheels_workflow self-test: {failure}", file=sys.stderr)
        if failures:
            return 1
        print(f"check_wheels_workflow self-test: {len(MUTATIONS)} mutations rejected")
        return 0
    errors = check(text)
    for other in sorted(WORKFLOWS.glob("*.yml")):
        if other != WORKFLOW:
            errors.extend(check_runners(str(other), other.read_text(encoding="utf-8")))
    for error in errors:
        print(f"gate: ERROR: {WORKFLOW}: {error}", file=sys.stderr)
    if errors:
        return 1
    print(f"{WORKFLOW}: trigger, jobs, permissions, version check and pins are correct")
    return 0


if __name__ == "__main__":
    sys.exit(main())
