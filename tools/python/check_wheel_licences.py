"""Check that each wheel in FOLDER holds the licence files of the repository root.

Each wheel must hold *.dist-info/licenses/<name> for LICENSE-MIT, LICENSE-APACHE and NOTICE,
equal to the root file. Line ends are made the same before the comparison (Windows may change them).
Standard library only. Usage: python3 -I tools/python/check_wheel_licences.py FOLDER
"""

import pathlib
import sys
import zipfile

NAMES = ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE")
ROOT = pathlib.Path(__file__).resolve().parents[2]


def normal(data: bytes) -> bytes:
    """Return the bytes with CRLF line ends turned into LF."""
    return data.replace(b"\r\n", b"\n")


def problems(wheel: pathlib.Path) -> list[str]:
    """Return the problems of one wheel; an empty list means the wheel is good."""
    errors: list[str] = []
    with zipfile.ZipFile(wheel) as archive:
        for name in NAMES:
            want = normal((ROOT / name).read_bytes())
            matches = [
                entry
                for entry in archive.namelist()
                if entry.endswith(".dist-info/licenses/" + name)
            ]
            if len(matches) != 1:
                errors.append(
                    f"{wheel.name}: expected one *.dist-info/licenses/{name}, found {len(matches)}"
                )
                continue
            if normal(archive.read(matches[0])) != want:
                errors.append(f"{wheel.name}: {name} differs from the root file")
    return errors


def main(argv: list[str]) -> int:
    """Check every wheel in FOLDER; return 0 when all are good, 1 otherwise, 2 on bad usage."""
    if len(argv) != 2:
        print("usage: check_wheel_licences.py FOLDER", file=sys.stderr)
        return 2
    wheels = sorted(pathlib.Path(argv[1]).glob("*.whl"))
    if not wheels:
        print(f"check_wheel_licences.py: no wheel in {argv[1]}", file=sys.stderr)
        return 1
    errors = [error for wheel in wheels for error in problems(wheel)]
    for error in errors:
        print(error, file=sys.stderr)
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
