// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources.
package com.ricemath.algebras.kotlin

import com.ricemath.algebras.Algebras as JavaAlgebras
import com.ricemath.algebras.Ratio
import java.math.BigInteger

/**
 * The functions of the library. Each function calls the Java class `com.ricemath.algebras.Algebras`
 * and does no calculation of its own. A call that the library rejects throws
 * `com.ricemath.algebras.AlgebrasException`.
 */
public object Algebras {
    /**
     * Gives the version of the C library.
     * @return the version text
     */
    @JvmStatic
    public fun version(): String =
        JavaAlgebras.version()

    /**
     * Gives the sign and the index of the basis product `e_i e_j`.
     * @param gammas the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
     * @param i the index of the first basis element
     * @param j the index of the second basis element
     * @return the sign and the index of the product
     */
    @JvmStatic
    public fun basisProduct(gammas: ByteArray, i: Long, j: Long): BasisProduct =
        JavaAlgebras.basisProduct(gammas, i, j).let { BasisProduct(it.sign(), it.index()) }

    /**
     * Gives the norm of `a`.
     * @param sig the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
     * @param a an element
     * @return the norm (unitless)
     */
    @JvmStatic
    public fun norm(sig: ByteArray, a: DoubleArray): Double =
        JavaAlgebras.norm(sig, a)

    /**
     * Lists the two-term zero-divisor pairs of the algebra. Each pair is six numbers
     * `[i, j, s, k, l, t]` (dimensionless).
     * @param sig the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
     * @return the pairs, each an array of 6 numbers
     */
    @JvmStatic
    public fun twoTermZeroDivisors(sig: ByteArray): Array<ByteArray> =
        JavaAlgebras.twoTermZeroDivisors(sig)

    /**
     * Tests whether an ordered pair of nonzero elements is a zero-divisor pair, exactly.
     * @param sig the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
     * @param a the first element
     * @param b the second element
     * @return true when the product of the pair is zero
     */
    @JvmStatic
    public fun isZeroDivisorPair(sig: ByteArray, a: DoubleArray, b: DoubleArray): Boolean =
        JavaAlgebras.isZeroDivisorPair(sig, a, b)

    /**
     * Gives the kind of the split quaternion `q`.
     * @param q the split quaternion, 4 numbers
     * @return the kind (unitless)
     */
    @JvmStatic
    public fun splitQuaternionKind(q: DoubleArray): Int =
        JavaAlgebras.splitQuaternionKind(q)

    /**
     * Tests commutativity of the algebra.
     * @param sig the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
     * @return true when the algebra has the property
     */
    @JvmStatic
    public fun isCommutative(sig: ByteArray): Boolean =
        JavaAlgebras.isCommutative(sig)

    /**
     * Tests associativity of the algebra.
     * @param sig the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
     * @return true when the algebra has the property
     */
    @JvmStatic
    public fun isAssociative(sig: ByteArray): Boolean =
        JavaAlgebras.isAssociative(sig)

    /**
     * Tests alternativity of the algebra.
     * @param sig the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
     * @return true when the algebra has the property
     */
    @JvmStatic
    public fun isAlternative(sig: ByteArray): Boolean =
        JavaAlgebras.isAlternative(sig)

    /**
     * Tests flexibility of the algebra.
     * @param sig the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
     * @return true when the algebra has the property
     */
    @JvmStatic
    public fun isFlexible(sig: ByteArray): Boolean =
        JavaAlgebras.isFlexible(sig)

    /**
     * Tests the composition property of the algebra.
     * @param sig the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
     * @return true when the algebra has the property
     */
    @JvmStatic
    public fun isComposition(sig: ByteArray): Boolean =
        JavaAlgebras.isComposition(sig)

    /**
     * The conjugate (unitless) of `a`.
     * @param sig the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
     * @param a an element, 2^n numbers
     * @return the conjugate of a
     */
    @JvmStatic
    public fun conj(sig: ByteArray, a: DoubleArray): DoubleArray =
        JavaAlgebras.conj(sig, a)

    /**
     * The inverse (unitless) of `a`.
     * @param sig the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
     * @param a an element, 2^n numbers
     * @return the inverse of a
     */
    @JvmStatic
    public fun inverse(sig: ByteArray, a: DoubleArray): DoubleArray =
        JavaAlgebras.inverse(sig, a)

    /**
     * The element exponential (dimensionless).
     * @param sig the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
     * @param a an element, 2^n numbers
     * @return the exponential
     */
    @JvmStatic
    public fun exp(sig: ByteArray, a: DoubleArray): DoubleArray =
        JavaAlgebras.exp(sig, a)

    /**
     * The principal element logarithm (dimensionless).
     * @param sig the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
     * @param a an element, 2^n numbers
     * @return the principal logarithm
     */
    @JvmStatic
    public fun ln(sig: ByteArray, a: DoubleArray): DoubleArray =
        JavaAlgebras.ln(sig, a)

    /**
     * The element sine (radians).
     * @param sig the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
     * @param a an element, 2^n numbers
     * @return the sine
     */
    @JvmStatic
    public fun sin(sig: ByteArray, a: DoubleArray): DoubleArray =
        JavaAlgebras.sin(sig, a)

    /**
     * The element cosine (radians).
     * @param sig the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
     * @param a an element, 2^n numbers
     * @return the cosine
     */
    @JvmStatic
    public fun cos(sig: ByteArray, a: DoubleArray): DoubleArray =
        JavaAlgebras.cos(sig, a)

    /**
     * The element hyperbolic sine (dimensionless).
     * @param sig the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
     * @param a an element, 2^n numbers
     * @return the hyperbolic sine
     */
    @JvmStatic
    public fun sinh(sig: ByteArray, a: DoubleArray): DoubleArray =
        JavaAlgebras.sinh(sig, a)

    /**
     * The element hyperbolic cosine (dimensionless).
     * @param sig the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
     * @param a an element, 2^n numbers
     * @return the hyperbolic cosine
     */
    @JvmStatic
    public fun cosh(sig: ByteArray, a: DoubleArray): DoubleArray =
        JavaAlgebras.cosh(sig, a)

    /**
     * The row-major left multiplication matrix, in the units of `a`.
     * @param sig the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
     * @param a an element, 2^n numbers
     * @return the matrix, row by row, 4^n numbers
     */
    @JvmStatic
    public fun leftMulMatrix(sig: ByteArray, a: DoubleArray): DoubleArray =
        JavaAlgebras.leftMulMatrix(sig, a)

    /**
     * The row-major right multiplication matrix, in the units of `a`.
     * @param sig the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
     * @param a an element, 2^n numbers
     * @return the matrix, row by row, 4^n numbers
     */
    @JvmStatic
    public fun rightMulMatrix(sig: ByteArray, a: DoubleArray): DoubleArray =
        JavaAlgebras.rightMulMatrix(sig, a)

    /**
     * The product `a b` (unitless) of two elements.
     * @param sig the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
     * @param a an element, 2^n numbers
     * @param b an element, 2^n numbers
     * @return the product a b
     */
    @JvmStatic
    public fun mul(sig: ByteArray, a: DoubleArray, b: DoubleArray): DoubleArray =
        JavaAlgebras.mul(sig, a, b)

    /**
     * The right quotient `a b^-1` (unitless).
     * @param sig the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
     * @param a an element, 2^n numbers
     * @param b an element, 2^n numbers
     * @return the right quotient a b^-1
     */
    @JvmStatic
    public fun divRight(sig: ByteArray, a: DoubleArray, b: DoubleArray): DoubleArray =
        JavaAlgebras.divRight(sig, a, b)

    /**
     * The left quotient `b^-1 a` (unitless).
     * @param sig the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
     * @param a an element, 2^n numbers
     * @param b an element, 2^n numbers
     * @return the left quotient b^-1 a
     */
    @JvmStatic
    public fun divLeft(sig: ByteArray, a: DoubleArray, b: DoubleArray): DoubleArray =
        JavaAlgebras.divLeft(sig, a, b)

