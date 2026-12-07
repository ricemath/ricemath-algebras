"""Check .github/workflows/wheels.yml with plain text rules (standard library only).

The workflow cannot run in the factory, so the gate checks its structure offline:
the py-v* trigger, the job order (publish needs wheels), the id-token permission only on
publish, the version check before the upload, and a 40-hex commit pin with a version
comment on every uses: line. Run with --self-test to check that each rule rejects a bad file.
"""

import pathlib
import re
import sys

WORKFLOW = pathlib.Path(".github/workflows/wheels.yml")
PIN = re.compile(
    r"^\s*(?:-\s+)?uses:\s+[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+(?:/[-A-Za-z0-9_./]+)?"
    r"@[0-9a-f]{40} # v\d+(?:\.\d+)*\s*$"
)
USES = re.compile(r"^\s*(?:-\s+)?uses:")
JOB = re.compile(r"^  ([A-Za-z0-9_-]+):\s*$")
PUBLISH_ACTION = "pypa/gh-action-pypi-publish@"


def split_jobs(lines):
    """Return the top-level text and an ordered list of (job name, job lines)."""
    top, jobs, current = [], [], None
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


def check_trigger(top, errors):
    text = "\n".join(top)
    if not re.search(r"^on:\s*$", text, re.M):
        errors.append("no 'on:' block")
    tags = re.findall(r"^    tags:\s*\[(.*)\]\s*$", text, re.M)
    if len(tags) != 1:
        errors.append("on.push needs exactly one 'tags: [...]' line")
    else:
        values = [v.strip().strip("\"'") for v in tags[0].split(",") if v.strip()]
        if values != ["py-v*"]:
            errors.append("on.push.tags must be exactly py-v*, found %s" % values)
    if not re.search(r"^  workflow_dispatch:\s*$", text, re.M):
        errors.append("workflow_dispatch trigger missing")
    if "id-token" in text:
        errors.append("id-token permission must not be set at workflow level")


def check_jobs(jobs, errors):
    names = [name for name, _ in jobs]
    if names != ["wheels", "publish"]:
        errors.append("jobs must be wheels then publish, found %s" % names)
        return
    wheels = "\n".join(jobs[0][1])
    publish_lines = jobs[1][1]
    publish = "\n".join(publish_lines)
    if "id-token" in wheels:
        errors.append("id-token permission must be only on publish")
    if not re.search(r"^    needs:\s*\[?\s*wheels\s*\]?\s*$", publish, re.M):
        errors.append("publish must need wheels")
    if not re.search(r"^    runs-on:\s*ubuntu-24\.04\s*$", publish, re.M):
        errors.append("publish must run on ubuntu-24.04")
    if not re.search(
        r"^    if:\s*startsWith\(github\.ref,\s*'refs/tags/py-v'\)\s*$", publish, re.M
    ):
        errors.append("publish must run only when github.ref starts with refs/tags/py-v")
    if not re.search(r"^    environment:\n      name: pypi\n", publish, re.M):
        errors.append("publish must use the environment pypi")
    if "url: https://pypi.org/p/pyrmalgebras" not in publish:
        errors.append("publish environment url must be https://pypi.org/p/pyrmalgebras")
    if not re.search(
        r"^    permissions:\n(?:      [a-z-]+: [a-z]+\n)*      id-token: write\n", publish + "\n", re.M
    ):
        errors.append("publish must have permissions id-token: write")
    if not re.search(r"^      contents: read\s*$", publish, re.M):
        errors.append("publish must have permissions contents: read")
    if re.search(r"secrets\.|password:|api-token", publish):
        errors.append("publish must not use a token or a secret")
    check_publish_steps(publish_lines, errors)


def check_publish_steps(lines, errors):
    download = version = upload = None
    for number, line in enumerate(lines):
        if "actions/download-artifact@" in line and download is None:
            download = number
        if "python/pyproject.toml" in line and "${TAG#py-v}" in "\n".join(lines[number:]):
            version = number if version is None else version
        if PUBLISH_ACTION in line:
            upload = number
    text = "\n".join(lines)
    if download is None:
        errors.append("publish must download the wheels with actions/download-artifact")
    else:
        for setting in ("pattern: wheels-*", "merge-multiple: true", "path: dist"):
            if setting not in text:
                errors.append("download-artifact needs '%s'" % setting)
    if version is None or "exit 1" not in text:
        errors.append("publish needs the version check of python/pyproject.toml against the tag")
    if upload is None:
        errors.append("publish must run pypa/gh-action-pypi-publish")
    elif "packages-dir: dist" not in "\n".join(lines[upload:]):
        errors.append("pypa/gh-action-pypi-publish needs packages-dir: dist")
    if None not in (download, version, upload) and not download < version < upload:
        errors.append("publish step order must be download, version check, upload")


def check_pins(lines, errors):
    for number, line in enumerate(lines, 1):
        if re.match(r"^\s*#", line):
            continue
        if USES.match(line) and not PIN.match(line):
            errors.append("line %d: uses: must pin a 40-hex commit with a version comment" % number)
    if "owner: confirm the SHA" in "\n".join(lines):
        errors.append("remove the 'owner: confirm the SHA' comment")


def check(text):
    lines = text.splitlines()
    errors = []
    top, jobs = split_jobs(lines)
    check_trigger(top, errors)
    check_jobs(jobs, errors)
    check_pins(lines, errors)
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
    ("  publish:\n", "  upload:\n"),
)


def self_test(text):
    failures = []
    if check(text):
        failures.append("the real workflow does not pass")
    for old, new in MUTATIONS:
        if old not in text:
            failures.append("mutation source not found: %r" % old)
        elif not check(text.replace(old, new, 1)):
            failures.append("mutation not rejected: %r -> %r" % (old, new))
    return failures


def main():
    text = WORKFLOW.read_text(encoding="utf-8")
    if "--self-test" in sys.argv[1:]:
        failures = self_test(text)
        for failure in failures:
            print("check_wheels_workflow self-test: " + failure, file=sys.stderr)
        if failures:
            return 1
        print("check_wheels_workflow self-test: %d mutations rejected" % len(MUTATIONS))
        return 0
    errors = check(text)
    for error in errors:
        print("gate: ERROR: %s: %s" % (WORKFLOW, error), file=sys.stderr)
    if errors:
        return 1
    print("%s: trigger, jobs, permissions, version check and pins are correct" % WORKFLOW)
    return 0


if __name__ == "__main__":
    sys.exit(main())
