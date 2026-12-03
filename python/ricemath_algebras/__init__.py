# Copyright (c) 2026 Kevin J. Rice
"""Standard-library Python bindings to the checked ricemath-algebras C library."""

from . import _errors, _functions, _native

__all__ = list(_functions.FUNCTIONS)
__version__ = _native.LIB.rm_algebras_version().decode()
LibraryNotFoundError = _native.LibraryNotFoundError
globals().update(
    {
        name: value
        for name, value in vars(_errors).items()
        if name.endswith("Error") or name == "ErrorKind"
    },
)
globals().update(
    {name: _functions.factory(name, args) for name, args in _functions.FUNCTIONS.items()},
)
