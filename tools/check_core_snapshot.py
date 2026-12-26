#!/usr/bin/env python3
"""Check the checked copy of the shared number crate against its SNAPSHOT list.

Usage: tools/check_core_snapshot.py [folder]     (default: vendor/generated/num-core)
       tools/check_core_snapshot.py --self-test  (works on copies below target/)

Each `file <sha256> <path>` line of SNAPSHOT must match one regular file of the folder.
A missing, extra, changed or linked file is an error that names the file.
"""

import hashlib
import os
import shutil
import sys

DEFAULT = os.path.join("vendor", "generated", "num-core")
SNAPSHOT = "SNAPSHOT"


def read_list(folder):
    """Return the {path: sha256} map of the file lines of SNAPSHOT."""
    listed = {}
    with open(os.path.join(folder, SNAPSHOT), encoding="utf-8") as handle:
        for line in handle:
            parts = line.rstrip("\n").split(" ")
            if parts[0] == "file" and len(parts) == 3:
                listed[parts[2]] = parts[1]
    return listed


def digest(path):
    """Return the SHA-256 of a file as lower-case hex digits."""
    with open(path, "rb") as handle:
        return hashlib.sha256(handle.read()).hexdigest()


def present(folder):
    """Return every file and link below folder, relative, except SNAPSHOT itself."""
    found = set()
    for root, dirs, files in os.walk(folder):
        for name in dirs + files:
            full = os.path.join(root, name)
            rel = os.path.relpath(full, folder).replace(os.sep, "/")
            if os.path.islink(full) or not os.path.isdir(full):
                found.add(rel)
    found.discard(SNAPSHOT)
    return found


def check(folder):
    """Return the list of error texts for a folder (empty when it matches)."""
    if not os.path.isfile(os.path.join(folder, SNAPSHOT)):
        return [f"{SNAPSHOT}: missing"]
    errors = []
    listed = read_list(folder)
    for rel, want in sorted(listed.items()):
        full = os.path.join(folder, rel)
        if os.path.islink(full):
            errors.append(f"{rel}: is a link")
        elif not os.path.isfile(full):
            errors.append(f"{rel}: missing")
        elif digest(full) != want:
            errors.append(f"{rel}: changed")
    for rel in sorted(present(folder) - set(listed)):
        errors.append(f"{rel}: extra")
    return errors


def report(folder):
    """Print the errors of a folder and return the exit code."""
    errors = check(folder)
    for error in errors:
        print(f"check_core_snapshot: {error}", file=sys.stderr)
    return 1 if errors else 0


def damage_changed(folder):
    """Append one byte to a listed file."""
    with open(os.path.join(folder, "src", "lib.rs"), "ab") as handle:
        handle.write(b" ")


def damage_missing(folder):
    """Delete a listed file of the copy."""
    os.unlink(os.path.join(folder, "src", "dual.rs"))


def damage_extra(folder):
    """Add a file that SNAPSHOT does not list."""
    with open(os.path.join(folder, "extra.rs"), "w", encoding="utf-8") as handle:
        handle.write("x")


def damage_linked(folder):
    """Replace a listed file by a link."""
    os.unlink(os.path.join(folder, "NOTICE"))
    os.symlink("README.md", os.path.join(folder, "NOTICE"))


def self_test():
    """Copy the folder below target/, damage the copies in four ways and expect each error."""
    base = os.path.join("target", "core-snapshot-self-test")
    if os.path.isdir(base):
        shutil.rmtree(base)
    cases = [
        ("changed", damage_changed, "src/lib.rs"),
        ("missing", damage_missing, "src/dual.rs"),
        ("extra", damage_extra, "extra.rs"),
        ("linked", damage_linked, "NOTICE"),
    ]
    clean = os.path.join(base, "clean")
    shutil.copytree(DEFAULT, clean)
    if check(clean):
        print("check_core_snapshot: self-test: a clean copy failed", file=sys.stderr)
        return 1
    for name, damage, named in cases:
        copy = os.path.join(base, name)
        shutil.copytree(DEFAULT, copy, symlinks=True)
        damage(copy)
        errors = check(copy)
        if not any(error.startswith(named + ":") for error in errors):
            print(f"check_core_snapshot: self-test: case {name} not found: {errors}", file=sys.stderr)
            return 1
    shutil.rmtree(base)
    print("check_core_snapshot: self-test ok")
    return 0


def main(argv):
    """Entry point."""
    os.chdir(os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
    if argv[1:] == ["--self-test"]:
        return self_test()
    return report(argv[1] if len(argv) > 1 else DEFAULT)


if __name__ == "__main__":
    sys.exit(main(sys.argv))