    /**
     * The commutator `a b - b a` (unitless).
     * @param sig the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
     * @param a an element, 2^n numbers
     * @param b an element, 2^n numbers
     * @return the commutator a b - b a
     */
    @JvmStatic
    public fun commutator(sig: ByteArray, a: DoubleArray, b: DoubleArray): DoubleArray =
        JavaAlgebras.commutator(sig, a, b)

    /**
     * The associator `(a b) c - a (b c)` (unitless).
     * @param sig the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
     * @param a an element, 2^n numbers
     * @param b an element, 2^n numbers
     * @param c an element, 2^n numbers
     * @return the associator (a b) c - a (b c)
     */
    @JvmStatic
    public fun associator(sig: ByteArray, a: DoubleArray, b: DoubleArray, c: DoubleArray): DoubleArray =
        JavaAlgebras.associator(sig, a, b, c)

    /**
     * The left Moufang defect (unitless).
     * @param sig the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
     * @param x an element, 2^n numbers
     * @param y an element, 2^n numbers
     * @param z an element, 2^n numbers
     * @return the left Moufang defect
     */
    @JvmStatic
    public fun moufangLeft(sig: ByteArray, x: DoubleArray, y: DoubleArray, z: DoubleArray): DoubleArray =
        JavaAlgebras.moufangLeft(sig, x, y, z)

    /**
     * The right Moufang defect (unitless).
     * @param sig the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
     * @param x an element, 2^n numbers
     * @param y an element, 2^n numbers
     * @param z an element, 2^n numbers
     * @return the right Moufang defect
     */
    @JvmStatic
    public fun moufangRight(sig: ByteArray, x: DoubleArray, y: DoubleArray, z: DoubleArray): DoubleArray =
        JavaAlgebras.moufangRight(sig, x, y, z)

    /**
     * The middle Moufang defect (unitless).
     * @param sig the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
     * @param x an element, 2^n numbers
     * @param y an element, 2^n numbers
     * @param z an element, 2^n numbers
     * @return the middle Moufang defect
     */
    @JvmStatic
    public fun moufangMiddle(sig: ByteArray, x: DoubleArray, y: DoubleArray, z: DoubleArray): DoubleArray =
        JavaAlgebras.moufangMiddle(sig, x, y, z)

    /**
     * The real element power (dimensionless).
     * @param sig the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
     * @param a an element, 2^n numbers
     * @param p the real power
     * @return a to the real power p
     */
    @JvmStatic
    public fun powf(sig: ByteArray, a: DoubleArray, p: Double): DoubleArray =
        JavaAlgebras.powf(sig, a, p)

    /**
     * The dual sine: the value and its seeded derivative.
     * @param x the value and its seeded derivative, 2 numbers
     * @return the sine: the value and its derivative
     */
    @JvmStatic
    public fun dualSin(x: DoubleArray): DoubleArray =
        JavaAlgebras.dualSin(x)

    /**
     * The dual cosine: the value and its seeded derivative.
     * @param x the value and its seeded derivative, 2 numbers
     * @return the cosine: the value and its derivative
     */
    @JvmStatic
    public fun dualCos(x: DoubleArray): DoubleArray =
        JavaAlgebras.dualCos(x)

    /**
     * The dual tangent: the value and its seeded derivative.
     * @param x the value and its seeded derivative, 2 numbers
     * @return the tangent: the value and its derivative
     */
    @JvmStatic
    public fun dualTan(x: DoubleArray): DoubleArray =
        JavaAlgebras.dualTan(x)

    /**
     * The dual hyperbolic sine: the value and its seeded derivative.
     * @param x the value and its seeded derivative, 2 numbers
     * @return the hyperbolic sine: the value and its derivative
     */
    @JvmStatic
    public fun dualSinh(x: DoubleArray): DoubleArray =
        JavaAlgebras.dualSinh(x)

    /**
     * The dual hyperbolic cosine: the value and its seeded derivative.
     * @param x the value and its seeded derivative, 2 numbers
     * @return the hyperbolic cosine: the value and its derivative
     */
    @JvmStatic
    public fun dualCosh(x: DoubleArray): DoubleArray =
        JavaAlgebras.dualCosh(x)

    /**
     * The dual hyperbolic tangent: the value and its seeded derivative.
     * @param x the value and its seeded derivative, 2 numbers
     * @return the hyperbolic tangent: the value and its derivative
     */
    @JvmStatic
    public fun dualTanh(x: DoubleArray): DoubleArray =
        JavaAlgebras.dualTanh(x)

    /**
     * The dual arc tangent: the value and its seeded derivative.
     * @param x the value and its seeded derivative, 2 numbers
     * @return the arc tangent: the value and its derivative
     */
    @JvmStatic
    public fun dualAtan(x: DoubleArray): DoubleArray =
        JavaAlgebras.dualAtan(x)

    /**
     * The dual square root: the value and its seeded derivative.
     * @param x the value and its seeded derivative, 2 numbers
     * @return the square root: the value and its derivative
     */
    @JvmStatic
    public fun dualSqrt(x: DoubleArray): DoubleArray =
        JavaAlgebras.dualSqrt(x)

    /**
     * The dual arc sine: the value and its seeded derivative.
     * @param x the value and its seeded derivative, 2 numbers
     * @return the arc sine: the value and its derivative
     */
    @JvmStatic
    public fun dualAsin(x: DoubleArray): DoubleArray =
        JavaAlgebras.dualAsin(x)

    /**
     * The dual arc cosine: the value and its seeded derivative.
     * @param x the value and its seeded derivative, 2 numbers
     * @return the arc cosine: the value and its derivative
     */
    @JvmStatic
    public fun dualAcos(x: DoubleArray): DoubleArray =
        JavaAlgebras.dualAcos(x)

    /**
     * The dual inverse hyperbolic sine: the value and its seeded derivative.
     * @param x the value and its seeded derivative, 2 numbers
     * @return the inverse hyperbolic sine: the value and its derivative
     */
    @JvmStatic
    public fun dualAsinh(x: DoubleArray): DoubleArray =
        JavaAlgebras.dualAsinh(x)

    /**
     * The dual inverse hyperbolic cosine: the value and its seeded derivative.
     * @param x the value and its seeded derivative, 2 numbers
     * @return the inverse hyperbolic cosine: the value and its derivative
     */
    @JvmStatic
    public fun dualAcosh(x: DoubleArray): DoubleArray =
        JavaAlgebras.dualAcosh(x)

    /**
     * The dual inverse hyperbolic tangent: the value and its seeded derivative.
     * @param x the value and its seeded derivative, 2 numbers
     * @return the inverse hyperbolic tangent: the value and its derivative
     */
    @JvmStatic
    public fun dualAtanh(x: DoubleArray): DoubleArray =
        JavaAlgebras.dualAtanh(x)

    /**
     * The dual `exp(x) - 1`: the value and its seeded derivative.
     * @param x the value and its seeded derivative, 2 numbers
     * @return exp(x) - 1: the value and its derivative
     */
    @JvmStatic
    public fun dualExpM1(x: DoubleArray): DoubleArray =
        JavaAlgebras.dualExpM1(x)

    /**
     * The dual `ln(1 + x)`: the value and its seeded derivative.
     * @param x the value and its seeded derivative, 2 numbers
     * @return ln(1 + x): the value and its derivative
     */
    @JvmStatic
    public fun dualLn1p(x: DoubleArray): DoubleArray =
        JavaAlgebras.dualLn1p(x)

    /**
     * The dual power: the value and its seeded derivative.
     * @param x the value and its seeded derivative, 2 numbers
     * @param p the real power
     * @return x to the real power p: the value and its derivative
     */
    @JvmStatic
    public fun dualPowf(x: DoubleArray, p: Double): DoubleArray =
        JavaAlgebras.dualPowf(x, p)

