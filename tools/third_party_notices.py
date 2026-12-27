"""Build the compiled Rust dependency licence section in the repository NOTICE."""

import json
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
MARK = "==== Licence texts of compiled Rust dependencies ===="


def cargo(folder: Path, *args: str) -> str:
    """Run a locked, offline Cargo metadata command."""
    return subprocess.run(
        ["cargo", *args, "--locked", "--offline"],
        cwd=folder,
        capture_output=True,
        text=True,
        check=True,
    ).stdout


def compiled_packages() -> dict[tuple[str, str], dict]:
    """Return non-project packages linked into any locked workspace target."""
    found = {}
    locks = sorted(
        path
        for pattern in ("Cargo.lock", "*/Cargo.lock", "*/*/Cargo.lock")
        for path in ROOT.glob(pattern)
    )
    for lock in locks:
        folder = lock.parent
        tree = cargo(
            folder,
            "tree",
            "--workspace",
            "--edges=normal,no-proc-macro",
            "--prefix=none",
        )
        used = {tuple(line.split()[:2]) for line in tree.splitlines() if line.strip()}
        metadata = json.loads(cargo(folder, "metadata", "--format-version=1"))
        for package in metadata["packages"]:
            key = (package["name"], "v" + package["version"])
            project_package = package["source"] is None and not package["name"] == "ricemath-core"
            if not project_package and key in used:
                found[(package["name"], package["version"])] = package
    return found


def license_text(package: dict) -> str:
    """Read the licence file or files selected by Cargo's SPDX expression."""
    folder = Path(package["manifest_path"]).parent
    files = sorted(
        path
        for path in folder.iterdir()
        if path.is_file() and path.name.upper().startswith(("LICENSE", "LICENCE", "COPYING", "NOTICE"))
    )
    expression = package.get("license") or ""
    if "MIT" in expression and "Apache-2.0" in expression:
        wanted = [path for path in files if "MIT" in path.name.upper() or "APACHE" in path.name.upper()]
    elif "MIT" in expression:
        wanted = [path for path in files if "MIT" in path.name.upper()]
    elif "Apache-2.0" in expression:
        wanted = [path for path in files if "APACHE" in path.name.upper()]
    else:
        wanted = files
    if not wanted and len(files) == 1:
        wanted = files
    if not wanted:
        raise SystemExit(f"third_party_notices: {package['name']} {package['version']} has no matching licence file")
    return "\n\n".join(path.read_text(encoding="utf-8").strip() for path in wanted)


def generated_notice() -> str:
    """Keep the existing notice text and replace its generated final section."""
    notice_path = ROOT / "NOTICE"
    head = notice_path.read_text(encoding="utf-8").split(MARK, 1)[0].rstrip()
    sections = [MARK]
    for (name, version), package in sorted(compiled_packages().items()):
        sections.append(
            f"---- {name} {version} ({package.get('license') or 'licence file'}) ----\n\n"
            f"{license_text(package)}"
        )
    return "\n\n".join([head, *sections]) + "\n"


def main() -> int:
    """Write the generated section or check that NOTICE is current."""
    path = ROOT / "NOTICE"
    expected = generated_notice()
    if "--write" in sys.argv:
        path.write_text(expected, encoding="utf-8")
        return 0
    if path.read_text(encoding="utf-8") != expected:
        print("NOTICE is out of date; run python3 -I tools/third_party_notices.py --write")
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
