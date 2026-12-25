package com.ricemath.algebras;

/**
 * The exponential of a derivation of the octonions.
 *
 * @param matrix the matrix of 8 by 8, row by row (64 numbers)
 * @param defect the size of the failure of the automorphism rule (no unit)
 */
public record ExpDerivation(double[] matrix, double defect) {}
