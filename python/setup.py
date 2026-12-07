# Copyright (c) 2026 Kevin J. Rice
"""Build the C library of `capi/` with cargo and put it inside the platform wheel."""

import os
import shutil
import sys
import sysconfig
from pathlib import Path

from setuptools import setup
from setuptools.command.build_py import build_py

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent
CRATE = "ricemath-algebras-capi"
BUILD_BASE = ROOT / "target/python-build"


def library_name() -> str:
    """Return the file name of the shared C library on this platform."""
    if sys.platform == "win32":
        return "ricemath_algebras_capi.dll"
    if sys.platform == "darwin":
        return "libricemath_algebras_capi.dylib"
    return "libricemath_algebras_capi.so"


class BuildWithLibrary(build_py):
    """Run cargo, then copy the shared library into the build copy of `pyrmalgebras/_lib/`."""

    def run(self) -> None:
        """Build the Python files, then the C library."""
        super().run()
        cargo = shutil.which("cargo") or "cargo"
        # `--manifest-path` builds the workspace of the repository root from any working folder.
        manifest = str(ROOT / "Cargo.toml")
        self.spawn(
            [cargo, "build", "--release", "--locked", "-p", CRATE, "--manifest-path", manifest]
        )
        target = Path(os.environ.get("CARGO_TARGET_DIR") or ROOT / "target")
        target = target.resolve()  # cargo reads a relative CARGO_TARGET_DIR from the working folder
        triple = os.environ.get("CARGO_BUILD_TARGET")
        release = (target / triple if triple else target) / "release"
        source = release / library_name()
        if not source.is_file():
            message = f"cargo built no C library at {source}"
            raise FileNotFoundError(message)
        destination = Path(self.build_lib) / "pyrmalgebras" / "_lib"
        destination.mkdir(parents=True, exist_ok=True)
        shutil.copy2(source, destination / library_name())


BUILD_BASE.mkdir(parents=True, exist_ok=True)
# ctypes loads the library from any Python 3, so the tag is `py3-none-<platform>`; the explicit
# platform name keeps the wheel from ever being `-any`.
setup(
    cmdclass={"build_py": BuildWithLibrary},
    options={
        "build": {"build_base": str(BUILD_BASE)},
        "egg_info": {"egg_base": str(BUILD_BASE)},
        "bdist_wheel": {"plat_name": sysconfig.get_platform()},
    },
)
