# Install pyrmathalgebras

This guide shows how to install the Python package `pyrmathalgebras`.
The package has no runtime dependency.

## Install with pip

Run this command:

```sh
pip install pyrmathalgebras
```

The package needs CPython 3.11 or later (`requires-python = ">=3.11"`).
The wheel tag is `cp311-abi3`.
One wheel for each platform works with all CPython versions from 3.11.
[The wheel list](python-wheels.md) shows the platforms.

## Use a virtual environment

Use a virtual environment to keep the package apart from other packages.

On Linux and macOS:

```sh
python3 -m venv .venv
source .venv/bin/activate
pip install pyrmathalgebras
```

On Windows (Command Prompt):

```bat
python -m venv .venv
.venv\Scripts\activate
pip install pyrmathalgebras
```

## Check the installation

Run this code. It uses a function from the package example.

```python
import pyrmathalgebras as algebra

print(algebra.norm([-1], [3.0, 4.0]))
```

The output is `25.0`.
The signature `[-1]` selects the complex numbers.

## Build from source

Use this method when no wheel matches your platform.
The release workflow builds wheels only. It builds no source distribution.
Use a checkout of the repository.

1. Install Rust. The file `rust-toolchain.toml` selects the `stable` channel.
2. Install maturin: `pip install maturin`.
3. Build the C library and copy it into the package. Run these commands from the repository root:

```sh
cargo build --release --locked -p ricemath-algebras-capi
mkdir -p python/pyrmathalgebras/_lib
cp target/release/libricemath_algebras_capi.so python/pyrmathalgebras/_lib/
```

4. Build the wheel with maturin:

```sh
maturin build --release --locked --manifest-path python/pyo3/Cargo.toml --out target/wheels
```

5. Install the wheel from `target/wheels`.

The C library has a different file name on some platforms.
It is `libricemath_algebras_capi.dylib` on macOS.
It is `ricemath_algebras_capi.dll` on Windows.
Use that name in the commands above.

## Use a C library that you built

The package can use a C library that you built.
Set the environment variable `RICEMATH_ALGEBRAS_LIB` to the full path of the library file.
Set it before you import the package.

```sh
RICEMATH_ALGEBRAS_LIB=/absolute/path/libricemath_algebras_capi.so python3 your_script.py
```

An explicit setting has no fallback.
The package then loads only that file.

The package looks for the library in this order:

1. The file named by `RICEMATH_ALGEBRAS_LIB`.
2. The folder `_lib` inside the installed package.
3. The folder `target/release` of the repository.

## Error when no library is found

The ctypes layer raises `LibraryNotFoundError` when it cannot load the library.
`LibraryNotFoundError` is a subclass of `OSError`.
The message shows the value of `RICEMATH_ALGEBRAS_LIB`, the wheel library path and the repository library path.
The compiled pyo3 module of a wheel does not need this library file.

## Uninstall

Run this command:

```sh
pip uninstall pyrmathalgebras
```