    /**
     * The seven-dimensional cross product.
     * @param u 7 numbers
     * @param v 7 numbers
     * @return the cross product, 7 numbers
     */
    @JvmStatic
    public fun cross7(u: DoubleArray, v: DoubleArray): DoubleArray =
        JavaAlgebras.cross7(u, v)

    /**
     * The hyperbolic polar form `[rho, phi]` (unitless) of `z`.
     * @param z 2 numbers
     * @return the polar form [rho, phi]
     */
    @JvmStatic
    public fun splitPolar(z: DoubleArray): DoubleArray =
        JavaAlgebras.splitPolar(z)

    /**
     * The null-basis coordinates (unitless) of `z`.
     * @param z 2 numbers
     * @return the null-basis coordinates
     */
    @JvmStatic
    public fun toNullBasis(z: DoubleArray): DoubleArray =
        JavaAlgebras.toNullBasis(z)

    /**
     * The split-complex number (unitless) of null-basis coordinates `p`.
     * @param p 2 numbers
     * @return the split-complex number
     */
    @JvmStatic
    public fun fromNullBasis(p: DoubleArray): DoubleArray =
        JavaAlgebras.fromNullBasis(p)

    /**
     * The split-complex square root (unitless) of `z`.
     * @param z 2 numbers
     * @return the square root
     */
    @JvmStatic
    public fun splitSqrt(z: DoubleArray): DoubleArray =
        JavaAlgebras.splitSqrt(z)

    /**
     * The split-complex sine (radians) of `z`.
     * @param z 2 numbers
     * @return the sine
     */
    @JvmStatic
    public fun splitSin(z: DoubleArray): DoubleArray =
        JavaAlgebras.splitSin(z)

    /**
     * The split-complex cosine (radians) of `z`.
     * @param z 2 numbers
     * @return the cosine
     */
    @JvmStatic
    public fun splitCos(z: DoubleArray): DoubleArray =
        JavaAlgebras.splitCos(z)

    /**
     * The matrix entries (row-major, unitless) of the split quaternion `q`.
     * @param q 4 numbers
     * @return the 4 matrix entries, row by row
     */
    @JvmStatic
    public fun splitQuaternionToMatrix(q: DoubleArray): DoubleArray =
        JavaAlgebras.splitQuaternionToMatrix(q)

    /**
     * The split quaternion (unitless) of the matrix entries `m` (row-major).
     * @param m 4 numbers
     * @return the split quaternion, 4 numbers
     */
    @JvmStatic
    public fun splitQuaternionFromMatrix(m: DoubleArray): DoubleArray =
        JavaAlgebras.splitQuaternionFromMatrix(m)

    /**
     * The split-complex number (unitless) of the polar form `rho` and `phi`.
     * @param rho the radius
     * @param phi the hyperbolic angle
     * @return the split-complex number, 2 numbers
     */
    @JvmStatic
    public fun splitFromPolar(rho: Double, phi: Double): DoubleArray =
        JavaAlgebras.splitFromPolar(rho, phi)

    /**
     * Tests whether the element is a Hurwitz quaternion.
     * @param x the 4 doubled coordinates of the element (the value 1/2 is the number 1)
     * @return true when it is
     */
    @JvmStatic
    public fun isHurwitz(x: LongArray): Boolean =
        JavaAlgebras.isHurwitz(x)

    /**
     * Multiplies two Hurwitz quaternions.
     * @param a the first factor: the 4 doubled coordinates of the element (the value 1/2 is the number 1)
     * @param b the second factor: the 4 doubled coordinates of the element (the value 1/2 is the number 1)
     * @return the product, in the same form
     */
    @JvmStatic
    public fun hurwitzMul(a: LongArray, b: LongArray): LongArray =
        JavaAlgebras.hurwitzMul(a, b)

    /**
     * Gives the norm of a Hurwitz quaternion, as the library defines it for doubled coordinates.
     * @param a the 4 doubled coordinates of the element (the value 1/2 is the number 1)
     * @return the norm
     */
    @JvmStatic
    public fun hurwitzNorm(a: LongArray): Long =
        JavaAlgebras.hurwitzNorm(a)

    /**
     * Counts the Hurwitz quaternions of norm n.
     * @param n the norm, a whole number from 0
     * @return the number of elements
     */
    @JvmStatic
    public fun hurwitzCount(n: Long): Long =
        JavaAlgebras.hurwitzCount(n)

    /**
     * Lists the Hurwitz quaternions of norm n. The list is held in memory: the library bounds n.
     * @param n the norm, a whole number from 0
     * @return the elements, each in the same form
     */
    @JvmStatic
    public fun hurwitzForEach(n: Long): Array<LongArray> =
        JavaAlgebras.hurwitzForEach(n)

    /**
     * Gives a Hurwitz quaternion of norm 1 by its index.
     * @param index the index of the unit, from 0
     * @return the unit
     */
    @JvmStatic
    public fun hurwitzUnit(index: Int): LongArray =
        JavaAlgebras.hurwitzUnit(index)

    /**
     * Gives the Hurwitz quaternion nearest to a point.
     * @param p the point: 4 real coordinates (not doubled)
     * @return the nearest element
     */
    @JvmStatic
    public fun hurwitzNearest(p: DoubleArray): LongArray =
        JavaAlgebras.hurwitzNearest(p)

    /**
     * Gives the Hurwitz quaternion nearest to a point with exact rational coordinates, with no rounding.
     * @param num the 4 numerators
     * @param den the 4 denominators, each above 0
     * @return the nearest element
     */
    @JvmStatic
    public fun hurwitzNearestExact(num: LongArray, den: LongArray): LongArray =
        JavaAlgebras.hurwitzNearestExact(num, den)

    /**
     * Divides with remainder on the right: a = quotient b + remainder or a = b quotient + remainder as the library defines for the right side, with the remainder of smaller norm than b.
     * @param a the dividend: the 4 doubled coordinates of the element (the value 1/2 is the number 1)
     * @param b the divisor, not zero: the 4 doubled coordinates of the element (the value 1/2 is the number 1)
     * @return the quotient and the remainder
     */
    @JvmStatic
    public fun hurwitzDivRemRight(a: LongArray, b: LongArray): DivRem =
        JavaAlgebras.hurwitzDivRemRight(a, b).let { DivRem(it.quotient(), it.remainder()) }

    /**
     * Divides with remainder on the left: a = quotient b + remainder or a = b quotient + remainder as the library defines for the left side, with the remainder of smaller norm than b.
     * @param a the dividend: the 4 doubled coordinates of the element (the value 1/2 is the number 1)
     * @param b the divisor, not zero: the 4 doubled coordinates of the element (the value 1/2 is the number 1)
     * @return the quotient and the remainder
     */
    @JvmStatic
    public fun hurwitzDivRemLeft(a: LongArray, b: LongArray): DivRem =
        JavaAlgebras.hurwitzDivRemLeft(a, b).let { DivRem(it.quotient(), it.remainder()) }

    /**
     * Tests whether the element is a integral octonion.
     * @param order the order of the integral octonions (a whole number, checked by the library)
     * @param x the 8 doubled coordinates of the element (the value 1/2 is the number 1)
     * @return true when it is
     */
    @JvmStatic
    public fun isIntegralOctonion(order: Int, x: LongArray): Boolean =
        JavaAlgebras.isIntegralOctonion(order, x)

    /**
     * Multiplies two integral octonions.
     * @param order the order of the integral octonions (a whole number, checked by the library)
     * @param a the first factor: the 8 doubled coordinates of the element (the value 1/2 is the number 1)
     * @param b the second factor: the 8 doubled coordinates of the element (the value 1/2 is the number 1)
     * @return the product, in the same form
     */
    @JvmStatic
    public fun integralOctonionMul(order: Int, a: LongArray, b: LongArray): LongArray =
        JavaAlgebras.integralOctonionMul(order, a, b)

