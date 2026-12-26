package com.ricemath.algebras;

import java.math.BigInteger;

/**
 * An exact fraction {@code num/den} with 128-bit signed parts, as the C library holds it.
 *
 * @param num the numerator
 * @param den the denominator (not 0)
 */
public record Ratio(BigInteger num, BigInteger den) {
    /**
     * Makes the fraction {@code n/1}.
     *
     * @param n the whole number
     * @return the fraction
     */
    public static Ratio of(long n) {
        return new Ratio(BigInteger.valueOf(n), BigInteger.ONE);
    }

    /**
     * Makes the fraction {@code n/d}.
     *
     * @param n the numerator
     * @param d the denominator (not 0)
     * @return the fraction
     */
    public static Ratio of(long n, long d) {
        return new Ratio(BigInteger.valueOf(n), BigInteger.valueOf(d));
    }
}
