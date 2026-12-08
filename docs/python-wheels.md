# pyrmathalgebras wheels

This page describes the wheels of the Python package `pyrmathalgebras`.
The workflow `.github/workflows/wheels.yml` builds them with maturin.

## Wheels that the workflow builds

All wheels use the `cp311-abi3` tag. One wheel for each platform works with CPython 3.11 and later.

| Operating system | CPU | Wheel platform tag | Python tag |
|---|---|---|---|
| Linux (Ubuntu 24.04 runner) | x86_64 | `manylinux` | `cp311-abi3` |
| Linux (Ubuntu 24.04 Arm runner) | aarch64 | `manylinux` | `cp311-abi3` |
| macOS 15 Intel runner | x86_64 | `macosx` (minimum 10.13) | `cp311-abi3` |
| macOS 15 runner | arm64 | `macosx` (minimum 11.0) | `cp311-abi3` |
| Windows 2022 runner | AMD64 | `win_amd64` | `cp311-abi3` |

The workflow sets `manylinux: auto` for the Linux wheels.
It builds no `musllinux` wheel.
The workflow sets no glibc version.
It sets the macOS minimum with `MACOSX_DEPLOYMENT_TARGET`.

## Source distribution

The workflow runs `maturin build`. It builds wheels only.
It builds no source distribution.
[The install guide](python-install.md) shows how to build a wheel from a checkout.

## What is inside a wheel

A wheel holds these parts:

- The compiled pyo3 module `pyrmathalgebras._native_pyo3` (file `_native_pyo3.abi3.so` on Linux).
- The C library of the crate, in the folder `pyrmathalgebras/_lib/`.
- The ctypes layer, in the Python files of the package (for example `_native.py`).
- The marker file `py.typed`.
- The type stubs `__init__.pyi` and `_native_pyo3.pyi`.
- The files `LICENSE-MIT` and `LICENSE-APACHE`.

The package uses the compiled pyo3 module when it is present.
It uses the ctypes layer and the C library when the module is not present.
The value `pyrmathalgebras._backend` is `"pyo3"` or `"ctypes"`.

## Runtime dependencies

The package has no runtime dependency (`dependencies = []`).

## Check a wheel

For each platform, the workflow installs the wheel in a new virtual environment.
It then runs `python/tests/test_replay.py` and `python/tests/test_pyo3_wheel.py` with the wheel.
The job uploads the wheels as artifacts.

## How a release is made

1. Set `version` in `python/pyproject.toml`.
2. Push the tag `py-v<version>`. For example, the tag for version 0.1.0 is `py-v0.1.0`.
3. The job `wheels` builds and tests a wheel for each platform.
4. The job `publish` runs only for a `py-v*` tag, after the job `wheels`.
5. The job `publish` stops if the `pyproject.toml` version is not the tag without `py-v`.
6. The job `publish` uploads the wheels to PyPI with trusted publishing.

Trusted publishing uses OpenID Connect. The job has no token and no secret.
The file `docs/python-release.md` in the repository has the full release steps.