    /**
     * Gives the norm of a integral octonion, as the library defines it for doubled coordinates.
     * @param order the order of the integral octonions (a whole number, checked by the library)
     * @param a the 8 doubled coordinates of the element (the value 1/2 is the number 1)
     * @return the norm
     */
    @JvmStatic
    public fun octonionNorm(order: Int, a: LongArray): Long =
        JavaAlgebras.octonionNorm(order, a)

    /**
     * Counts the integral octonions of norm n.
     * @param n the norm, a whole number from 0
     * @return the number of elements
     */
    @JvmStatic
    public fun octonionCount(n: Long): Long =
        JavaAlgebras.octonionCount(n)

    /**
     * Lists the integral octonions of norm n. The list is held in memory: the library bounds n.
     * @param order the order of the integral octonions (a whole number, checked by the library)
     * @param n the norm, a whole number from 0
     * @return the elements, each in the same form
     */
    @JvmStatic
    public fun octonionForEach(order: Int, n: Long): Array<LongArray> =
        JavaAlgebras.octonionForEach(order, n)

    /**
     * Gives a integral octonion of norm 1 by its index.
     * @param order the order of the integral octonions (a whole number, checked by the library)
     * @param index the index of the unit, from 0
     * @return the unit
     */
    @JvmStatic
    public fun octonionUnit(order: Int, index: Int): LongArray =
        JavaAlgebras.octonionUnit(order, index)

    /**
     * Gives the integral octonion nearest to a point.
     * @param order the order of the integral octonions (a whole number, checked by the library)
     * @param p the point: 8 real coordinates (not doubled)
     * @return the nearest element
     */
    @JvmStatic
    public fun octonionNearest(order: Int, p: DoubleArray): LongArray =
        JavaAlgebras.octonionNearest(order, p)

    /**
     * Gives the integral octonion nearest to a point with exact rational coordinates, with no rounding.
     * @param order the order of the integral octonions (a whole number, checked by the library)
     * @param num the 8 numerators
     * @param den the 8 denominators, each above 0
     * @return the nearest element
     */
    @JvmStatic
    public fun octonionNearestExact(order: Int, num: LongArray, den: LongArray): LongArray =
        JavaAlgebras.octonionNearestExact(order, num, den)

    /**
     * Divides with remainder on the right: a = quotient b + remainder or a = b quotient + remainder as the library defines for the right side, with the remainder of smaller norm than b.
     * @param order the order of the integral octonions (a whole number, checked by the library)
     * @param a the dividend: the 8 doubled coordinates of the element (the value 1/2 is the number 1)
     * @param b the divisor, not zero: the 8 doubled coordinates of the element (the value 1/2 is the number 1)
     * @return the quotient and the remainder
     */
    @JvmStatic
    public fun octonionDivRemRight(order: Int, a: LongArray, b: LongArray): DivRem =
        JavaAlgebras.octonionDivRemRight(order, a, b).let { DivRem(it.quotient(), it.remainder()) }

    /**
     * Divides with remainder on the left: a = quotient b + remainder or a = b quotient + remainder as the library defines for the left side, with the remainder of smaller norm than b.
     * @param order the order of the integral octonions (a whole number, checked by the library)
     * @param a the dividend: the 8 doubled coordinates of the element (the value 1/2 is the number 1)
     * @param b the divisor, not zero: the 8 doubled coordinates of the element (the value 1/2 is the number 1)
     * @return the quotient and the remainder
     */
    @JvmStatic
    public fun octonionDivRemLeft(order: Int, a: LongArray, b: LongArray): DivRem =
        JavaAlgebras.octonionDivRemLeft(order, a, b).let { DivRem(it.quotient(), it.remainder()) }

    /**
     * Gives the size of the work array that the zero-divisor tests need.
     * @param levels the number of gamma values, at most 6
     * @return the number of entries
     */
    @JvmStatic
    public fun zeroDivisorWorkLen(levels: Int): Long =
        JavaAlgebras.zeroDivisorWorkLen(levels)

    /**
     * Tests whether the element is a zero divisor.
     * @param sig the gamma values of the algebra: at most 6 values, each -1, 0 or 1
     * @param side the side: "left" or "right"
     * @param v the element: 2^n numbers for n gamma values, whole numbers (doubled coordinates)
     * @return true when it is a zero divisor
     */
    @JvmStatic
    public fun isZeroDivisorIn(sig: ByteArray, side: String = "left", v: LongArray): Boolean =
        JavaAlgebras.isZeroDivisorIn(sig, side, v)

    /**
     * Tests whether the element is a zero divisor, with a float test that may not decide.
     * @param sig the gamma values of the algebra: at most 6 values, each -1, 0 or 1
     * @param side the side: "left" or "right"
     * @param v the element: 2^n numbers for n gamma values
     * @return true or false, or empty when the float test cannot decide
     */
    @JvmStatic
    public fun isZeroDivisorFloatIn(sig: ByteArray, side: String = "left", v: DoubleArray): Boolean? =
        JavaAlgebras.isZeroDivisorFloatIn(sig, side, v).orElse(null)

    /**
     * Gives a basis of the annihilator of the element.
     * @param sig the gamma values of the algebra: at most 6 values, each -1, 0 or 1
     * @param side the side: "left" or "right"
     * @param v the element: 2^n numbers for n gamma values, whole numbers (doubled coordinates)
     * @return the basis vectors of the annihilator, one per row
     */
    @JvmStatic
    public fun annihilatorIn(sig: ByteArray, side: String = "left", v: LongArray): Array<LongArray> =
        JavaAlgebras.annihilatorIn(sig, side, v)

    /**
     * Gives a basis of the annihilator of the element.
     * @param sig the gamma values of the algebra: at most 6 values, each -1, 0 or 1
     * @param side the side: "left" or "right"
     * @param v the element: 2^n numbers for n gamma values
     * @return the basis vectors of the annihilator, one per row
     */
    @JvmStatic
    public fun annihilatorFloatIn(sig: ByteArray, side: String = "left", v: DoubleArray): Array<DoubleArray> =
        JavaAlgebras.annihilatorFloatIn(sig, side, v)

    /**
     * Counts the two-term zero divisors of the Cayley-Dickson algebra of dimension 2^levels.
     * @param levels the number of doublings, at most 6
     * @return the number of elements and the number of planes, in this order
     */
    @JvmStatic
    public fun twoTermZeroDivisorCount(levels: Int): LongArray =
        JavaAlgebras.twoTermZeroDivisorCount(levels)

    /**
     * Lists the planes of the two-term zero divisors of the Cayley-Dickson algebra of dimension 2^levels.
     * @param levels the number of doublings, at most 6
     * @return the planes, each a pair of basis indices
     */
    @JvmStatic
    public fun twoTermZeroDivisorPlanes(levels: Int): Array<IntArray> =
        JavaAlgebras.twoTermZeroDivisorPlanes(levels)

    /**
     * Gives the four angles of the annihilators of two zero divisors of dimension 16.
     * @param v the first zero divisor: 16 numbers
     * @param u the second zero divisor: 16 numbers
     * @return the four angles, in radians
     */
    @JvmStatic
    public fun annihilatorAngles(v: DoubleArray, u: DoubleArray): DoubleArray =
        JavaAlgebras.annihilatorAngles(v, u)

    /**
     * Builds the zero divisor of dimension 16 from two octonions.
     * @param a the first octonion: 8 numbers
     * @param b the second octonion: 8 numbers
     * @return the zero divisor: 16 numbers
     */
    @JvmStatic
    public fun zeroDivisorFromOctonions(a: DoubleArray, b: DoubleArray): DoubleArray =
        JavaAlgebras.zeroDivisorFromOctonions(a, b)

    /**
     * Gives the derivation matrix of an octonion pair. The float form.
     * @param a the first octonion: 8 real numbers
     * @param b the second octonion: 8 real numbers
     * @return the matrix of 8 by 8, 64 numbers row by row
     */
    @JvmStatic
    public fun derivationMatrix(a: DoubleArray, b: DoubleArray): DoubleArray =
        JavaAlgebras.derivationMatrix(a, b)

