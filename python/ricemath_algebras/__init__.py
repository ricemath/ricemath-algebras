# Copyright (c) 2026 Kevin J. Rice
"""Standard-library Python bindings to the checked ricemath-algebras C library."""

from . import _errors, _functions, _native

# Keep the original wildcard surface stable; part 2 also supports named imports.
(*__all__,) = _functions.FUNCTIONS
__version__ = _native.LIB.rm_algebras_version().decode()
LibraryNotFoundError = _native.LibraryNotFoundError
for _name, _value in vars(_errors).items():
    if _name.endswith("Error") or _name == "ErrorKind":
        globals()[_name] = _value
for _name, _parameters in (_functions.FUNCTIONS | _functions.PART2).items():
    globals()[_name] = _functions.factory(_name, _parameters)
