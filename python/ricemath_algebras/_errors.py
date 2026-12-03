# Copyright (c) 2026 Kevin J. Rice
"""Exceptions retain the status and caller-owned detail from each C call."""

from enum import IntEnum

from ._native import LIB, ErrorDetail


class ErrorKind(IntEnum):
    """The six C status kinds."""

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
        self.status = status
        self.kind = status & 255
        self.kind_name = LIB.rm_algebras_error_kind_name(status).decode()
        self.name = detail.field.decode()
        self.reason = detail.reason.decode()
        self.position = (status >> 8) - 1 if status >> 8 else None
        for bit, name in enumerate(("expected", "found", "index", "expected_value", "found_value")):
            if detail.set & (1 << bit):
                setattr(self, name, getattr(detail, name))
        super().__init__(f"{self.kind_name}: {self.name}: {self.reason}")


class InvalidInputError(AlgebrasError, ValueError):
    """An input fails the core validation."""


class NoValueError(AlgebrasError, ArithmeticError):
    """The numeric result does not exist or cannot be represented."""


class NullPointerError(AlgebrasError, ValueError):
    """A required C pointer was null."""


class PanicError(AlgebrasError):
    """The C boundary caught a Rust panic."""


class UnknownError(AlgebrasError):
    """The C library reported an unrecognized failure."""


def check(code: int, detail: ErrorDetail) -> None:
    """Raise the appropriate exception on failure; accept zero as success."""
    if code:
        classes = (UnknownError, InvalidInputError, NoValueError, NullPointerError, PanicError)
        raise classes[code & 255 if 0 < code & 255 < len(classes) else 0](code, detail)