    /**
     * Tests whether a matrix is a derivation of the octonions. The float form.
     * @param m the matrix of 8 by 8: 64 real numbers row by row
     * @return true when it is
     */
    @JvmStatic
    public fun isDerivation(m: DoubleArray): Boolean =
        JavaAlgebras.isDerivation(m)

    /**
     * Tests whether a matrix is a automorphism of the octonions. The float form.
     * @param m the matrix of 8 by 8: 64 real numbers row by row
     * @return true when it is
     */
    @JvmStatic
    public fun isAutomorphism(m: DoubleArray): Boolean =
        JavaAlgebras.isAutomorphism(m)

    /**
     * Gives the 14 derivation matrices that span the derivation algebra. The float form.
     * @return 14 matrices, each 64 numbers row by row
     */
    @JvmStatic
    public fun derivationBasis(): Array<DoubleArray> =
        JavaAlgebras.derivationBasis()

    /**
     * Gives the automorphism matrix of a triple of octonions. The float form.
     * @param u the triple: 24 real numbers
     * @return the matrix of 8 by 8, 64 numbers row by row
     */
    @JvmStatic
    public fun automorphismFromTriple(u: DoubleArray): DoubleArray =
        JavaAlgebras.automorphismFromTriple(u)

    /**
     * Gives the three triality matrices of a triple of octonions. The float form.
     * @param u the triple: 24 real numbers
     * @return 3 matrices, each 64 numbers row by row
     */
    @JvmStatic
    public fun trialityMatrices(u: DoubleArray): Array<DoubleArray> =
        JavaAlgebras.trialityMatrices(u)

    /**
     * Tests the triality identity for a triple and two octonions. The float form.
     * @param u the triple: 24 real numbers
     * @param x the first octonion: 8 real numbers
     * @param y the second octonion: 8 real numbers
     * @return true when the identity holds
     */
    @JvmStatic
    public fun trialityIdentityHolds(u: DoubleArray, x: DoubleArray, y: DoubleArray): Boolean =
        JavaAlgebras.trialityIdentityHolds(u, x, y)

    /**
     * Gives the derivation matrix of an octonion pair. The exact (whole numbers) form.
     * @param a the first octonion: 8 whole numbers
     * @param b the second octonion: 8 whole numbers
     * @return the matrix of 8 by 8, 64 numbers row by row
     */
    @JvmStatic
    public fun derivationMatrixI64(a: LongArray, b: LongArray): LongArray =
        JavaAlgebras.derivationMatrixI64(a, b)

    /**
     * Tests whether a matrix is a derivation of the octonions. The exact (whole numbers) form.
     * @param m the matrix of 8 by 8: 64 whole numbers row by row
     * @return true when it is
     */
    @JvmStatic
    public fun isDerivationI64(m: LongArray): Boolean =
        JavaAlgebras.isDerivationI64(m)

    /**
     * Tests whether a matrix is a automorphism of the octonions. The exact (whole numbers) form.
     * @param m the matrix of 8 by 8: 64 whole numbers row by row
     * @return true when it is
     */
    @JvmStatic
    public fun isAutomorphismI64(m: LongArray): Boolean =
        JavaAlgebras.isAutomorphismI64(m)

    /**
     * Gives the 14 derivation matrices that span the derivation algebra. The exact (whole numbers) form.
     * @return 14 matrices, each 64 numbers row by row
     */
    @JvmStatic
    public fun derivationBasisI64(): Array<LongArray> =
        JavaAlgebras.derivationBasisI64()

    /**
     * Gives the automorphism matrix of a triple of octonions. The exact (whole numbers) form.
     * @param u the triple: 24 whole numbers
     * @return the matrix of 8 by 8, 64 numbers row by row
     */
    @JvmStatic
    public fun automorphismFromTripleI64(u: LongArray): LongArray =
        JavaAlgebras.automorphismFromTripleI64(u)

    /**
     * Gives the three triality matrices of a triple of octonions. The exact (whole numbers) form.
     * @param u the triple: 24 whole numbers
     * @return 3 matrices, each 64 numbers row by row
     */
    @JvmStatic
    public fun trialityMatricesI64(u: LongArray): Array<LongArray> =
        JavaAlgebras.trialityMatricesI64(u)

    /**
     * Tests the triality identity for a triple and two octonions. The exact (whole numbers) form.
     * @param u the triple: 24 whole numbers
     * @param x the first octonion: 8 whole numbers
     * @param y the second octonion: 8 whole numbers
     * @return true when the identity holds
     */
    @JvmStatic
    public fun trialityIdentityHoldsI64(u: LongArray, x: LongArray, y: LongArray): Boolean =
        JavaAlgebras.trialityIdentityHoldsI64(u, x, y)

    /**
     * Gives how far a matrix is from a derivation of the octonions.
     * @param m the matrix of 8 by 8: 64 numbers row by row
     * @return the defect, 0 for an exact derivation
     */
    @JvmStatic
    public fun derivationDefect(m: DoubleArray): Double =
        JavaAlgebras.derivationDefect(m)

    /**
     * Gives how far a matrix is from a automorphism of the octonions.
     * @param m the matrix of 8 by 8: 64 numbers row by row
     * @return the defect, 0 for an exact automorphism
     */
    @JvmStatic
    public fun automorphismDefect(m: DoubleArray): Double =
        JavaAlgebras.automorphismDefect(m)

    /**
     * Gives the automorphism matrix of a triple of octonions that is near a valid triple.
     * @param u the triple: 24 numbers
     * @param tol the tolerance, above 0
     * @return the matrix of 8 by 8, 64 numbers row by row
     */
    @JvmStatic
    public fun automorphismFromTripleFloat(u: DoubleArray, tol: Double): DoubleArray =
        JavaAlgebras.automorphismFromTripleFloat(u, tol)

    /**
     * Gives the exponential of a derivation matrix.
     * @param d the derivation matrix of 8 by 8: 64 numbers row by row
     * @return the matrix and its defect
     */
    @JvmStatic
    public fun expDerivation(d: DoubleArray): ExpDerivation =
        JavaAlgebras.expDerivation(d).let { ExpDerivation(it.matrix(), it.defect()) }

    /**
     * Rotates a vector by a unit quaternion.
     * @param q the quaternion (w, x, y, z): 4 numbers
     * @param v the vector: 3 numbers
     * @return the rotated vector, 3 numbers
     */
    @JvmStatic
    public fun rotate(q: DoubleArray, v: DoubleArray): DoubleArray =
        JavaAlgebras.rotate(q, v)

    /**
     * Gives the rotation matrix of a quaternion.
     * @param q the quaternion (w, x, y, z): 4 numbers
     * @return the matrix of 3 by 3, 9 numbers row by row
     */
    @JvmStatic
    public fun rotationToMatrix(q: DoubleArray): DoubleArray =
        JavaAlgebras.rotationToMatrix(q)

    /**
     * Gives the unit quaternion of a rotation about an axis.
     * @param axis the axis: 3 numbers
     * @param angle the angle in radians
     * @return the quaternion (w, x, y, z), 4 numbers
     */
    @JvmStatic
    public fun fromAxisAngle(axis: DoubleArray, angle: Double): DoubleArray =
        JavaAlgebras.fromAxisAngle(axis, angle)

    /**
     * Gives the angle between two rotations.
     * @param a a quaternion (w, x, y, z): 4 numbers
     * @param b a quaternion (w, x, y, z): 4 numbers
     * @return the angle in radians
     */
    @JvmStatic
    public fun angleBetween(a: DoubleArray, b: DoubleArray): Double =
        JavaAlgebras.angleBetween(a, b)

