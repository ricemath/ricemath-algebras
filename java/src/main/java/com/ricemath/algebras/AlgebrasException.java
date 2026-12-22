package com.ricemath.algebras;

import java.util.OptionalDouble;
import java.util.OptionalLong;

/** The error of a call to the library. It holds the error kind and the fields of the error detail. */
public final class AlgebrasException extends RuntimeException {
    private static final long serialVersionUID = 1L;

    /** The error kind. */
    private final ErrorKind kind;
    /** The position of the bad argument. */
    private final int argumentPosition;
    /** The name of the bad field. */
    private final String field;
    /** The reason text of the C library. */
    private final String reason;
    private final transient OptionalLong expected;
    private final transient OptionalLong found;
    private final transient OptionalLong index;
    private final transient OptionalDouble expectedValue;
    private final transient OptionalDouble foundValue;

    /**
     * Makes an error.
     *
     * @param kind the error kind
     * @param argumentPosition the position of the argument at fault, counted from 0, or -1 if none
     * @param field the name of the argument at fault, or an empty text
     * @param reason the reason, or an empty text
     * @param expected the expected number, if the library gave one
     * @param found the number found, if the library gave one
     * @param index the index at fault, if the library gave one
     * @param expectedValue the expected value, if the library gave one
     * @param foundValue the value found, if the library gave one
     */
    public AlgebrasException(
            ErrorKind kind,
            int argumentPosition,
            String field,
            String reason,
            OptionalLong expected,
            OptionalLong found,
            OptionalLong index,
            OptionalDouble expectedValue,
            OptionalDouble foundValue) {
        super(kind + (field.isEmpty() ? "" : " in " + field) + (reason.isEmpty() ? "" : ": " + reason));
        this.kind = kind;
        this.argumentPosition = argumentPosition;
        this.field = field;
        this.reason = reason;
        this.expected = expected;
        this.found = found;
        this.index = index;
        this.expectedValue = expectedValue;
        this.foundValue = foundValue;
    }

    /**
     * Gives the error kind.
     *
     * @return the error kind
     */
    public ErrorKind kind() {
        return kind;
    }

    /**
     * Gives the position of the argument at fault.
     *
     * @return the position counted from 0, or -1 when no argument is named
     */
    public int argumentPosition() {
        return argumentPosition;
    }

    /**
     * Gives the name of the argument at fault.
     *
     * @return the name, or an empty text
     */
    public String field() {
        return field;
    }

    /**
     * Gives the reason.
     *
     * @return the reason, or an empty text
     */
    public String reason() {
        return reason;
    }

    /**
     * Gives the expected number, for example an expected length.
     *
     * @return the number, or empty when the library gave none
     */
    public OptionalLong expected() {
        return expected;
    }

    /**
     * Gives the number found, for example the length found.
     *
     * @return the number, or empty when the library gave none
     */
    public OptionalLong found() {
        return found;
    }

    /**
     * Gives the index at fault.
     *
     * @return the index, or empty when the library gave none
     */
    public OptionalLong index() {
        return index;
    }

    /**
     * Gives the expected value.
     *
     * @return the value, or empty when the library gave none
     */
    public OptionalDouble expectedValue() {
        return expectedValue;
    }

    /**
     * Gives the value found.
     *
     * @return the value, or empty when the library gave none
     */
    public OptionalDouble foundValue() {
        return foundValue;
    }
}
