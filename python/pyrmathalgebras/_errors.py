# Copyright (c) 2026 Kevin J. Rice
"""Exceptions retain the status and caller-owned detail from each C call."""

from enum import IntEnum
from typing import Final

from ._native import LIB, ErrorDetail

__all__ = [
    "KINDS",
    "AlgebrasError",
    "ErrorKind",
    "InvalidInputError",
    "NoValueError",
    "NullPointerError",
    "PanicError",
    "UnknownError",
    "check",
]

KINDS: Final = "OK INVALID_INPUT NO_VALUE NULL_POINTER PANIC UNKNOWN_ERROR"


class ErrorKind(IntEnum):
    """The status kind of a C call; the value is the low byte of the status."""

    OK = 0
    INVALID_INPUT = 1
    NO_VALUE = 2
    NULL_POINTER = 3
    PANIC = 4
    UNKNOWN_ERROR = 5


class AlgebrasError(Exception):
    """A C failure, including only the numeric fields marked as present."""

    def __init__(self, status: int, detail: ErrorDetail) -> None:
        """Copy the detail so later calls cannot overwrite this exception."""
        self.status: int = status
        self.kind: int = status & 255
        self.kind_name: str = LIB.rm_algebras_error_kind_name(status).decode()
        self.name: str = detail.field.decode()
        self.reason: str = detail.reason.decode()
        self.position: int | None = (status >> 8) - 1 if status >> 8 else None
        for bit, name in enumerate(("expected", "found", "index", "expected_value", "found_value")):
            if detail.set & 1 << bit:
                setattr(self, name, getattr(detail, name))
        super().__init__(f"{self.kind_name}: {self.name}: {self.reason}")


class InvalidInputError(AlgebrasError, ValueError):
    """A caller passed a value the C library rejects."""


class NoValueError(AlgebrasError, ArithmeticError):
    """The C library has no value for the requested operation."""


class NullPointerError(AlgebrasError, ValueError):
    """The C library received a null pointer."""


class PanicError(AlgebrasError):
    """The C library panicked inside a call."""


class UnknownError(AlgebrasError):
    """The C library returned a status it does not name."""


_CLASSES: Final[dict[int, type[AlgebrasError]]] = {
    ErrorKind.INVALID_INPUT: InvalidInputError,
    ErrorKind.NO_VALUE: NoValueError,
    ErrorKind.NULL_POINTER: NullPointerError,
    ErrorKind.PANIC: PanicError,
    ErrorKind.UNKNOWN_ERROR: UnknownError,
}


def check(code: int, detail: ErrorDetail) -> None:
    """Raise the appropriate exception on failure; accept zero as success."""
    if code != ErrorKind.OK:
        raise _CLASSES.get(code & 255, UnknownError)(code, detail)