    /**
     * Gives the spherical interpolation between two rotations.
     * @param a a quaternion (w, x, y, z): 4 numbers
     * @param b a quaternion (w, x, y, z): 4 numbers
     * @param t the parameter, 0 gives a and 1 gives b
     * @return the quaternion (w, x, y, z), 4 numbers
     */
    @JvmStatic
    public fun slerp(a: DoubleArray, b: DoubleArray, t: Double): DoubleArray =
        JavaAlgebras.slerp(a, b, t)

    /**
     * Rotates a vector by a quaternion with uncertainty.
     * @param q the quaternion (w, x, y, z): 4 numbers
     * @param cq the covariance of the quaternion, 9 numbers row by row
     * @param v the vector: 3 numbers
     * @param cv the covariance of the vector, 9 numbers row by row
     * @return the vector (3 numbers) and its covariance (9 numbers)
     */
    @JvmStatic
    public fun rotateU(q: DoubleArray, cq: DoubleArray, v: DoubleArray, cv: DoubleArray): Uncertain =
        JavaAlgebras.rotateU(q, cq, v, cv).let { Uncertain(it[0], it[1]) }

    /**
     * Composes two rotations with uncertainty.
     * @param a a quaternion (w, x, y, z): 4 numbers
     * @param ca the covariance of a, 9 numbers row by row
     * @param b a quaternion (w, x, y, z): 4 numbers
     * @param cb the covariance of b, 9 numbers row by row
     * @return the quaternion (4 numbers) and its covariance (9 numbers)
     */
    @JvmStatic
    public fun composeU(a: DoubleArray, ca: DoubleArray, b: DoubleArray, cb: DoubleArray): Uncertain =
        JavaAlgebras.composeU(a, ca, b, cb).let { Uncertain(it[0], it[1]) }

    /**
     * Inverts a rotation with uncertainty.
     * @param q the quaternion (w, x, y, z): 4 numbers
     * @param cq the covariance of the quaternion, 9 numbers row by row
     * @return the quaternion (4 numbers) and its covariance (9 numbers)
     */
    @JvmStatic
    public fun inverseRotationU(q: DoubleArray, cq: DoubleArray): Uncertain =
        JavaAlgebras.inverseRotationU(q, cq).let { Uncertain(it[0], it[1]) }

    /**
     * The product `a b` with uncertainty.
     * @param sig the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
     * @param a an element, 2^n numbers
     * @param covA the covariance of a, (2^n)^2 numbers
     * @param b an element, 2^n numbers
     * @param covB the covariance of b, (2^n)^2 numbers
     * @return the product (2^n numbers) and its covariance ((2^n)^2 numbers)
     */
    @JvmStatic
    public fun mulU(sig: ByteArray, a: DoubleArray, covA: DoubleArray, b: DoubleArray, covB: DoubleArray): Uncertain =
        JavaAlgebras.mulU(sig, a, covA, b, covB).let { Uncertain(it[0], it[1]) }

    /**
     * The product of two elements of the split octonions (fast form).
     * @param a an element: 8 numbers
     * @param b an element: 8 numbers
     * @return the product, 8 numbers
     */
    @JvmStatic
    public fun splitOctonionMul(a: DoubleArray, b: DoubleArray): DoubleArray =
        JavaAlgebras.splitOctonionMul(a, b)

    /**
     * Gives the exact associator `(a b) c - a (b c)`.
     * @param sig the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
     * @param a an element: 2^n fractions
     * @param b an element: 2^n fractions
     * @param c an element: 2^n fractions
     * @return 2^n fractions (unit: product of the three units)
     */
    @JvmStatic
    public fun associatorExact(sig: ByteArray, a: Array<Ratio>, b: Array<Ratio>, c: Array<Ratio>): Array<Ratio> =
        JavaAlgebras.associatorExact(sig, a, b, c)

    /**
     * Gives the exact inverse of `a`.
     * @param sig the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
     * @param a an element: 2^n fractions with a norm that is not 0
     * @return 2^n fractions (unit: inverse of the unit of `a`)
     */
    @JvmStatic
    public fun inverseExact(sig: ByteArray, a: Array<Ratio>): Array<Ratio> =
        JavaAlgebras.inverseExact(sig, a)

    /**
     * Gives the exact right quotient `a inverse(b)`.
     * @param sig the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
     * @param a the dividend: 2^n fractions
     * @param b the divisor: 2^n fractions with a norm that is not 0
     * @return 2^n fractions (unit: unit of `a` over unit of `b`)
     */
    @JvmStatic
    public fun divRightExact(sig: ByteArray, a: Array<Ratio>, b: Array<Ratio>): Array<Ratio> =
        JavaAlgebras.divRightExact(sig, a, b)

    /**
     * Gives the exact left quotient `inverse(b) a`.
     * @param sig the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
     * @param a the dividend: 2^n fractions
     * @param b the divisor: 2^n fractions with a norm that is not 0
     * @return 2^n fractions (unit: unit of `a` over unit of `b`)
     */
    @JvmStatic
    public fun divLeftExact(sig: ByteArray, a: Array<Ratio>, b: Array<Ratio>): Array<Ratio> =
        JavaAlgebras.divLeftExact(sig, a, b)

    /**
     * Gives the exact quartic of a sedenion; it is 0 for a zero divisor.
     * @param v the sedenion: 16 fractions
     * @return the quartic
     */
    @JvmStatic
    public fun zeroDivisorQuartic(v: Array<Ratio>): Ratio =
        JavaAlgebras.zeroDivisorQuartic(v)

    /**
     * Gives the exact determinant of the left multiplication matrix of a sedenion.
     * @param v the sedenion: 16 fractions
     * @return the determinant
     */
    @JvmStatic
    public fun leftDeterminant(v: Array<Ratio>): Ratio =
        JavaAlgebras.leftDeterminant(v)

    /**
     * Gives the right quotient `a inverse(b)` and its covariance.
     * @param sig the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
     * @param a the dividend: 2^n numbers
     * @param covA the covariance of `a`: 4^n numbers, row by row
     * @param b the divisor: 2^n numbers
     * @param covB the covariance of `b`: 4^n numbers, row by row
     * @return the quotient (2^n numbers) and its covariance (4^n numbers)
     */
    @JvmStatic
    public fun divRightU(sig: ByteArray, a: DoubleArray, covA: DoubleArray, b: DoubleArray, covB: DoubleArray): Uncertain =
        JavaAlgebras.divRightU(sig, a, covA, b, covB).let { Uncertain(it[0], it[1]) }

    /**
     * Gives the left quotient `inverse(b) a` and its covariance.
     * @param sig the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
     * @param a the dividend: 2^n numbers
     * @param covA the covariance of `a`: 4^n numbers, row by row
     * @param b the divisor: 2^n numbers
     * @param covB the covariance of `b`: 4^n numbers, row by row
     * @return the quotient (2^n numbers) and its covariance (4^n numbers)
     */
    @JvmStatic
    public fun divLeftU(sig: ByteArray, a: DoubleArray, covA: DoubleArray, b: DoubleArray, covB: DoubleArray): Uncertain =
        JavaAlgebras.divLeftU(sig, a, covA, b, covB).let { Uncertain(it[0], it[1]) }

    /**
     * Evaluates a postfix expression and gives the covariance of the result. A step is one
     * number: k &gt;= 0 is input k; -1 Mul, -2 Add, -3 Sub, -4 Neg, -5 Conj, -6 Inv.
     * @param sig the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
     * @param steps the steps
     * @param inputs the inputs, each 2^n numbers
     * @param covs the covariance of each input, each 4^n numbers, row by row
     * @return the value (2^n numbers) and its covariance (4^n numbers)
     */
    @JvmStatic
    public fun evaluateU(sig: ByteArray, steps: IntArray, inputs: Array<DoubleArray>, covs: Array<DoubleArray>): Uncertain =
        JavaAlgebras.evaluateU(sig, steps, inputs, covs).let { Uncertain(it[0], it[1]) }

