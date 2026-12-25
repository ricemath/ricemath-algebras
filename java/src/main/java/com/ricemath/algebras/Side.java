package com.ricemath.algebras;

/** The side of a zero divisor test or an annihilator: the element acts from the left or from the right. */
public enum Side {
    /** The element multiplies from the left. */
    LEFT(0),
    /** The element multiplies from the right. */
    RIGHT(1);

    private final int code;

    Side(int code) {
        this.code = code;
    }

    /**
     * Gives the code of the C library.
     *
     * @return 0 for the left side, 1 for the right side
     */
    public int code() {
        return code;
    }
}
