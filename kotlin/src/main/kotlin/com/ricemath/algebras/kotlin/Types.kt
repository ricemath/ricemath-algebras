// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources.
package com.ricemath.algebras.kotlin

/**
 * The result of a division with remainder.
 *
 * @property quotient the quotient: whole numbers (doubled coordinates)
 * @property remainder the remainder: whole numbers (doubled coordinates)
 */
public data class DivRem(val quotient: LongArray, val remainder: LongArray)

/**
 * The result of the exponential of a derivation.
 *
 * @property matrix the matrix of 8 by 8: 64 numbers row by row
 * @property defect how far the matrix is from an automorphism, 0 for an exact one
 */
public data class ExpDerivation(val matrix: DoubleArray, val defect: Double)

/**
 * The angles and singularity flag of an Euler rotation conversion.
 *
 * @property angles the three angles in radians, in the requested order
 * @property gimbal true at gimbal lock, where the third angle is set to zero
 */
public data class EulerAngles(val angles: DoubleArray, val gimbal: Boolean)

/**
 * The sign and the index of the product of two basis elements.
 *
 * @property sign the sign, -1 or 1 (no unit)
 * @property index the index of the basis element (no unit)
 */
public data class BasisProduct(val sign: Int, val index: Long)

/**
 * A value with its covariance matrix.
 * The standard deviation of part `i` is the square root of `covariance[i * value.size + i]`.
 *
 * @property value the value: the parts of the element
 * @property covariance the covariance matrix, row by row: value.size squared numbers
 */
public data class Uncertain(val value: DoubleArray, val covariance: DoubleArray)
