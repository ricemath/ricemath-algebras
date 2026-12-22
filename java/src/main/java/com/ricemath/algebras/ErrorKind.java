package com.ricemath.algebras;

/** The kind of an error of the library. */
public enum ErrorKind {
    /** An input is not valid, for example a wrong length, NaN or infinity. */
    INVALID_INPUT,
    /** The inputs are valid but the result does not exist. */
    NO_VALUE,
    /** A pointer argument of the C library is null. */
    NULL_POINTER,
    /** The library had an internal error. */
    PANIC,
    /** An error kind that this version of the binding does not know. */
    UNKNOWN_ERROR
}
