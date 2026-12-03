# Copyright (c) 2026 Kevin J. Rice
"""Standard-library Python bindings to the checked ricemath-algebras C library."""

from . import _errors, _functions, _native

__all__ = []
__all__ += ["basis_product", "mul", "conj", "inverse", "div_right", "div_left", "commutator"]
__all__ += ["associator", "moufang_left", "moufang_right", "moufang_middle", "norm", "dual_sin"]
__all__ += ["dual_cos", "dual_tan", "dual_sinh", "dual_cosh", "dual_tanh", "dual_atan", "dual_sqrt"]
__all__ += ["dual_powf", "dual_asin", "dual_acos", "dual_asinh", "dual_acosh", "dual_atanh"]
__all__ += ["dual_exp_m1", "dual_ln_1p"]
__version__ = _native.LIB.rm_algebras_version().decode()
LibraryNotFoundError = _native.LibraryNotFoundError
for _name, _value in vars(_errors).items():
    if _name.endswith("Error") or _name == "ErrorKind":
        globals()[_name] = _value
for _name, _parameters in _functions.FUNCTIONS.items():
    globals()[_name] = _functions.factory(_name, _parameters)
