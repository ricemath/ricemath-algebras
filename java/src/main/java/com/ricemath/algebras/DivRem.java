package com.ricemath.algebras;

/**
 * The result of a division with remainder of integral quaternions or octonions.
 *
 * @param quotient the quotient (doubled coordinates)
 * @param remainder the remainder (doubled coordinates); its norm is smaller than the norm of the divisor
 */
public record DivRem(long[] quotient, long[] remainder) {}
