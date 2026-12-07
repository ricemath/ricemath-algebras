# Copyright (c) 2026 Kevin J. Rice
"""Build the C library of `capi/` with cargo and put it inside the platform wheel."""

import os
import shutil
import subprocess
import sys
from pathlib import Path

from setuptools import Distribution, setup
from setuptools.command.build_py import build_py

try:
    from setuptools.command.bdist_wheel import bdist_wheel
except ImportError:  # setuptools before 70.1
    from wheel.bdist_wheel import bdist_wheel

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
        command = [cargo, "build", "--release", "--locked", "-p", CRATE]
        subprocess.run(command, cwd=ROOT, check=True)  # noqa: S603
        target = Path(os.environ.get("CARGO_TARGET_DIR") or ROOT / "target")
        if not target.is_absolute():
            target = ROOT / target
        triple = os.environ.get("CARGO_BUILD_TARGET")
        release = (target / triple if triple else target) / "release"
        source = release / library_name()
        if not source.is_file():
            message = f"cargo built no C library at {source}"
            raise FileNotFoundError(message)
        destination = Path(self.build_lib) / "pyrmalgebras" / "_lib"
        destination.mkdir(parents=True, exist_ok=True)
        shutil.copy2(source, destination / library_name())


class PlatformWheel(bdist_wheel):
    """Tag the wheel `py3-none-<platform>`: ctypes loads the library from any Python 3."""

    def get_tag(self) -> tuple[str, str, str]:
        """Keep the platform tag; replace the interpreter and ABI tags."""
        platform = super().get_tag()[2]
        return "py3", "none", platform


class BinaryDistribution(Distribution):
    """Mark the distribution as platform specific: the wheel is never `-any`."""

    def has_ext_modules(self) -> bool:
        """Return True so that the wheel tag names the platform."""
        return True


BUILD_BASE.mkdir(parents=True, exist_ok=True)
setup(
    cmdclass={"build_py": BuildWithLibrary, "bdist_wheel": PlatformWheel},
    distclass=BinaryDistribution,
    options={"build": {"build_base": str(BUILD_BASE)}},
)
