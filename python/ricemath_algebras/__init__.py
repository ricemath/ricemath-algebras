"""Standard-library Python bindings to the checked ricemath-algebras C library."""

from ._errors import (
    AlgebrasError as AlgebrasError,
    ErrorKind as ErrorKind,
    InvalidInputError as InvalidInputError,
    NoValueError as NoValueError,
    NullPointerError as NullPointerError,
    PanicError as PanicError,
    UnknownError as UnknownError,
)
from ._functions import FUNCTIONS, factory
from ._native import LIB, LibraryNotFoundError as LibraryNotFoundError

__all__ = list(FUNCTIONS)
__version__ = LIB.rm_algebras_version().decode()
globals().update({name: factory(name, parameters) for name, parameters in FUNCTIONS.items()})
