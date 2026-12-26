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
from pathlib import Path

DEFAULT = Path("vendor/generated/num-core")
SNAPSHOT = "SNAPSHOT"


def read_list(folder: Path) -> dict[str, str]:
    """Return the {path: sha256} map of the file lines of SNAPSHOT."""
    listed = {}
    for line in (folder / SNAPSHOT).read_text(encoding="utf-8").splitlines():
        parts = line.split(" ")
        if parts[0] == "file" and len(parts) == 3:
            listed[parts[2]] = parts[1]
    return listed


def digest(path: Path) -> str:
    """Return the SHA-256 of a file as lower-case hex digits."""
    return hashlib.sha256(path.read_bytes()).hexdigest()


def present(folder: Path) -> set[str]:
    """Return every file and link below folder, relative, except SNAPSHOT itself."""
    found = {
        full.relative_to(folder).as_posix()
        for full in folder.rglob("*")
        if full.is_symlink() or not full.is_dir()
    }
    found.discard(SNAPSHOT)
    return found


def check(folder: Path) -> list[str]:
    """Return the list of error texts for a folder (empty when it matches)."""
    if not (folder / SNAPSHOT).is_file():
        return [f"{SNAPSHOT}: missing"]
    errors = []
    listed = read_list(folder)
    for rel, want in sorted(listed.items()):
        full = folder / rel
        if full.is_symlink():
            errors.append(f"{rel}: is a link")
        elif not full.is_file():
            errors.append(f"{rel}: missing")
        elif digest(full) != want:
            errors.append(f"{rel}: changed")
    errors.extend(f"{rel}: extra" for rel in sorted(present(folder) - set(listed)))
    return errors


def report(folder: Path) -> int:
    """Print the errors of a folder and return the exit code."""
    errors = check(folder)
    for error in errors:
        sys.stderr.write(f"check_core_snapshot: {error}\n")
    return 1 if errors else 0


def damage_changed(folder: Path) -> None:
    """Append one byte to a listed file."""
    with (folder / "src" / "lib.rs").open("ab") as handle:
        handle.write(b" ")


def damage_missing(folder: Path) -> None:
    """Delete a listed file of the copy."""
    (folder / "src" / "dual.rs").unlink()


def damage_extra(folder: Path) -> None:
    """Add a file that SNAPSHOT does not list."""
    (folder / "extra.rs").write_text("x", encoding="utf-8")


def damage_linked(folder: Path) -> None:
    """Replace a listed file by a link."""
    (folder / "NOTICE").unlink()
    (folder / "NOTICE").symlink_to("README.md")


def self_test() -> int:
    """Copy the folder below target/, damage the copies in four ways and expect each error."""
    base = Path("target/core-snapshot-self-test")
    if base.is_dir():
        shutil.rmtree(base)
    cases = [
        ("changed", damage_changed, "src/lib.rs"),
        ("missing", damage_missing, "src/dual.rs"),
        ("extra", damage_extra, "extra.rs"),
        ("linked", damage_linked, "NOTICE"),
    ]
    clean = base / "clean"
    shutil.copytree(DEFAULT, clean)
    if check(clean):
        sys.stderr.write("check_core_snapshot: self-test: a clean copy failed\n")
        return 1
    for name, damage, named in cases:
        copy = base / name
        shutil.copytree(DEFAULT, copy, symlinks=True)
        damage(copy)
        errors = check(copy)
        if not any(error.startswith(named + ":") for error in errors):
            sys.stderr.write(f"check_core_snapshot: self-test: case {name} not found: {errors}\n")
            return 1
    shutil.rmtree(base)
    sys.stdout.write("check_core_snapshot: self-test ok\n")
    return 0


def main(argv: list[str]) -> int:
    """Entry point."""
    root = Path(__file__).resolve().parent.parent
    os.chdir(root)
    if argv[1:] == ["--self-test"]:
        return self_test()
    return report(Path(argv[1]) if len(argv) > 1 else DEFAULT)


if __name__ == "__main__":
    sys.exit(main(sys.argv))