    /**
     * The product of two elements with interval coefficients.
     * @param sig the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
     * @param a an element: 2^n intervals, each (lo, hi)
     * @param b an element: 2^n intervals, each (lo, hi)
     * @return the intervals of the product as 2 * 2^n numbers (lo, hi, lo, hi, ...)
     */
    @JvmStatic
    public fun intervalMul(sig: ByteArray, a: Array<DoubleArray>, b: Array<DoubleArray>): DoubleArray =
        JavaAlgebras.intervalMul(sig, a, b)

    /**
     * The norm of an element with interval coefficients.
     * @param sig the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
     * @param a an element: 2^n intervals, each (lo, hi)
     * @return the interval (lo, hi) of the norm
     */
    @JvmStatic
    public fun intervalNorm(sig: ByteArray, a: Array<DoubleArray>): DoubleArray =
        JavaAlgebras.intervalNorm(sig, a)

    /**
     * Divides two big fractions given as decimal text.
     * @param x the dividend, text "p/q" or "p"
     * @param y the divisor, text "p/q" or "p"
     * @return the quotient in lowest terms, text "p/q" or "p"
     */
    @JvmStatic
    public fun bigRatioQuotient(x: String, y: String): String =
        JavaAlgebras.bigRatioQuotient(x, y)

    /**
     * Gives the exact inverse of a fraction.
     * @param num the numerator
     * @param den the denominator
     * @return the numerator and the denominator of the inverse, in lowest terms
     */
    @JvmStatic
    public fun ratioInverse(num: BigInteger, den: BigInteger): Array<BigInteger> =
        JavaAlgebras.ratioInverse(num, den)

    /**
     * Gives the sign and index of a product of two basis elements of the octonions.
     * @param table 0 for the doubling table, 1 for the cycling table
     * @param i the first index, 0 to 7
     * @param j the second index, 0 to 7
     * @return the sign (-1 or 1) and the index of the product
     */
    @JvmStatic
    public fun tableProduct(table: Int, i: Long, j: Long): IntArray =
        JavaAlgebras.tableProduct(table, i, j)

    /**
     * Gives the work-buffer length required by [#mulLarge(byte[], double[], double[])] for dimension n (0 if invalid).
     * @param n the algebra dimension (a power of 2 from 2 to 4096)
     * @return the required work-buffer length, or 0 if n is not valid
     */
    @JvmStatic
    public fun largeWorkLen(n: Long): Long =
        JavaAlgebras.largeWorkLen(n)

    /**
     * Multiplies two large-dimension elements (`double`), using the fast method above dimension 4.
     * @param gammas 1 to 12 gamma values, each -1 or +1
     * @param a the first element (2^n numbers)
     * @param b the second element (2^n numbers)
     * @return the product element
     */
    @JvmStatic
    public fun mulLarge(gammas: ByteArray, a: DoubleArray, b: DoubleArray): DoubleArray =
        JavaAlgebras.mulLarge(gammas, a, b)

    /**
     * Multiplies two large-dimension elements (`float`), using the fast method above dimension 4.
     * @param gammas 1 to 12 gamma values, each -1 or +1
     * @param a the first element (2^n numbers)
     * @param b the second element (2^n numbers)
     * @return the product element
     */
    @JvmStatic
    public fun mulLarge(gammas: ByteArray, a: FloatArray, b: FloatArray): FloatArray =
        JavaAlgebras.mulLarge(gammas, a, b)

    /**
     * Multiplies two large-dimension elements (`double`) using the fast O(N log N) method.
     * @param gammas 1 to 12 gamma values, each -1 or +1
     * @param a the first element (2^n numbers)
     * @param b the second element (2^n numbers)
     * @return the product element
     */
    @JvmStatic
    public fun mulLargeFast(gammas: ByteArray, a: DoubleArray, b: DoubleArray): DoubleArray =
        JavaAlgebras.mulLargeFast(gammas, a, b)

    /**
     * Multiplies two large-dimension elements (`float`) using the fast O(N log N) method.
     * @param gammas 1 to 12 gamma values, each -1 or +1
     * @param a the first element (2^n numbers)
     * @param b the second element (2^n numbers)
     * @return the product element
     */
    @JvmStatic
    public fun mulLargeFast(gammas: ByteArray, a: FloatArray, b: FloatArray): FloatArray =
        JavaAlgebras.mulLargeFast(gammas, a, b)

    /**
     * Multiplies two large-dimension elements (`double`) using the direct O(N^2) method.
     * @param gammas 1 to 12 gamma values, each -1 or +1
     * @param a the first element (2^n numbers)
     * @param b the second element (2^n numbers)
     * @return the product element
     */
    @JvmStatic
    public fun mulLargeDirect(gammas: ByteArray, a: DoubleArray, b: DoubleArray): DoubleArray =
        JavaAlgebras.mulLargeDirect(gammas, a, b)

    /**
     * Multiplies two large-dimension elements (`float`) using the direct O(N^2) method.
     * @param gammas 1 to 12 gamma values, each -1 or +1
     * @param a the first element (2^n numbers)
     * @param b the second element (2^n numbers)
     * @return the product element
     */
    @JvmStatic
    public fun mulLargeDirect(gammas: ByteArray, a: FloatArray, b: FloatArray): FloatArray =
        JavaAlgebras.mulLargeDirect(gammas, a, b)

    /**
     * Gives the conjugate of a large-dimension element (`double`).
     * @param gammas 1 to 12 gamma values, each -1 or +1
     * @param a the element (2^n numbers)
     * @return the conjugate element
     */
    @JvmStatic
    public fun conjLarge(gammas: ByteArray, a: DoubleArray): DoubleArray =
        JavaAlgebras.conjLarge(gammas, a)

    /**
     * Gives the conjugate of a large-dimension element (`float`).
     * @param gammas 1 to 12 gamma values, each -1 or +1
     * @param a the element (2^n numbers)
     * @return the conjugate element
     */
    @JvmStatic
    public fun conjLarge(gammas: ByteArray, a: FloatArray): FloatArray =
        JavaAlgebras.conjLarge(gammas, a)

    /**
     * Gives the norm of a large-dimension element (`double`).
     * @param gammas 1 to 12 gamma values, each -1 or +1
     * @param a the element (2^n numbers)
     * @return the norm
     */
    @JvmStatic
    public fun normLarge(gammas: ByteArray, a: DoubleArray): Double =
        JavaAlgebras.normLarge(gammas, a)

    /**
     * Gives the norm of a large-dimension element (`float`).
     * @param gammas 1 to 12 gamma values, each -1 or +1
     * @param a the element (2^n numbers)
     * @return the norm
     */
    @JvmStatic
    public fun normLarge(gammas: ByteArray, a: FloatArray): Float =
        JavaAlgebras.normLarge(gammas, a)

    /**
     * Gives the scalar multiplication count of [#mulLargeFast(byte[], double[], double[])].
     * @param gammas 1 to 12 gamma values, each -1 or +1
     * @return the multiplication count
     */
    @JvmStatic
    public fun largeFastMultiplicationCount(gammas: ByteArray): Long =
        JavaAlgebras.largeFastMultiplicationCount(gammas)

    /**
     * Gives the scalar multiplication count of [#mulLarge(byte[], double[], double[])].
     * @param gammas 1 to 12 gamma values, each -1 or +1
     * @return the multiplication count
     */
    @JvmStatic
    public fun largeMultiplicationCount(gammas: ByteArray): Long =
        JavaAlgebras.largeMultiplicationCount(gammas)

    /**
     * Normalizes a fraction with signed 128-bit parts.
     * @param num the numerator
     * @param den the denominator
     * @return numerator and positive denominator in lowest terms
     */
    @JvmStatic
    public fun ratioNew(num: BigInteger, den: BigInteger): Array<BigInteger> =
        JavaAlgebras.ratioNew(num, den)

