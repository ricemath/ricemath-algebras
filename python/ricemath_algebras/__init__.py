# Copyright (c) 2026 Kevin J. Rice
"""Standard-library Python bindings to the checked ricemath-algebras C library."""

from ._errors import (
    AlgebrasError as AlgebrasError,
)
from ._errors import (
    ErrorKind as ErrorKind,
)
from ._errors import (
    InvalidInputError as InvalidInputError,
)
from ._errors import (
    NoValueError as NoValueError,
)
from ._errors import (
    NullPointerError as NullPointerError,
)
from ._errors import (
    PanicError as PanicError,
)
from ._errors import (
    UnknownError as UnknownError,
)
from ._functions import FUNCTIONS, factory
from ._native import LIB
from ._native import LibraryNotFoundError as LibraryNotFoundError

__all__ = list(FUNCTIONS)
__version__ = LIB.rm_algebras_version().decode()
globals().update({name: factory(name, parameters) for name, parameters in FUNCTIONS.items()})
