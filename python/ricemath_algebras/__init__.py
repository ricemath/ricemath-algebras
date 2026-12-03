# Copyright (c) 2026 Kevin J. Rice
"""Standard-library Python bindings to the checked ricemath-algebras C library."""

from . import _errors, _functions, _native

__all__ = ["basis_product", "conj", "mul", "norm"]
__all__ += ["associator", "commutator", "div_left", "div_right", "inverse"]
__all__ += ["moufang_left", "moufang_middle", "moufang_right"]
__all__ += ["dual_cos", "dual_cosh", "dual_sin", "dual_sinh", "dual_tan", "dual_tanh"]
__all__ += ["dual_acos", "dual_asin", "dual_asinh", "dual_atan", "dual_powf", "dual_sqrt"]
__all__ += ["dual_acosh", "dual_atanh", "dual_exp_m1", "dual_ln_1p"]
__version__ = _native.LIB.rm_algebras_version().decode()
LibraryNotFoundError = _native.LibraryNotFoundError
for _name, _value in vars(_errors).items():
    if _name.endswith("Error") or _name == "ErrorKind":
        globals()[_name] = _value
_public = {name: _functions.factory(name, params) for name, params in _functions.FUNCTIONS.items()}


def __getattr__(name: str) -> object:
    """Resolve the public functions generated from the parameter table."""
    try:
        return _public[name]
    except KeyError as error:
        raise AttributeError(name) from error