    /**
     * Normalizes an arbitrarily large fraction given as decimal text.
     * @param x text p/q or p
     * @return the fraction in lowest terms, as p/q
     */
    @JvmStatic
    public fun bigRatioNormalize(x: String): String =
        JavaAlgebras.bigRatioNormalize(x)

    /**
     * Gives the number of postfix steps for n factors.
     * @param n the positive factor count
     * @return 2n - 1
     */
    @JvmStatic
    public fun bracketingLength(n: Long): Long =
        JavaAlgebras.bracketingLength(n)

    /**
     * Counts all bracketings of n factors.
     * @param n the positive factor count
     * @return the unsigned 64-bit Catalan number, represented exactly
     */
    @JvmStatic
    public fun bracketingCount(n: Long): BigInteger =
        JavaAlgebras.bracketingCount(n)

    /**
     * Checks postfix steps and gives their maximum stack size.
     * A nonnegative code selects an input; -1 multiply, -2 add, -3 subtract,
     * -4 negate, -5 conjugate, -6 inverse.
     * @param steps the postfix codes
     * @param inputCount the number of available inputs
     * @return the stack size in elements
     */
    @JvmStatic
    public fun checkExpression(steps: IntArray, inputCount: Long): Long =
        JavaAlgebras.checkExpression(steps, inputCount)

    /**
     * Makes the left-associated product of n factors.
     * @param n the positive factor count
     * @return the postfix codes, with -1 for multiplication
     */
    @JvmStatic
    public fun leftBracketing(n: Long): IntArray =
        JavaAlgebras.leftBracketing(n)

    /**
     * Makes the right-associated product of n factors.
     * @param n the positive factor count
     * @return the postfix codes, with -1 for multiplication
     */
    @JvmStatic
    public fun rightBracketing(n: Long): IntArray =
        JavaAlgebras.rightBracketing(n)

    /**
     * Makes a balanced product of n factors.
     * @param n the positive factor count
     * @return the postfix codes, with -1 for multiplication
     */
    @JvmStatic
    public fun balancedBracketing(n: Long): IntArray =
        JavaAlgebras.balancedBracketing(n)

    /**
     * Replaces a bracketing by its successor, leaving the last one unchanged.
     * @param word the postfix codes, updated only after a successful call
     * @return true if a successor was written
     */
    @JvmStatic
    public fun nextBracketing(word: IntArray): Boolean =
        JavaAlgebras.nextBracketing(word)

    /**
     * Gives an interval enclosure of the inverse.
     * @param sig the gamma values, at most six values from -1, 0, 1
     * @param a the coefficient intervals, each a pair (lo, hi)
     * @return interleaved bounds (lo, hi) of every output coefficient
     */
    @JvmStatic
    public fun intervalInverse(sig: ByteArray, a: Array<DoubleArray>): DoubleArray =
        JavaAlgebras.intervalInverse(sig, a)

    /**
     * Conjugates an interval element.
     * @param sig the gamma values, at most six values from -1, 0, 1
     * @param a the coefficient intervals, each a pair (lo, hi)
     * @return interleaved bounds (lo, hi) of every output coefficient
     */
    @JvmStatic
    public fun conjInterval(sig: ByteArray, a: Array<DoubleArray>): DoubleArray =
        JavaAlgebras.conjInterval(sig, a)

    /**
     * Encloses the associator (ab)c - a(bc).
     * @param sig the gamma values, at most six values from -1, 0, 1
     * @param a the first element as coefficient pairs (lo, hi)
     * @param b the second element as coefficient pairs (lo, hi)
     * @param c the third element as coefficient pairs (lo, hi)
     * @return interleaved bounds (lo, hi) of every output coefficient
     */
    @JvmStatic
    public fun associatorInterval(sig: ByteArray, a: Array<DoubleArray>, b: Array<DoubleArray>, c: Array<DoubleArray>): DoubleArray =
        JavaAlgebras.associatorInterval(sig, a, b, c)

    /**
     * Evaluates postfix steps over interval elements.
     * @param sig the gamma values, at most six values from -1, 0, 1
     * @param steps the postfix codes described by [#checkExpression]
     * @param inputs the elements, each a list of coefficient pairs (lo, hi)
     * @return interleaved bounds (lo, hi) of every output coefficient
     */
    @JvmStatic
    public fun evaluateInterval(sig: ByteArray, steps: IntArray, inputs: Array<Array<DoubleArray>>): DoubleArray =
        JavaAlgebras.evaluateInterval(sig, steps, inputs)

    /**
     * Encloses the product under every bracketing.
     * @param sig the gamma values, at most six values from -1, 0, 1
     * @param factors the elements, each a list of coefficient pairs (lo, hi)
     * @return interleaved bounds (lo, hi) of every output coefficient
     */
    @JvmStatic
    public fun productAllOrdersInterval(sig: ByteArray, factors: Array<Array<DoubleArray>>): DoubleArray =
        JavaAlgebras.productAllOrdersInterval(sig, factors)

    /**
     * Multiplies two quaternions with the fast native product.
     * @param a the first quaternion (w, x, y, z)
     * @param b the second quaternion (w, x, y, z)
     * @return the four product coefficients
     */
    @JvmStatic
    public fun quaternionMul(a: DoubleArray, b: DoubleArray): DoubleArray =
        JavaAlgebras.quaternionMul(a, b)

    /**
     * Converts a rotation matrix to a quaternion.
     * @param matrix the nine entries, row by row
     * @return the quaternion (w, x, y, z)
     */
    @JvmStatic
    public fun rotationFromMatrix(matrix: DoubleArray): DoubleArray =
        JavaAlgebras.rotationFromMatrix(matrix)

    /**
     * Converts a quaternion to an axis and angle.
     * @param q the quaternion (w, x, y, z)
     * @return axis x, y, z followed by angle in radians
     */
    @JvmStatic
    public fun toAxisAngle(q: DoubleArray): DoubleArray =
        JavaAlgebras.toAxisAngle(q)

    /**
     * Converts a rotation vector to a quaternion.
     * @param vector the three components, with length equal to angle in radians
     * @return the quaternion (w, x, y, z)
     */
    @JvmStatic
    public fun fromRotationVector(vector: DoubleArray): DoubleArray =
        JavaAlgebras.fromRotationVector(vector)

    /**
     * Converts a quaternion to a rotation vector.
     * @param q the quaternion (w, x, y, z)
     * @return three components with length equal to angle in radians
     */
    @JvmStatic
    public fun toRotationVector(q: DoubleArray): DoubleArray =
        JavaAlgebras.toRotationVector(q)

    /**
     * Converts three Euler angles to a quaternion.
     * @param angles the three angles in radians
     * @param order 0 xyz, 1 xzy, 2 yxz, 3 yzx, 4 zxy, 5 zyx,
     *              6 xyx, 7 xzx, 8 yxy, 9 yzy, 10 zxz, 11 zyz
     * @return the quaternion (w, x, y, z)
     */
    @JvmStatic
    public fun fromEuler(angles: DoubleArray, order: Int): DoubleArray =
        JavaAlgebras.fromEuler(angles, order)

    /**
     * Converts a quaternion to Euler angles, retaining the gimbal-lock flag.
     * @param q the quaternion (w, x, y, z)
     * @param order the order code described by [#fromEuler]
     * @return the angles and the gimbal-lock flag
     */
    @JvmStatic
    public fun toEuler(q: DoubleArray, order: Int): EulerAngles =
        JavaAlgebras.toEuler(q, order).let { EulerAngles(it.angles(), it.gimbal()) }

    /**
     * Gives the weighted mean of rotations.
     * @param quaternions the rotations, each (w, x, y, z), at most 64
     * @param weights one weight per rotation
     * @return the mean quaternion (w, x, y, z)
     */
    @JvmStatic
    public fun meanRotation(quaternions: Array<DoubleArray>, weights: DoubleArray): DoubleArray =
        JavaAlgebras.meanRotation(quaternions, weights)
}
