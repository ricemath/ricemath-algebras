package com.ricemath.algebras;

/**
 * The product of two basis elements: a sign and the index of the basis element.
 *
 * @param sign the sign, -1 or 1 (no unit)
 * @param index the index of the basis element (no unit)
 */
public record BasisProduct(int sign, long index) {}
