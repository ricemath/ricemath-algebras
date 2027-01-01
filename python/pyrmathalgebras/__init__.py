# Copyright (c) 2026 Kevin J. Rice
"""Python bindings to ricemath-algebras: the compiled pyo3 module, else the ctypes layer."""

from types import ModuleType as _ModuleType

from . import _errors, _exact, _functions, _hyper, _large, _native, _oct

_compiled: _ModuleType | None
try:
    from . import _native_pyo3 as _compiled
except ImportError:  # a source tree or a wheel without the compiled module: use ctypes
    _compiled = None

# The layer in use: "pyo3" (the compiled module of the wheel) or "ctypes" (the C library).
_backend = "ctypes" if _compiled is None else "pyo3"

# Keep the original wildcard surface stable; part 2 also supports named imports.
(*__all__,) = _functions.FUNCTIONS
__version__ = _native.LIB.rm_algebras_version().decode()
LibraryNotFoundError = _native.LibraryNotFoundError
for _name, _value in vars(_errors).items():
    if _name.endswith("Error") or _name == "ErrorKind":
        globals()[_name] = _value if _compiled is None else getattr(_compiled, _name, _value)
for _name, _parameters in (_functions.FUNCTIONS | _functions.PART2).items():
    if _compiled is None:
        globals()[_name] = _functions.factory(_name, _parameters)
    else:
        globals()[_name] = getattr(_compiled, _name)
for _name in _exact.NAMES:
    globals()[_name] = getattr(_exact, _name)
for _name in _hyper.NAMES:
    globals()[_name] = getattr(_hyper, _name)
for _name in _oct.NAMES:
    globals()[_name] = getattr(_oct if _compiled is None else _compiled, _name)
for _name in _large.NAMES:
    globals()[_name] = getattr(_large if _compiled is None else _compiled, _name)

from . import _form_call, _forms  # noqa: E402

# The name stays one name: it picks the plain, f32 or ratio form from the argument types.
for _name in _forms.FORMS:
    if _name in globals():
        globals()[_name] = _form_call.dispatch(_name, globals()[_name])
