# algebras

**Languages:** [Rust](https://github.com/ricemath/ricemath-algebras/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-algebras/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-algebras/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-algebras/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-algebras/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-algebras/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-algebras/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-algebras/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#ada) | [Kotlin](https://github.com/ricemath/ricemath-algebras/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-algebras/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-algebras/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-algebras/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-algebras/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-algebras/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-algebras/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-algebras/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-algebras/blob/main/vb/README.md)

This library does arithmetic with quaternions, octonions, sedenions and other numbers that have more than one part.

- A complex number has 2 parts, a quaternion has 4, an octonion has 8 and a sedenion has 16.
- You use such numbers to describe turns in space, motion in space-time and slopes of curves.
- A game maker uses quaternions to turn a 3D model without a flip.
- A physicist uses split-complex numbers to add speeds that are near the speed of light.
- A programmer uses dual numbers to get the exact slope of a formula.
- The library gives you the product, the inverse, the exponential and more for all these numbers.

The package `com.ricemath.algebras.kotlin` gives Kotlin programs the functions of the C library.
It is a thin layer over the Java classes of the package `com.ricemath.algebras`.
It does no calculation of its own. It adds named and default arguments, and results with field names.
It runs on the desktop and server JVM with Java 22 or later. It does not run on Android.

## Install

Install the Java package used by this Kotlin wrapper, version 0.1.2:

Maven:

```xml
<dependency>
  <groupId>com.ricemath</groupId>
  <artifactId>ricemath-algebras</artifactId>
  <version>0.1.2</version>
</dependency>
```

Gradle (Kotlin or Groovy):

```sh
implementation("com.ricemath:ricemath-algebras:0.1.2")
```

If the registry does not have this version, build it from the source folder with `javac` and `kotlinc`:

```sh
git clone https://github.com/ricemath/ricemath-algebras
cd ricemath-algebras
cargo build --release -p ricemath-algebras-capi
mkdir -p out/java out/kotlin
javac --release 22 -d out/java java/src/main/java/com/ricemath/algebras/*.java
kotlinc -jvm-target 22 -cp out/java -d out/kotlin \
  kotlin/src/main/kotlin/com/ricemath/algebras/kotlin/*.kt
```

Put `out/java` and `out/kotlin` on your class path, with the Kotlin standard library `kotlin-stdlib.jar`.
Run your program with `--enable-native-access=ALL-UNNAMED`.
Give the path of the C library with the system property `ricemath.algebras.lib`, for example
`-Dricemath.algebras.lib=$PWD/target/release/libricemath_algebras_capi.so`.
The Java package finds the C library in this order: the system property, the environment variable
`RICEMATH_ALGEBRAS_LIB`, and the system library path.
On Linux the file is `libricemath_algebras_capi.so`. On macOS it is `libricemath_algebras_capi.dylib`.
On Windows it is `ricemath_algebras_capi.dll`.

## Quick start

An algebra is chosen by its signature, a `ByteArray` of up to six values from -1, 0 and 1.
The signature `byteArrayOf(-1)` is the complex numbers. An empty array is the real numbers.
An element is a `DoubleArray` with the real part first.
This complete program multiplies two complex numbers and then shows an error.

```kotlin
import com.ricemath.algebras.AlgebrasException
import com.ricemath.algebras.kotlin.Algebras

fun main() {
    val complex = byteArrayOf(-1)
    val product = Algebras.mul(complex, doubleArrayOf(1.0, 2.0), doubleArrayOf(3.0, 4.0))
    println("(1 + 2i)(3 + 4i) = ${product.toList()}")
    try {
        Algebras.inverse(complex, doubleArrayOf(0.0, 0.0))
    } catch (e: AlgebrasException) {
        println("kind: ${e.kind()}")
        println("message: ${e.message}")
    }
}
```

```text
(1 + 2i)(3 + 4i) = [-5.0, 10.0]
kind: NO_VALUE
message: NO_VALUE: the element is 0
```

## Errors

A call that the library rejects throws `com.ricemath.algebras.AlgebrasException`. It is an unchecked exception.
The function `kind()` gives the `ErrorKind`:

- `INVALID_INPUT`: an input is wrong, for example a wrong length, NaN or infinity.
- `NO_VALUE`: the inputs are valid but the result does not exist, for example the inverse of zero.
- `NULL_POINTER`: an argument of the C library is null.
- `PANIC`: the library had an internal error.
- `UNKNOWN_ERROR`: an error kind that this version does not know.

The functions `argumentPosition()`, `field()` and `reason()` say which argument is at fault and why.
The functions `expected()`, `found()`, `index()`, `expectedValue()` and `foundValue()` give numbers when the library has them.
The process does not stop on an error.

## Euler rotations

`toEuler(q, order)` returns `EulerAngles`: `angles` holds three angles in radians and
`gimbal` is true at gimbal lock. The order codes match `fromEuler`: 0 through 5 are
XYZ, XZY, YXZ, YZX, ZXY and ZYX; 6 through 11 are XYX, XZX, YXY, YZY, ZXZ and ZYZ.
At gimbal lock the third angle is zero. The Kotlin replay tests check all twelve orders
against the rotation test data and check the gimbal flag.

## Results with a standard deviation

Some functions take a covariance matrix for each input and give back a value with its covariance matrix.
These are `mulU`, `divRightU`, `divLeftU`, `evaluateU`, `rotateU`, `composeU` and `inverseRotationU`.
Each gives an `Uncertain` with two fields:

- `value`: the parts of the result.
- `covariance`: the covariance matrix, row by row, with `value.size` squared numbers.

The standard deviation of part `i` is the square root of `covariance[i * value.size + i]`.
The other numbers of the matrix say how the errors of two parts move together.
The result has the same unit as the input. The covariance has the square of that unit.

```kotlin
val u = Algebras.mulU(complex, a, covA, b, covB)
val deviation = Math.sqrt(u.covariance[0 * u.value.size + 0])
```

## Functions

A signature is a `ByteArray` of up to six values from -1, 0 and 1.
Functions are members of the `object Algebras`. Names are in lowerCamelCase.
Numbers have no physical unit unless the text says so. An angle is in radians.
A dual number `[a, b]` stores a value and a slope.
An integral quaternion or octonion is a `LongArray` of doubled coordinates (4 or 8 numbers; the value 1/2 is the number 1).
A matrix of 8 by 8 is a `DoubleArray` or a `LongArray` of 64 numbers, row by row.
A side is the text `"left"` or `"right"`. It has the default `"left"`.
The functions that divide with remainder give a `DivRem`, `expDerivation` gives an `ExpDerivation`, and `basisProduct` gives a `BasisProduct`.
The table has one line for each function. A function with a `Float` form shares its line with the `Double` form.

PLACEHOLDER-TEXT

<!-- functions:begin (written by tools/gen_kotlin.py) -->

| Function | C function | Inputs | Result | Forms |
|---|---|---|---|---|
| `angleBetween` | `rm_algebras_angle_between` | a: a quaternion (w, x, y, z): 4 numbers; b: a quaternion (w, x, y, z): 4 numbers | the angle in radians | Double |
| `annihilatorAngles` | `rm_algebras_annihilator_angles` | v: the first zero divisor: 16 numbers; u: the second zero divisor: 16 numbers | the four angles, in radians | Double |
| `annihilatorFloatIn` | `rm_algebras_annihilator_float_in` | sig: the gamma values of the algebra: at most 6 values, each -1, 0 or 1; side: the side: "left" or "right"; v: the element: 2^n numbers for n gamma values | the basis vectors of the annihilator, one per row | Double |
| `annihilatorIn` | `rm_algebras_annihilator_in` | sig: the gamma values of the algebra: at most 6 values, each -1, 0 or 1; side: the side: "left" or "right"; v: the element: 2^n numbers for n gamma values, whole numbers (doubled coordinates) | the basis vectors of the annihilator, one per row | Double |
| `associator` | `rm_algebras_division_associator` | sig: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers); a: an element, 2^n numbers; b: an element, 2^n numbers; c: an element, 2^n numbers | the associator (a b) c - a (b c) | Double |
| `associatorExact` | `rm_algebras_associator_exact` | sig: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers); a: an element: 2^n fractions; b: an element: 2^n fractions; c: an element: 2^n fractions | 2^n fractions (unit: product of the three units) | Double |
| `associatorInterval` | `rm_algebras_associator_interval` | sig: the gamma values, at most six values from -1, 0, 1; a: the first element as coefficient pairs (lo, hi); b: the second element as coefficient pairs (lo, hi); c: the third element as coefficient pairs (lo, hi) | interleaved bounds (lo, hi) of every output coefficient | Double |
| `automorphismDefect` | `rm_algebras_automorphism_defect` | m: the matrix of 8 by 8: 64 numbers row by row | the defect, 0 for an exact automorphism | Double |
| `automorphismFromTriple` | `rm_algebras_automorphism_from_triple` | u: the triple: 24 real numbers | the matrix of 8 by 8, 64 numbers row by row | Double |
| `automorphismFromTripleFloat` | `rm_algebras_automorphism_from_triple_float` | u: the triple: 24 numbers; tol: the tolerance, above 0 | the matrix of 8 by 8, 64 numbers row by row | Double |
| `automorphismFromTripleI64` | `rm_algebras_automorphism_from_triple_i64` | u: the triple: 24 whole numbers | the matrix of 8 by 8, 64 numbers row by row | Double |
| `balancedBracketing` | `rm_algebras_balanced_bracketing` | n: the positive factor count | the postfix codes, with -1 for multiplication | Double |
| `basisProduct` | `rm_algebras_basis_product` | gammas: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers); i: the index of the first basis element; j: the index of the second basis element | the sign and the index of the product | Double |
| `bigRatioNormalize` | `rm_algebras_big_ratio_normalize` | x: text p/q or p | the fraction in lowest terms, as p/q | Double |
| `bigRatioQuotient` | `rm_algebras_big_ratio_quotient` | x: the dividend, text "p/q" or "p"; y: the divisor, text "p/q" or "p" | the quotient in lowest terms, text "p/q" or "p" | Double |
| `bracketingCount` | `rm_algebras_bracketing_count` | n: the positive factor count | the unsigned 64-bit Catalan number, represented exactly | Double |
| `bracketingLength` | `rm_algebras_bracketing_length` | n: the positive factor count | 2n - 1 | Double |
| `checkExpression` | `rm_algebras_check_expression` | steps: the postfix codes; inputCount: the number of available inputs | the stack size in elements | Double |
| `commutator` | `rm_algebras_division_commutator` | sig: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers); a: an element, 2^n numbers; b: an element, 2^n numbers | the commutator a b - b a | Double |
| `composeU` | `rm_algebras_compose_u` | a: a quaternion (w, x, y, z): 4 numbers; ca: the covariance of a, 9 numbers row by row; b: a quaternion (w, x, y, z): 4 numbers; cb: the covariance of b, 9 numbers row by row | the quaternion (4 numbers) and its covariance (9 numbers) | Double |
| `conj` | `rm_algebras_cd_conj` | sig: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers); a: an element, 2^n numbers | the conjugate of a | Double |
| `conjInterval` | `rm_algebras_conj_interval` | sig: the gamma values, at most six values from -1, 0, 1; a: the coefficient intervals, each a pair (lo, hi) | interleaved bounds (lo, hi) of every output coefficient | Double |
| `conjLarge` | `rm_algebras_conj_large` | gammas: 1 to 12 gamma values, each -1 or +1; a: the element (2^n numbers) | the conjugate element | Double, Float |
| `cos` | `rm_algebras_cos` | sig: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers); a: an element, 2^n numbers | the cosine | Double |
| `cosh` | `rm_algebras_cosh` | sig: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers); a: an element, 2^n numbers | the hyperbolic cosine | Double |
| `cross7` | `rm_algebras_cross7` | u: 7 numbers; v: 7 numbers | the cross product, 7 numbers | Double |
| `derivationBasis` | `rm_algebras_derivation_basis` |  | 14 matrices, each 64 numbers row by row | Double |
| `derivationBasisI64` | `rm_algebras_derivation_basis_i64` |  | 14 matrices, each 64 numbers row by row | Double |
| `derivationDefect` | `rm_algebras_derivation_defect` | m: the matrix of 8 by 8: 64 numbers row by row | the defect, 0 for an exact derivation | Double |
| `derivationMatrix` | `rm_algebras_derivation_matrix` | a: the first octonion: 8 real numbers; b: the second octonion: 8 real numbers | the matrix of 8 by 8, 64 numbers row by row | Double |
| `derivationMatrixI64` | `rm_algebras_derivation_matrix_i64` | a: the first octonion: 8 whole numbers; b: the second octonion: 8 whole numbers | the matrix of 8 by 8, 64 numbers row by row | Double |
| `divLeft` | `rm_algebras_division_div_left` | sig: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers); a: an element, 2^n numbers; b: an element, 2^n numbers | the left quotient b^-1 a | Double |
| `divLeftExact` | `rm_algebras_div_left_exact` | sig: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers); a: the dividend: 2^n fractions; b: the divisor: 2^n fractions with a norm that is not 0 | 2^n fractions (unit: unit of `a` over unit of `b`) | Double |
| `divLeftU` | `rm_algebras_div_left_u` | sig: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers); a: the dividend: 2^n numbers; covA: the covariance of `a`: 4^n numbers, row by row; b: the divisor: 2^n numbers; covB: the covariance of `b`: 4^n numbers, row by row | the quotient (2^n numbers) and its covariance (4^n numbers) | Double |
| `divRight` | `rm_algebras_division_div_right` | sig: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers); a: an element, 2^n numbers; b: an element, 2^n numbers | the right quotient a b^-1 | Double |
| `divRightExact` | `rm_algebras_div_right_exact` | sig: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers); a: the dividend: 2^n fractions; b: the divisor: 2^n fractions with a norm that is not 0 | 2^n fractions (unit: unit of `a` over unit of `b`) | Double |
| `divRightU` | `rm_algebras_div_right_u` | sig: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers); a: the dividend: 2^n numbers; covA: the covariance of `a`: 4^n numbers, row by row; b: the divisor: 2^n numbers; covB: the covariance of `b`: 4^n numbers, row by row | the quotient (2^n numbers) and its covariance (4^n numbers) | Double |
| `dualAcos` | `rm_algebras_dual_acos` | x: the value and its seeded derivative, 2 numbers | the arc cosine: the value and its derivative | Double |
| `dualAcosh` | `rm_algebras_dual_acosh` | x: the value and its seeded derivative, 2 numbers | the inverse hyperbolic cosine: the value and its derivative | Double |
| `dualAsin` | `rm_algebras_dual_asin` | x: the value and its seeded derivative, 2 numbers | the arc sine: the value and its derivative | Double |
| `dualAsinh` | `rm_algebras_dual_asinh` | x: the value and its seeded derivative, 2 numbers | the inverse hyperbolic sine: the value and its derivative | Double |
| `dualAtan` | `rm_algebras_dual_atan` | x: the value and its seeded derivative, 2 numbers | the arc tangent: the value and its derivative | Double |
| `dualAtanh` | `rm_algebras_dual_atanh` | x: the value and its seeded derivative, 2 numbers | the inverse hyperbolic tangent: the value and its derivative | Double |
| `dualCos` | `rm_algebras_dual_cos` | x: the value and its seeded derivative, 2 numbers | the cosine: the value and its derivative | Double |
| `dualCosh` | `rm_algebras_dual_cosh` | x: the value and its seeded derivative, 2 numbers | the hyperbolic cosine: the value and its derivative | Double |
| `dualExpM1` | `rm_algebras_dual_exp_m1` | x: the value and its seeded derivative, 2 numbers | exp(x) - 1: the value and its derivative | Double |
| `dualLn1p` | `rm_algebras_dual_ln_1p` | x: the value and its seeded derivative, 2 numbers | ln(1 + x): the value and its derivative | Double |
| `dualPowf` | `rm_algebras_dual_powf` | x: the value and its seeded derivative, 2 numbers; p: the real power | x to the real power p: the value and its derivative | Double |
| `dualSin` | `rm_algebras_dual_sin` | x: the value and its seeded derivative, 2 numbers | the sine: the value and its derivative | Double |
| `dualSinh` | `rm_algebras_dual_sinh` | x: the value and its seeded derivative, 2 numbers | the hyperbolic sine: the value and its derivative | Double |
| `dualSqrt` | `rm_algebras_dual_sqrt` | x: the value and its seeded derivative, 2 numbers | the square root: the value and its derivative | Double |
| `dualTan` | `rm_algebras_dual_tan` | x: the value and its seeded derivative, 2 numbers | the tangent: the value and its derivative | Double |
| `dualTanh` | `rm_algebras_dual_tanh` | x: the value and its seeded derivative, 2 numbers | the hyperbolic tangent: the value and its derivative | Double |
| `evaluateInterval` | `rm_algebras_evaluate_interval` | sig: the gamma values, at most six values from -1, 0, 1; steps: the postfix codes described by `#checkExpression`; inputs: the elements, each a list of coefficient pairs (lo, hi) | interleaved bounds (lo, hi) of every output coefficient | Double |
| `evaluateU` | `rm_algebras_evaluate_u` | sig: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers); steps: the steps; inputs: the inputs, each 2^n numbers; covs: the covariance of each input, each 4^n numbers, row by row | the value (2^n numbers) and its covariance (4^n numbers) | Double |
| `exp` | `rm_algebras_exp` | sig: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers); a: an element, 2^n numbers | the exponential | Double |
| `expDerivation` | `rm_algebras_exp_derivation` | d: the derivation matrix of 8 by 8: 64 numbers row by row | the matrix and its defect | Double |
| `fromAxisAngle` | `rm_algebras_from_axis_angle` | axis: the axis: 3 numbers; angle: the angle in radians | the quaternion (w, x, y, z), 4 numbers | Double |
| `fromEuler` | `rm_algebras_from_euler` | angles: the three angles in radians; order: 0 xyz, 1 xzy, 2 yxz, 3 yzx, 4 zxy, 5 zyx,              6 xyx, 7 xzx, 8 yxy, 9 yzy, 10 zxz, 11 zyz | the quaternion (w, x, y, z) | Double |
| `fromNullBasis` | `rm_algebras_from_null_basis` | p: 2 numbers | the split-complex number | Double |
| `fromRotationVector` | `rm_algebras_from_rotation_vector` | vector: the three components, with length equal to angle in radians | the quaternion (w, x, y, z) | Double |
| `hurwitzCount` | `rm_algebras_hurwitz_count` | n: the norm, a whole number from 0 | the number of elements | Double |
| `hurwitzDivRemLeft` | `rm_algebras_hurwitz_div_rem_left` | a: the dividend: the 4 doubled coordinates of the element (the value 1/2 is the number 1); b: the divisor, not zero: the 4 doubled coordinates of the element (the value 1/2 is the number 1) | the quotient and the remainder | Double |
| `hurwitzDivRemRight` | `rm_algebras_hurwitz_div_rem_right` | a: the dividend: the 4 doubled coordinates of the element (the value 1/2 is the number 1); b: the divisor, not zero: the 4 doubled coordinates of the element (the value 1/2 is the number 1) | the quotient and the remainder | Double |
| `hurwitzForEach` | `rm_algebras_hurwitz_for_each` | n: the norm, a whole number from 0 | the elements, each in the same form | Double |
| `hurwitzMul` | `rm_algebras_hurwitz_mul` | a: the first factor: the 4 doubled coordinates of the element (the value 1/2 is the number 1); b: the second factor: the 4 doubled coordinates of the element (the value 1/2 is the number 1) | the product, in the same form | Double |
| `hurwitzNearest` | `rm_algebras_hurwitz_nearest` | p: the point: 4 real coordinates (not doubled) | the nearest element | Double |
| `hurwitzNearestExact` | `rm_algebras_hurwitz_nearest_exact` | num: the 4 numerators; den: the 4 denominators, each above 0 | the nearest element | Double |
| `hurwitzNorm` | `rm_algebras_hurwitz_norm` | a: the 4 doubled coordinates of the element (the value 1/2 is the number 1) | the norm | Double |
| `hurwitzUnit` | `rm_algebras_hurwitz_unit` | index: the index of the unit, from 0 | the unit | Double |
| `integralOctonionMul` | `rm_algebras_integral_octonion_mul` | order: the order of the integral octonions (a whole number, checked by the library); a: the first factor: the 8 doubled coordinates of the element (the value 1/2 is the number 1); b: the second factor: the 8 doubled coordinates of the element (the value 1/2 is the number 1) | the product, in the same form | Double |
| `intervalInverse` | `rm_algebras_interval_inverse` | sig: the gamma values, at most six values from -1, 0, 1; a: the coefficient intervals, each a pair (lo, hi) | interleaved bounds (lo, hi) of every output coefficient | Double |
| `intervalMul` | `rm_algebras_interval_mul` | sig: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers); a: an element: 2^n intervals, each (lo, hi); b: an element: 2^n intervals, each (lo, hi) | the intervals of the product as 2 * 2^n numbers (lo, hi, lo, hi, ...) | Double |
| `intervalNorm` | `rm_algebras_interval_norm` | sig: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers); a: an element: 2^n intervals, each (lo, hi) | the interval (lo, hi) of the norm | Double |
| `inverse` | `rm_algebras_division_inverse` | sig: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers); a: an element, 2^n numbers | the inverse of a | Double |
| `inverseExact` | `rm_algebras_inverse_exact` | sig: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers); a: an element: 2^n fractions with a norm that is not 0 | 2^n fractions (unit: inverse of the unit of `a`) | Double |
| `inverseRotationU` | `rm_algebras_inverse_rotation_u` | q: the quaternion (w, x, y, z): 4 numbers; cq: the covariance of the quaternion, 9 numbers row by row | the quaternion (4 numbers) and its covariance (9 numbers) | Double |
| `isAlternative` | `rm_algebras_is_alternative` | sig: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers) | true when the algebra has the property | Double |
| `isAssociative` | `rm_algebras_is_associative` | sig: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers) | true when the algebra has the property | Double |
| `isAutomorphism` | `rm_algebras_is_automorphism` | m: the matrix of 8 by 8: 64 real numbers row by row | true when it is | Double |
| `isAutomorphismI64` | `rm_algebras_is_automorphism_i64` | m: the matrix of 8 by 8: 64 whole numbers row by row | true when it is | Double |
| `isCommutative` | `rm_algebras_is_commutative` | sig: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers) | true when the algebra has the property | Double |
| `isComposition` | `rm_algebras_is_composition` | sig: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers) | true when the algebra has the property | Double |
| `isDerivation` | `rm_algebras_is_derivation` | m: the matrix of 8 by 8: 64 real numbers row by row | true when it is | Double |
| `isDerivationI64` | `rm_algebras_is_derivation_i64` | m: the matrix of 8 by 8: 64 whole numbers row by row | true when it is | Double |
| `isFlexible` | `rm_algebras_is_flexible` | sig: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers) | true when the algebra has the property | Double |
| `isHurwitz` | `rm_algebras_is_hurwitz` | x: the 4 doubled coordinates of the element (the value 1/2 is the number 1) | true when it is | Double |
| `isIntegralOctonion` | `rm_algebras_is_integral_octonion` | order: the order of the integral octonions (a whole number, checked by the library); x: the 8 doubled coordinates of the element (the value 1/2 is the number 1) | true when it is | Double |
| `isZeroDivisorFloatIn` | `rm_algebras_is_zero_divisor_float_in` | sig: the gamma values of the algebra: at most 6 values, each -1, 0 or 1; side: the side: "left" or "right"; v: the element: 2^n numbers for n gamma values | true or false, or empty when the float test cannot decide | Double |
| `isZeroDivisorIn` | `rm_algebras_is_zero_divisor_in` | sig: the gamma values of the algebra: at most 6 values, each -1, 0 or 1; side: the side: "left" or "right"; v: the element: 2^n numbers for n gamma values, whole numbers (doubled coordinates) | true when it is a zero divisor | Double |
| `isZeroDivisorPair` | `rm_algebras_is_zero_divisor_pair` | sig: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers); a: the first element; b: the second element | true when the product of the pair is zero | Double |
| `largeFastMultiplicationCount` | `rm_algebras_large_fast_multiplication_count` | gammas: 1 to 12 gamma values, each -1 or +1 | the multiplication count | Double |
| `largeMultiplicationCount` | `rm_algebras_large_multiplication_count` | gammas: 1 to 12 gamma values, each -1 or +1 | the multiplication count | Double |
| `largeWorkLen` | `rm_algebras_large_work_len` | n: the algebra dimension (a power of 2 from 2 to 4096) | the required work-buffer length, or 0 if n is not valid | Double |
| `leftBracketing` | `rm_algebras_left_bracketing` | n: the positive factor count | the postfix codes, with -1 for multiplication | Double |
| `leftDeterminant` | `rm_algebras_left_determinant` | v: the sedenion: 16 fractions | the determinant | Double |
| `leftMulMatrix` | `rm_algebras_left_mul_matrix` | sig: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers); a: an element, 2^n numbers | the matrix, row by row, 4^n numbers | Double |
| `ln` | `rm_algebras_ln` | sig: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers); a: an element, 2^n numbers | the principal logarithm | Double |
| `meanRotation` | `rm_algebras_mean_rotation` | quaternions: the rotations, each (w, x, y, z), at most 64; weights: one weight per rotation | the mean quaternion (w, x, y, z) | Double |
| `moufangLeft` | `rm_algebras_division_moufang_left` | sig: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers); x: an element, 2^n numbers; y: an element, 2^n numbers; z: an element, 2^n numbers | the left Moufang defect | Double |
| `moufangMiddle` | `rm_algebras_division_moufang_middle` | sig: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers); x: an element, 2^n numbers; y: an element, 2^n numbers; z: an element, 2^n numbers | the middle Moufang defect | Double |
| `moufangRight` | `rm_algebras_division_moufang_right` | sig: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers); x: an element, 2^n numbers; y: an element, 2^n numbers; z: an element, 2^n numbers | the right Moufang defect | Double |
| `mul` | `rm_algebras_cd_mul` | sig: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers); a: an element, 2^n numbers; b: an element, 2^n numbers | the product a b | Double |
| `mulLarge` | `rm_algebras_mul_large` | gammas: 1 to 12 gamma values, each -1 or +1; a: the first element (2^n numbers); b: the second element (2^n numbers) | the product element | Double, Float |
| `mulLargeDirect` | `rm_algebras_mul_large_direct` | gammas: 1 to 12 gamma values, each -1 or +1; a: the first element (2^n numbers); b: the second element (2^n numbers) | the product element | Double, Float |
| `mulLargeFast` | `rm_algebras_mul_large_fast` | gammas: 1 to 12 gamma values, each -1 or +1; a: the first element (2^n numbers); b: the second element (2^n numbers) | the product element | Double, Float |
| `mulU` | `rm_algebras_mul_u` | sig: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers); a: an element, 2^n numbers; covA: the covariance of a, (2^n)^2 numbers; b: an element, 2^n numbers; covB: the covariance of b, (2^n)^2 numbers | the product (2^n numbers) and its covariance ((2^n)^2 numbers) | Double |
| `nextBracketing` | `rm_algebras_next_bracketing` | word: the postfix codes, updated only after a successful call | true if a successor was written | Double |
| `norm` | `rm_algebras_cd_norm` | sig: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers); a: an element | the norm (unitless) | Double |
| `normLarge` | `rm_algebras_norm_large` | gammas: 1 to 12 gamma values, each -1 or +1; a: the element (2^n numbers) | the norm | Double, Float |
| `octonionCount` | `rm_algebras_octonion_count` | n: the norm, a whole number from 0 | the number of elements | Double |
| `octonionDivRemLeft` | `rm_algebras_octonion_div_rem_left` | order: the order of the integral octonions (a whole number, checked by the library); a: the dividend: the 8 doubled coordinates of the element (the value 1/2 is the number 1); b: the divisor, not zero: the 8 doubled coordinates of the element (the value 1/2 is the number 1) | the quotient and the remainder | Double |
| `octonionDivRemRight` | `rm_algebras_octonion_div_rem_right` | order: the order of the integral octonions (a whole number, checked by the library); a: the dividend: the 8 doubled coordinates of the element (the value 1/2 is the number 1); b: the divisor, not zero: the 8 doubled coordinates of the element (the value 1/2 is the number 1) | the quotient and the remainder | Double |
| `octonionForEach` | `rm_algebras_octonion_for_each` | order: the order of the integral octonions (a whole number, checked by the library); n: the norm, a whole number from 0 | the elements, each in the same form | Double |
| `octonionNearest` | `rm_algebras_octonion_nearest` | order: the order of the integral octonions (a whole number, checked by the library); p: the point: 8 real coordinates (not doubled) | the nearest element | Double |
| `octonionNearestExact` | `rm_algebras_octonion_nearest_exact` | order: the order of the integral octonions (a whole number, checked by the library); num: the 8 numerators; den: the 8 denominators, each above 0 | the nearest element | Double |
| `octonionNorm` | `rm_algebras_octonion_norm` | order: the order of the integral octonions (a whole number, checked by the library); a: the 8 doubled coordinates of the element (the value 1/2 is the number 1) | the norm | Double |
| `octonionUnit` | `rm_algebras_octonion_unit` | order: the order of the integral octonions (a whole number, checked by the library); index: the index of the unit, from 0 | the unit | Double |
| `powf` | `rm_algebras_powf` | sig: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers); a: an element, 2^n numbers; p: the real power | a to the real power p | Double |
| `productAllOrdersInterval` | `rm_algebras_product_all_orders_interval` | sig: the gamma values, at most six values from -1, 0, 1; factors: the elements, each a list of coefficient pairs (lo, hi) | interleaved bounds (lo, hi) of every output coefficient | Double |
| `quaternionMul` | `rm_algebras_quaternion_mul` | a: the first quaternion (w, x, y, z); b: the second quaternion (w, x, y, z) | the four product coefficients | Double |
| `ratioInverse` | `rm_algebras_ratio_inverse` | num: the numerator; den: the denominator | the numerator and the denominator of the inverse, in lowest terms | Double |
| `ratioNew` | `rm_algebras_ratio_new` | num: the numerator; den: the denominator | numerator and positive denominator in lowest terms | Double |
| `rightBracketing` | `rm_algebras_right_bracketing` | n: the positive factor count | the postfix codes, with -1 for multiplication | Double |
| `rightMulMatrix` | `rm_algebras_right_mul_matrix` | sig: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers); a: an element, 2^n numbers | the matrix, row by row, 4^n numbers | Double |
| `rotate` | `rm_algebras_rotate` | q: the quaternion (w, x, y, z): 4 numbers; v: the vector: 3 numbers | the rotated vector, 3 numbers | Double |
| `rotateU` | `rm_algebras_rotate_u` | q: the quaternion (w, x, y, z): 4 numbers; cq: the covariance of the quaternion, 9 numbers row by row; v: the vector: 3 numbers; cv: the covariance of the vector, 9 numbers row by row | the vector (3 numbers) and its covariance (9 numbers) | Double |
| `rotationFromMatrix` | `rm_algebras_rotation_from_matrix` | matrix: the nine entries, row by row | the quaternion (w, x, y, z) | Double |
| `rotationToMatrix` | `rm_algebras_rotation_to_matrix` | q: the quaternion (w, x, y, z): 4 numbers | the matrix of 3 by 3, 9 numbers row by row | Double |
| `sin` | `rm_algebras_sin` | sig: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers); a: an element, 2^n numbers | the sine | Double |
| `sinh` | `rm_algebras_sinh` | sig: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers); a: an element, 2^n numbers | the hyperbolic sine | Double |
| `slerp` | `rm_algebras_slerp` | a: a quaternion (w, x, y, z): 4 numbers; b: a quaternion (w, x, y, z): 4 numbers; t: the parameter, 0 gives a and 1 gives b | the quaternion (w, x, y, z), 4 numbers | Double |
| `splitCos` | `rm_algebras_split_cos` | z: 2 numbers | the cosine | Double |
| `splitFromPolar` | `rm_algebras_split_from_polar` | rho: the radius; phi: the hyperbolic angle | the split-complex number, 2 numbers | Double |
| `splitOctonionMul` | `rm_algebras_split_octonion_mul` | a: an element: 8 numbers; b: an element: 8 numbers | the product, 8 numbers | Double |
| `splitPolar` | `rm_algebras_split_polar` | z: 2 numbers | the polar form [rho, phi] | Double |
| `splitQuaternionFromMatrix` | `rm_algebras_split_quaternion_from_matrix` | m: 4 numbers | the split quaternion, 4 numbers | Double |
| `splitQuaternionKind` | `rm_algebras_split_quaternion_kind` | q: the split quaternion, 4 numbers | the kind (unitless) | Double |
| `splitQuaternionToMatrix` | `rm_algebras_split_quaternion_to_matrix` | q: 4 numbers | the 4 matrix entries, row by row | Double |
| `splitSin` | `rm_algebras_split_sin` | z: 2 numbers | the sine | Double |
| `splitSqrt` | `rm_algebras_split_sqrt` | z: 2 numbers | the square root | Double |
| `tableProduct` | `rm_algebras_octonion_table_product` | table: 0 for the doubling table, 1 for the cycling table; i: the first index, 0 to 7; j: the second index, 0 to 7 | the sign (-1 or 1) and the index of the product | Double |
| `toAxisAngle` | `rm_algebras_to_axis_angle` | q: the quaternion (w, x, y, z) | axis x, y, z followed by angle in radians | Double |
| `toEuler` | `rm_algebras_to_euler` | q: the quaternion (w, x, y, z); order: the order code described by `#fromEuler` | the angles and the gimbal-lock flag | Double |
| `toNullBasis` | `rm_algebras_to_null_basis` | z: 2 numbers | the null-basis coordinates | Double |
| `toRotationVector` | `rm_algebras_to_rotation_vector` | q: the quaternion (w, x, y, z) | three components with length equal to angle in radians | Double |
| `trialityIdentityHolds` | `rm_algebras_triality_identity_holds` | u: the triple: 24 real numbers; x: the first octonion: 8 real numbers; y: the second octonion: 8 real numbers | true when the identity holds | Double |
| `trialityIdentityHoldsI64` | `rm_algebras_triality_identity_holds_i64` | u: the triple: 24 whole numbers; x: the first octonion: 8 whole numbers; y: the second octonion: 8 whole numbers | true when the identity holds | Double |
| `trialityMatrices` | `rm_algebras_triality_matrices` | u: the triple: 24 real numbers | 3 matrices, each 64 numbers row by row | Double |
| `trialityMatricesI64` | `rm_algebras_triality_matrices_i64` | u: the triple: 24 whole numbers | 3 matrices, each 64 numbers row by row | Double |
| `twoTermZeroDivisorCount` | `rm_algebras_two_term_zero_divisor_count` | levels: the number of doublings, at most 6 | the number of elements and the number of planes, in this order | Double |
| `twoTermZeroDivisorPlanes` | `rm_algebras_two_term_zero_divisor_planes` | levels: the number of doublings, at most 6 | the planes, each a pair of basis indices | Double |
| `twoTermZeroDivisors` | `rm_algebras_two_term_zero_divisors` | sig: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers) | the pairs, each an array of 6 numbers | Double |
| `version` | `rm_algebras_version` |  | the version text | Double |
| `zeroDivisorFromOctonions` | `rm_algebras_zero_divisor_from_octonions` | a: the first octonion: 8 numbers; b: the second octonion: 8 numbers | the zero divisor: 16 numbers | Double |
| `zeroDivisorQuartic` | `rm_algebras_zero_divisor_quartic` | v: the sedenion: 16 fractions | the quartic | Double |
| `zeroDivisorWorkLen` | `rm_algebras_zero_divisor_work_len` | levels: the number of gamma values, at most 6 | the number of entries | Double |

### Functions without a Kotlin function

These functions of the C library have no Kotlin function. Reason for each:

- `rm_algebras_error_kind`: The binding turns each status code into an ErrorKind.
- `rm_algebras_error_kind_name`: The binding turns each status code into an ErrorKind.
- `rm_algebras_cd_mul_f32`: the forms of this language come with its own task
- `rm_algebras_cd_conj_f32`: the forms of this language come with its own task
- `rm_algebras_cd_norm_f32`: the forms of this language come with its own task
- `rm_algebras_cd_norm_ratio`: the forms of this language come with its own task
- `rm_algebras_cd_norm_i64`: the forms of this language come with its own task
- `rm_algebras_division_inverse_f32`: the forms of this language come with its own task
- `rm_algebras_division_div_right_f32`: the forms of this language come with its own task
- `rm_algebras_division_div_left_f32`: the forms of this language come with its own task
- `rm_algebras_division_commutator_f32`: the forms of this language come with its own task
- `rm_algebras_division_associator_f32`: the forms of this language come with its own task
- `rm_algebras_division_moufang_left_f32`: the forms of this language come with its own task
- `rm_algebras_division_moufang_right_f32`: the forms of this language come with its own task
- `rm_algebras_division_moufang_middle_f32`: the forms of this language come with its own task
- `rm_algebras_dual_sin_f32`: the forms of this language come with its own task
- `rm_algebras_dual_cos_f32`: the forms of this language come with its own task
- `rm_algebras_dual_tan_f32`: the forms of this language come with its own task
- `rm_algebras_dual_sinh_f32`: the forms of this language come with its own task
- `rm_algebras_dual_cosh_f32`: the forms of this language come with its own task
- `rm_algebras_dual_tanh_f32`: the forms of this language come with its own task
- `rm_algebras_dual_atan_f32`: the forms of this language come with its own task
- `rm_algebras_dual_sqrt_f32`: the forms of this language come with its own task
- `rm_algebras_dual_powf_f32`: the forms of this language come with its own task
- `rm_algebras_dual_powf_ratio`: the forms of this language come with its own task
- `rm_algebras_dual_powf_i64`: the forms of this language come with its own task
- `rm_algebras_dual_asin_f32`: the forms of this language come with its own task
- `rm_algebras_dual_acos_f32`: the forms of this language come with its own task
- `rm_algebras_dual_asinh_f32`: the forms of this language come with its own task
- `rm_algebras_dual_acosh_f32`: the forms of this language come with its own task
- `rm_algebras_dual_atanh_f32`: the forms of this language come with its own task
- `rm_algebras_dual_exp_m1_f32`: the forms of this language come with its own task
- `rm_algebras_dual_ln_1p_f32`: the forms of this language come with its own task
- `rm_algebras_exp_f32`: the forms of this language come with its own task
- `rm_algebras_ln_f32`: the forms of this language come with its own task
- `rm_algebras_powf_f32`: the forms of this language come with its own task
- `rm_algebras_sin_f32`: the forms of this language come with its own task
- `rm_algebras_cos_f32`: the forms of this language come with its own task
- `rm_algebras_sinh_f32`: the forms of this language come with its own task
- `rm_algebras_cosh_f32`: the forms of this language come with its own task
- `rm_algebras_quaternion_mul_f32`: the forms of this language come with its own task
- `rm_algebras_octonion_mul_f32`: the forms of this language come with its own task
- `rm_algebras_split_octonion_mul_f32`: the forms of this language come with its own task
- `rm_algebras_norm_large_ratio`: the forms of this language come with its own task
- `rm_algebras_norm_large_i64`: the forms of this language come with its own task
- `rm_algebras_left_mul_matrix_f32`: the forms of this language come with its own task
- `rm_algebras_right_mul_matrix_f32`: the forms of this language come with its own task
- `rm_algebras_cross7_f32`: the forms of this language come with its own task
- `rm_algebras_is_zero_divisor_pair_f32`: the forms of this language come with its own task
- `rm_algebras_is_zero_divisor_pair_ratio`: the forms of this language come with its own task
- `rm_algebras_is_zero_divisor_pair_i64`: the forms of this language come with its own task
- `rm_algebras_derivation_matrix_f32`: the forms of this language come with its own task
- `rm_algebras_is_derivation_f32`: the forms of this language come with its own task
- `rm_algebras_derivation_defect_f32`: the forms of this language come with its own task
- `rm_algebras_is_automorphism_f32`: the forms of this language come with its own task
- `rm_algebras_automorphism_defect_f32`: the forms of this language come with its own task
- `rm_algebras_derivation_basis_f32`: the forms of this language come with its own task
- `rm_algebras_automorphism_from_triple_f32`: the forms of this language come with its own task
- `rm_algebras_automorphism_from_triple_float_f32`: the forms of this language come with its own task
- `rm_algebras_automorphism_from_triple_float_ratio`: the forms of this language come with its own task
- `rm_algebras_automorphism_from_triple_float_i64`: the forms of this language come with its own task
- `rm_algebras_triality_matrices_f32`: the forms of this language come with its own task
- `rm_algebras_triality_identity_holds_f32`: the forms of this language come with its own task
- `rm_algebras_rotate_f32`: the forms of this language come with its own task
- `rm_algebras_rotation_to_matrix_f32`: the forms of this language come with its own task
- `rm_algebras_rotation_from_matrix_f32`: the forms of this language come with its own task
- `rm_algebras_from_axis_angle_f32`: the forms of this language come with its own task
- `rm_algebras_from_axis_angle_ratio`: the forms of this language come with its own task
- `rm_algebras_from_axis_angle_i64`: the forms of this language come with its own task
- `rm_algebras_from_rotation_vector_f32`: the forms of this language come with its own task
- `rm_algebras_to_rotation_vector_f32`: the forms of this language come with its own task
- `rm_algebras_from_euler_f32`: the forms of this language come with its own task
- `rm_algebras_to_euler_f32`: the forms of this language come with its own task
- `rm_algebras_angle_between_f32`: the forms of this language come with its own task
- `rm_algebras_slerp_f32`: the forms of this language come with its own task
- `rm_algebras_slerp_ratio`: the forms of this language come with its own task
- `rm_algebras_slerp_i64`: the forms of this language come with its own task
- `rm_algebras_compose_u_f32`: the forms of this language come with its own task
- `rm_algebras_inverse_rotation_u_f32`: the forms of this language come with its own task
- `rm_algebras_split_polar_f32`: the forms of this language come with its own task
- `rm_algebras_split_from_polar_f32`: the forms of this language come with its own task
- `rm_algebras_split_from_polar_ratio`: the forms of this language come with its own task
- `rm_algebras_split_from_polar_i64`: the forms of this language come with its own task
- `rm_algebras_to_null_basis_f32`: the forms of this language come with its own task
- `rm_algebras_from_null_basis_f32`: the forms of this language come with its own task
- `rm_algebras_split_sqrt_f32`: the forms of this language come with its own task
- `rm_algebras_split_sin_f32`: the forms of this language come with its own task
- `rm_algebras_split_cos_f32`: the forms of this language come with its own task
- `rm_algebras_split_quaternion_to_matrix_f32`: the forms of this language come with its own task
- `rm_algebras_split_quaternion_from_matrix_f32`: the forms of this language come with its own task
- `rm_algebras_split_quaternion_kind_f32`: the forms of this language come with its own task
- `rm_algebras_annihilator_angles_f32`: the forms of this language come with its own task
- `rm_algebras_zero_divisor_from_octonions_f32`: the forms of this language come with its own task
- `rm_algebras_exact_mul`: The Java package has no method for this function.
- `rm_algebras_exact_conj`: The Java package has no method for this function.
- `rm_algebras_exact_norm`: The Java package has no method for this function.
- `rm_algebras_octonion_mul`: The Java package has no method for this function.

### angleBetween


### annihilatorAngles

**In plain words:** Gives the four angles of the annihilators of two zero divisors of dimension 16.

**Kotlin:** `annihilatorAngles(v: DoubleArray, u: DoubleArray): DoubleArray`

**Inputs:**
- `v`: the first zero divisor: 16 numbers
- `u`: the second zero divisor: 16 numbers

**Result:** The four angles, in radians.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.


### annihilatorFloatIn

**In plain words:** Gives a basis of the annihilator of the element.

**Kotlin:** `annihilatorFloatIn(sig: ByteArray, side: String, v: DoubleArray): Array<DoubleArray>`

**Inputs:**
- `sig`: the gamma values of the algebra: at most 6 values, each -1, 0 or 1
- `side`: the side: "left" or "right"
- `v`: the element: 2^n numbers for n gamma values

**Result:** The basis vectors of the annihilator, one per row.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.


### annihilatorIn

**In plain words:** Gives a basis of the annihilator of the element.

**Kotlin:** `annihilatorIn(sig: ByteArray, side: String, v: LongArray): Array<LongArray>`

**Inputs:**
- `sig`: the gamma values of the algebra: at most 6 values, each -1, 0 or 1
- `side`: the side: "left" or "right"
- `v`: the element: 2^n numbers for n gamma values, whole numbers (doubled coordinates)

**Result:** The basis vectors of the annihilator, one per row.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.


### associator

**In plain words:** Tells you how much the grouping of three elements changes their product. The answer is zero when grouping does not matter.

**Kotlin:** `associator(sig: ByteArray, a: DoubleArray, b: DoubleArray, c: DoubleArray): DoubleArray`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
- `a`: an element, 2^n numbers
- `b`: an element, 2^n numbers
- `c`: an element, 2^n numbers

**Result:** The associator (a b) c - a (b c).

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.


### associatorExact


### associatorInterval


### automorphismDefect

**In plain words:** Gives how far a matrix is from a automorphism of the octonions.

**Kotlin:** `automorphismDefect(m: DoubleArray): Double`

**Inputs:**
- `m`: the matrix of 8 by 8: 64 numbers row by row

**Result:** The defect, 0 for an exact automorphism.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.


### automorphismFromTriple

**In plain words:** Gives the automorphism matrix of a triple of octonions. The float form.

**Kotlin:** `automorphismFromTriple(u: DoubleArray): DoubleArray`

**Inputs:**
- `u`: the triple: 24 real numbers

**Result:** The matrix of 8 by 8, 64 numbers row by row.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.


### automorphismFromTripleFloat

**In plain words:** Gives the automorphism matrix of a triple of octonions that is near a valid triple.

**Kotlin:** `automorphismFromTripleFloat(u: DoubleArray, tol: Double): DoubleArray`

**Inputs:**
- `u`: the triple: 24 numbers
- `tol`: the tolerance, above 0

**Result:** The matrix of 8 by 8, 64 numbers row by row.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.


### automorphismFromTripleI64

**In plain words:** Gives the automorphism matrix of a triple of octonions. The exact (whole numbers) form.

**Kotlin:** `automorphismFromTripleI64(u: LongArray): LongArray`

**Inputs:**
- `u`: the triple: 24 whole numbers

**Result:** The matrix of 8 by 8, 64 numbers row by row.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.


### balancedBracketing


### basisProduct

**In plain words:** Tells you what you get when you multiply two basic building blocks of an algebra. You need it when you build your own products from the blocks.

**Kotlin:** `basisProduct(gammas: ByteArray, i: Long, j: Long): BasisProduct`

**Inputs:**
- `gammas`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
- `i`: the index of the first basis element
- `j`: the index of the second basis element

**Result:** The sign and the index of the product.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.


### bigRatioNormalize


### bigRatioQuotient


### bracketingCount


### bracketingLength


### checkExpression


### commutator

**In plain words:** Tells you how much the order of two elements changes their product. The answer is zero when order does not matter.

**Kotlin:** `commutator(sig: ByteArray, a: DoubleArray, b: DoubleArray): DoubleArray`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
- `a`: an element, 2^n numbers
- `b`: an element, 2^n numbers

**Result:** The commutator a b - b a.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.


### composeU


### conj

**In plain words:** Flips the sign of every part of an element except its real part. You need it to find the partner that gives the squared size of an element.

**Kotlin:** `conj(sig: ByteArray, a: DoubleArray): DoubleArray`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
- `a`: an element, 2^n numbers

**Result:** The conjugate of a.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.


### conjInterval


### conjLarge


### cos

**In plain words:** The element cosine (radians).

**Kotlin:** `cos(sig: ByteArray, a: DoubleArray): DoubleArray`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
- `a`: an element, 2^n numbers

**Result:** The cosine.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.


### cosh

**In plain words:** The element hyperbolic cosine (dimensionless).

**Kotlin:** `cosh(sig: ByteArray, a: DoubleArray): DoubleArray`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
- `a`: an element, 2^n numbers

**Result:** The hyperbolic cosine.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.


### cross7

**In plain words:** Gives a vector at a right angle to two vectors in seven dimensions. You need it for the 7D cross product of the octonions.

**Kotlin:** `cross7(u: DoubleArray, v: DoubleArray): DoubleArray`

**Inputs:**
- `u`: 7 numbers
- `v`: 7 numbers

**Result:** The cross product, 7 numbers.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.


### derivationBasis

**In plain words:** Gives the 14 derivation matrices that span the derivation algebra. The float form.

**Kotlin:** `derivationBasis(): Array<DoubleArray>`

**Result:** 14 matrices, each 64 numbers row by row.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.


### derivationBasisI64

**In plain words:** Gives the 14 derivation matrices that span the derivation algebra. The exact (whole numbers) form.

**Kotlin:** `derivationBasisI64(): Array<LongArray>`

**Result:** 14 matrices, each 64 numbers row by row.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.


### derivationDefect

**In plain words:** Gives how far a matrix is from a derivation of the octonions.

**Kotlin:** `derivationDefect(m: DoubleArray): Double`

**Inputs:**
- `m`: the matrix of 8 by 8: 64 numbers row by row

**Result:** The defect, 0 for an exact derivation.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.


### derivationMatrix

**In plain words:** Gives the derivation matrix of an octonion pair. The float form.

**Kotlin:** `derivationMatrix(a: DoubleArray, b: DoubleArray): DoubleArray`

**Inputs:**
- `a`: the first octonion: 8 real numbers
- `b`: the second octonion: 8 real numbers

**Result:** The matrix of 8 by 8, 64 numbers row by row.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.


### derivationMatrixI64

**In plain words:** Gives the derivation matrix of an octonion pair. The exact (whole numbers) form.

**Kotlin:** `derivationMatrixI64(a: LongArray, b: LongArray): LongArray`

**Inputs:**
- `a`: the first octonion: 8 whole numbers
- `b`: the second octonion: 8 whole numbers

**Result:** The matrix of 8 by 8, 64 numbers row by row.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.


### divLeft

**In plain words:** Divides `a` by `b` when `b` stands on the left. You need it to solve `b * x = a`.

**Kotlin:** `divLeft(sig: ByteArray, a: DoubleArray, b: DoubleArray): DoubleArray`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
- `a`: an element, 2^n numbers
- `b`: an element, 2^n numbers

**Result:** The left quotient b^-1 a.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.


### divLeftExact


### divLeftU


### divRight

**In plain words:** Divides `a` by `b` when `b` stands on the right. You need it to solve `x * b = a`.

**Kotlin:** `divRight(sig: ByteArray, a: DoubleArray, b: DoubleArray): DoubleArray`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
- `a`: an element, 2^n numbers
- `b`: an element, 2^n numbers

**Result:** The right quotient a b^-1.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.


### divRightExact


### divRightU


### dualAcos

**In plain words:** The dual arc cosine: the value and its seeded derivative.

**Kotlin:** `dualAcos(x: DoubleArray): DoubleArray`

**Inputs:**
- `x`: the value and its seeded derivative, 2 numbers

**Result:** The arc cosine: the value and its derivative.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.


### dualAcosh

**In plain words:** The dual inverse hyperbolic cosine: the value and its seeded derivative.

**Kotlin:** `dualAcosh(x: DoubleArray): DoubleArray`

**Inputs:**
- `x`: the value and its seeded derivative, 2 numbers

**Result:** The inverse hyperbolic cosine: the value and its derivative.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.


### dualAsin

**In plain words:** The dual arc sine: the value and its seeded derivative.

**Kotlin:** `dualAsin(x: DoubleArray): DoubleArray`

**Inputs:**
- `x`: the value and its seeded derivative, 2 numbers

**Result:** The arc sine: the value and its derivative.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.


### dualAsinh

**In plain words:** The dual inverse hyperbolic sine: the value and its seeded derivative.

**Kotlin:** `dualAsinh(x: DoubleArray): DoubleArray`

**Inputs:**
- `x`: the value and its seeded derivative, 2 numbers

**Result:** The inverse hyperbolic sine: the value and its derivative.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.


### dualAtan

**In plain words:** Gives the angle whose tangent is the number, and its slope.

**Kotlin:** `dualAtan(x: DoubleArray): DoubleArray`

**Inputs:**
- `x`: the value and its seeded derivative, 2 numbers

**Result:** The arc tangent: the value and its derivative.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.


### dualAtanh

**In plain words:** The dual inverse hyperbolic tangent: the value and its seeded derivative.

**Kotlin:** `dualAtanh(x: DoubleArray): DoubleArray`

**Inputs:**
- `x`: the value and its seeded derivative, 2 numbers

**Result:** The inverse hyperbolic tangent: the value and its derivative.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.


### dualCos

**In plain words:** Gives the cosine of a number and its slope.

**Kotlin:** `dualCos(x: DoubleArray): DoubleArray`

**Inputs:**
- `x`: the value and its seeded derivative, 2 numbers

**Result:** The cosine: the value and its derivative.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.


### dualCosh

**In plain words:** Gives the hyperbolic cosine of a number and its slope.

**Kotlin:** `dualCosh(x: DoubleArray): DoubleArray`

**Inputs:**
- `x`: the value and its seeded derivative, 2 numbers

**Result:** The hyperbolic cosine: the value and its derivative.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.


### dualExpM1

**In plain words:** The dual `exp(x) - 1`: the value and its seeded derivative.

**Kotlin:** `dualExpM1(x: DoubleArray): DoubleArray`

**Inputs:**
- `x`: the value and its seeded derivative, 2 numbers

**Result:** Exp(x) - 1: the value and its derivative.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.


### dualLn1p

**In plain words:** The dual `ln(1 + x)`: the value and its seeded derivative.

**Kotlin:** `dualLn1p(x: DoubleArray): DoubleArray`

**Inputs:**
- `x`: the value and its seeded derivative, 2 numbers

**Result:** Ln(1 + x): the value and its derivative.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.


### dualPowf

**In plain words:** Raises a positive number to a real power and gives its slope. Use it when the power is not a whole number.

**Kotlin:** `dualPowf(x: DoubleArray, p: Double): DoubleArray`

**Inputs:**
- `x`: the value and its seeded derivative, 2 numbers
- `p`: the real power

**Result:** X to the real power p: the value and its derivative.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.


### dualSin

**In plain words:** Gives the sine of a number and its slope. Use it when you need the sine and its derivative in one call.

**Kotlin:** `dualSin(x: DoubleArray): DoubleArray`

**Inputs:**
- `x`: the value and its seeded derivative, 2 numbers

**Result:** The sine: the value and its derivative.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.


### dualSinh

**In plain words:** Gives the hyperbolic sine of a number and its slope.

**Kotlin:** `dualSinh(x: DoubleArray): DoubleArray`

**Inputs:**
- `x`: the value and its seeded derivative, 2 numbers

**Result:** The hyperbolic sine: the value and its derivative.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.


### dualSqrt

**In plain words:** Gives the square root of a number and its slope. Use it for a positive value only.

**Kotlin:** `dualSqrt(x: DoubleArray): DoubleArray`

**Inputs:**
- `x`: the value and its seeded derivative, 2 numbers

**Result:** The square root: the value and its derivative.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.


### dualTan

**In plain words:** Gives the tangent of a number and its slope.

**Kotlin:** `dualTan(x: DoubleArray): DoubleArray`

**Inputs:**
- `x`: the value and its seeded derivative, 2 numbers

**Result:** The tangent: the value and its derivative.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.


### dualTanh

**In plain words:** Gives the hyperbolic tangent of a number and its slope.

**Kotlin:** `dualTanh(x: DoubleArray): DoubleArray`

**Inputs:**
- `x`: the value and its seeded derivative, 2 numbers

**Result:** The hyperbolic tangent: the value and its derivative.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.


### evaluateInterval


### evaluateU


### exp

**In plain words:** Gives `e` raised to an element. You need it to turn a small rotation or boost into a full one.

**Kotlin:** `exp(sig: ByteArray, a: DoubleArray): DoubleArray`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
- `a`: an element, 2^n numbers

**Result:** The exponential.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.


### expDerivation

**In plain words:** Gives the exponential of a derivation matrix.

**Kotlin:** `expDerivation(d: DoubleArray): ExpDerivation`

**Inputs:**
- `d`: the derivation matrix of 8 by 8: 64 numbers row by row

**Result:** The matrix and its defect.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.


### fromAxisAngle


### fromEuler


### fromNullBasis

**In plain words:** Turns the two light-like parts back into the usual two parts. It is the reverse of `to_null_basis`.

**Kotlin:** `fromNullBasis(p: DoubleArray): DoubleArray`

**Inputs:**
- `p`: 2 numbers

**Result:** The split-complex number.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.


### fromRotationVector


### hurwitzCount

**In plain words:** Counts the Hurwitz quaternions of norm n.

**Kotlin:** `hurwitzCount(n: Long): Long`

**Inputs:**
- `n`: the norm, a whole number from 0

**Result:** The number of elements.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.


### hurwitzDivRemLeft

**In plain words:** Divides with remainder on the left: a = quotient b + remainder or a = b quotient + remainder as the library defines for the left side, with the remainder of smaller norm than b.

**Kotlin:** `hurwitzDivRemLeft(a: LongArray, b: LongArray): DivRem`

**Inputs:**
- `a`: the dividend: the 4 doubled coordinates of the element (the value 1/2 is the number 1)
- `b`: the divisor, not zero: the 4 doubled coordinates of the element (the value 1/2 is the number 1)

**Result:** The quotient and the remainder.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.


### hurwitzDivRemRight

**In plain words:** Divides with remainder on the right: a = quotient b + remainder or a = b quotient + remainder as the library defines for the right side, with the remainder of smaller norm than b.

**Kotlin:** `hurwitzDivRemRight(a: LongArray, b: LongArray): DivRem`

**Inputs:**
- `a`: the dividend: the 4 doubled coordinates of the element (the value 1/2 is the number 1)
- `b`: the divisor, not zero: the 4 doubled coordinates of the element (the value 1/2 is the number 1)

**Result:** The quotient and the remainder.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.


### hurwitzForEach

**In plain words:** Lists the Hurwitz quaternions of norm n. The list is held in memory: the library bounds n.

**Kotlin:** `hurwitzForEach(n: Long): Array<LongArray>`

**Inputs:**
- `n`: the norm, a whole number from 0

**Result:** The elements, each in the same form.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.


### hurwitzMul

**In plain words:** Multiplies two Hurwitz quaternions.

**Kotlin:** `hurwitzMul(a: LongArray, b: LongArray): LongArray`

**Inputs:**
- `a`: the first factor: the 4 doubled coordinates of the element (the value 1/2 is the number 1)
- `b`: the second factor: the 4 doubled coordinates of the element (the value 1/2 is the number 1)

**Result:** The product, in the same form.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.


### hurwitzNearest

**In plain words:** Gives the Hurwitz quaternion nearest to a point.

**Kotlin:** `hurwitzNearest(p: DoubleArray): LongArray`

**Inputs:**
- `p`: the point: 4 real coordinates (not doubled)

**Result:** The nearest element.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.


### hurwitzNearestExact

**In plain words:** Gives the Hurwitz quaternion nearest to a point with exact rational coordinates, with no rounding.

**Kotlin:** `hurwitzNearestExact(num: LongArray, den: LongArray): LongArray`

**Inputs:**
- `num`: the 4 numerators
- `den`: the 4 denominators, each above 0

**Result:** The nearest element.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.


### hurwitzNorm

**In plain words:** Gives the norm of a Hurwitz quaternion, as the library defines it for doubled coordinates.

**Kotlin:** `hurwitzNorm(a: LongArray): Long`

**Inputs:**
- `a`: the 4 doubled coordinates of the element (the value 1/2 is the number 1)

**Result:** The norm.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.


### hurwitzUnit

**In plain words:** Gives a Hurwitz quaternion of norm 1 by its index.

**Kotlin:** `hurwitzUnit(index: Int): LongArray`

**Inputs:**
- `index`: the index of the unit, from 0

**Result:** The unit.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.


### integralOctonionMul

**In plain words:** Multiplies two integral octonions.

**Kotlin:** `integralOctonionMul(order: Int, a: LongArray, b: LongArray): LongArray`

**Inputs:**
- `order`: the order of the integral octonions (a whole number, checked by the library)
- `a`: the first factor: the 8 doubled coordinates of the element (the value 1/2 is the number 1)
- `b`: the second factor: the 8 doubled coordinates of the element (the value 1/2 is the number 1)

**Result:** The product, in the same form.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.


### intervalInverse


### intervalMul


### intervalNorm


### inverse

**In plain words:** Tells you the element that undoes `a`, the same as 1 divided by `a`. You need it to solve `a * x = 1`.

**Kotlin:** `inverse(sig: ByteArray, a: DoubleArray): DoubleArray`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
- `a`: an element, 2^n numbers

**Result:** The inverse of a.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.


### inverseExact


### inverseRotationU


### isAlternative

**In plain words:** Tells you if regrouping a product that repeats one element is safe in this algebra. The octonions pass; the sedenions do not.

**Kotlin:** `isAlternative(sig: ByteArray): Boolean`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)

**Result:** True when the algebra has the property.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.


### isAssociative

**In plain words:** Tells you if the grouping of a product never matters in this algebra. The quaternions pass; the octonions do not.

**Kotlin:** `isAssociative(sig: ByteArray): Boolean`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)

**Result:** True when the algebra has the property.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.


### isAutomorphism

**In plain words:** Tests whether a matrix is a automorphism of the octonions. The float form.

**Kotlin:** `isAutomorphism(m: DoubleArray): Boolean`

**Inputs:**
- `m`: the matrix of 8 by 8: 64 real numbers row by row

**Result:** True when it is.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.


### isAutomorphismI64

**In plain words:** Tests whether a matrix is a automorphism of the octonions. The exact (whole numbers) form.

**Kotlin:** `isAutomorphismI64(m: LongArray): Boolean`

**Inputs:**
- `m`: the matrix of 8 by 8: 64 whole numbers row by row

**Result:** True when it is.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.


### isCommutative

**In plain words:** Tells you if the order of a product never matters in this algebra. The real and complex numbers pass; the quaternions do not.

**Kotlin:** `isCommutative(sig: ByteArray): Boolean`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)

**Result:** True when the algebra has the property.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.


### isComposition

**In plain words:** Tells you if the size of a product always equals the product of the sizes in this algebra. You need it to know if the algebra keeps sizes under products.

**Kotlin:** `isComposition(sig: ByteArray): Boolean`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)

**Result:** True when the algebra has the property.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.


### isDerivation

**In plain words:** Tests whether a matrix is a derivation of the octonions. The float form.

**Kotlin:** `isDerivation(m: DoubleArray): Boolean`

**Inputs:**
- `m`: the matrix of 8 by 8: 64 real numbers row by row

**Result:** True when it is.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.


### isDerivationI64

**In plain words:** Tests whether a matrix is a derivation of the octonions. The exact (whole numbers) form.

**Kotlin:** `isDerivationI64(m: LongArray): Boolean`

**Inputs:**
- `m`: the matrix of 8 by 8: 64 whole numbers row by row

**Result:** True when it is.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.


### isFlexible

**In plain words:** Tells you if `(a*b)*a` equals `a*(b*a)` in this algebra.

**Kotlin:** `isFlexible(sig: ByteArray): Boolean`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)

**Result:** True when the algebra has the property.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.


### isHurwitz

**In plain words:** Tests whether the element is a Hurwitz quaternion.

**Kotlin:** `isHurwitz(x: LongArray): Boolean`

**Inputs:**
- `x`: the 4 doubled coordinates of the element (the value 1/2 is the number 1)

**Result:** True when it is.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.


### isIntegralOctonion

**In plain words:** Tests whether the element is a integral octonion.

**Kotlin:** `isIntegralOctonion(order: Int, x: LongArray): Boolean`

**Inputs:**
- `order`: the order of the integral octonions (a whole number, checked by the library)
- `x`: the 8 doubled coordinates of the element (the value 1/2 is the number 1)

**Result:** True when it is.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.


### isZeroDivisorFloatIn

**In plain words:** Tests whether the element is a zero divisor, with a float test that may not decide.

**Kotlin:** `isZeroDivisorFloatIn(sig: ByteArray, side: String, v: DoubleArray): Boolean?`

**Inputs:**
- `sig`: the gamma values of the algebra: at most 6 values, each -1, 0 or 1
- `side`: the side: "left" or "right"
- `v`: the element: 2^n numbers for n gamma values

**Result:** True or false, or empty when the float test cannot decide.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.


### isZeroDivisorIn

**In plain words:** Tests whether the element is a zero divisor.

**Kotlin:** `isZeroDivisorIn(sig: ByteArray, side: String, v: LongArray): Boolean`

**Inputs:**
- `sig`: the gamma values of the algebra: at most 6 values, each -1, 0 or 1
- `side`: the side: "left" or "right"
- `v`: the element: 2^n numbers for n gamma values, whole numbers (doubled coordinates)

**Result:** True when it is a zero divisor.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.


### isZeroDivisorPair

**In plain words:** Tests whether an ordered pair of nonzero elements is a zero-divisor pair, exactly.

**Kotlin:** `isZeroDivisorPair(sig: ByteArray, a: DoubleArray, b: DoubleArray): Boolean`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
- `a`: the first element
- `b`: the second element

**Result:** True when the product of the pair is zero.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.


### largeFastMultiplicationCount


### largeMultiplicationCount


### largeWorkLen


### leftBracketing


### leftDeterminant


### leftMulMatrix

**In plain words:** Gives the matrix that multiplies by `a` on the left. You need it to run a product as a matrix by vector product.

**Kotlin:** `leftMulMatrix(sig: ByteArray, a: DoubleArray): DoubleArray`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
- `a`: an element, 2^n numbers

**Result:** The matrix, row by row, 4^n numbers.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.


### ln

**In plain words:** Gives the natural logarithm of an element, the opposite of `exp`. You need it to find the rotation or boost that leads to an element.

**Kotlin:** `ln(sig: ByteArray, a: DoubleArray): DoubleArray`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
- `a`: an element, 2^n numbers

**Result:** The principal logarithm.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.


### meanRotation


### moufangLeft

**In plain words:** The left Moufang defect (unitless).

**Kotlin:** `moufangLeft(sig: ByteArray, x: DoubleArray, y: DoubleArray, z: DoubleArray): DoubleArray`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
- `x`: an element, 2^n numbers
- `y`: an element, 2^n numbers
- `z`: an element, 2^n numbers

**Result:** The left Moufang defect.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.


### moufangMiddle

**In plain words:** The middle Moufang defect (unitless).

**Kotlin:** `moufangMiddle(sig: ByteArray, x: DoubleArray, y: DoubleArray, z: DoubleArray): DoubleArray`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
- `x`: an element, 2^n numbers
- `y`: an element, 2^n numbers
- `z`: an element, 2^n numbers

**Result:** The middle Moufang defect.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.


### moufangRight

**In plain words:** The right Moufang defect (unitless).

**Kotlin:** `moufangRight(sig: ByteArray, x: DoubleArray, y: DoubleArray, z: DoubleArray): DoubleArray`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
- `x`: an element, 2^n numbers
- `y`: an element, 2^n numbers
- `z`: an element, 2^n numbers

**Result:** The right Moufang defect.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.


### mul

**In plain words:** Multiplies two elements of the same algebra. You need it to combine two rotations, two split numbers or any two elements.

**Kotlin:** `mul(sig: ByteArray, a: DoubleArray, b: DoubleArray): DoubleArray`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
- `a`: an element, 2^n numbers
- `b`: an element, 2^n numbers

**Result:** The product a b.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.


### mulLarge


### mulLargeDirect


### mulLargeFast


### mulU


### nextBracketing


### norm

**In plain words:** Tells you the squared size of an element. It is the number that you divide by when you invert an element.

**Kotlin:** `norm(sig: ByteArray, a: DoubleArray): Double`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
- `a`: an element

**Result:** The norm (unitless).

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.


### normLarge


### octonionCount

**In plain words:** Counts the integral octonions of norm n.

**Kotlin:** `octonionCount(n: Long): Long`

**Inputs:**
- `n`: the norm, a whole number from 0

**Result:** The number of elements.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.


### octonionDivRemLeft

**In plain words:** Divides with remainder on the left: a = quotient b + remainder or a = b quotient + remainder as the library defines for the left side, with the remainder of smaller norm than b.

**Kotlin:** `octonionDivRemLeft(order: Int, a: LongArray, b: LongArray): DivRem`

**Inputs:**
- `order`: the order of the integral octonions (a whole number, checked by the library)
- `a`: the dividend: the 8 doubled coordinates of the element (the value 1/2 is the number 1)
- `b`: the divisor, not zero: the 8 doubled coordinates of the element (the value 1/2 is the number 1)

**Result:** The quotient and the remainder.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.


### octonionDivRemRight

**In plain words:** Divides with remainder on the right: a = quotient b + remainder or a = b quotient + remainder as the library defines for the right side, with the remainder of smaller norm than b.

**Kotlin:** `octonionDivRemRight(order: Int, a: LongArray, b: LongArray): DivRem`

**Inputs:**
- `order`: the order of the integral octonions (a whole number, checked by the library)
- `a`: the dividend: the 8 doubled coordinates of the element (the value 1/2 is the number 1)
- `b`: the divisor, not zero: the 8 doubled coordinates of the element (the value 1/2 is the number 1)

**Result:** The quotient and the remainder.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.


### octonionForEach

**In plain words:** Lists the integral octonions of norm n. The list is held in memory: the library bounds n.

**Kotlin:** `octonionForEach(order: Int, n: Long): Array<LongArray>`

**Inputs:**
- `order`: the order of the integral octonions (a whole number, checked by the library)
- `n`: the norm, a whole number from 0

**Result:** The elements, each in the same form.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.


### octonionNearest

**In plain words:** Gives the integral octonion nearest to a point.

**Kotlin:** `octonionNearest(order: Int, p: DoubleArray): LongArray`

**Inputs:**
- `order`: the order of the integral octonions (a whole number, checked by the library)
- `p`: the point: 8 real coordinates (not doubled)

**Result:** The nearest element.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.


### octonionNearestExact

**In plain words:** Gives the integral octonion nearest to a point with exact rational coordinates, with no rounding.

**Kotlin:** `octonionNearestExact(order: Int, num: LongArray, den: LongArray): LongArray`

**Inputs:**
- `order`: the order of the integral octonions (a whole number, checked by the library)
- `num`: the 8 numerators
- `den`: the 8 denominators, each above 0

**Result:** The nearest element.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.


### octonionNorm

**In plain words:** Gives the norm of a integral octonion, as the library defines it for doubled coordinates.

**Kotlin:** `octonionNorm(order: Int, a: LongArray): Long`

**Inputs:**
- `order`: the order of the integral octonions (a whole number, checked by the library)
- `a`: the 8 doubled coordinates of the element (the value 1/2 is the number 1)

**Result:** The norm.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.


### octonionUnit

**In plain words:** Gives a integral octonion of norm 1 by its index.

**Kotlin:** `octonionUnit(order: Int, index: Int): LongArray`

**Inputs:**
- `order`: the order of the integral octonions (a whole number, checked by the library)
- `index`: the index of the unit, from 0

**Result:** The unit.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.


### powf

**In plain words:** Raises an element to a real power, such as 0.5 for a square root. You need it for smooth steps between two rotations.

**Kotlin:** `powf(sig: ByteArray, a: DoubleArray, p: Double): DoubleArray`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
- `a`: an element, 2^n numbers
- `p`: the real power

**Result:** A to the real power p.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.


### productAllOrdersInterval


### quaternionMul


### ratioInverse


### ratioNew


### rightBracketing


### rightMulMatrix

**In plain words:** Gives the matrix that multiplies by `a` on the right.

**Kotlin:** `rightMulMatrix(sig: ByteArray, a: DoubleArray): DoubleArray`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
- `a`: an element, 2^n numbers

**Result:** The matrix, row by row, 4^n numbers.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.


### rotate


### rotateU


### rotationFromMatrix


### rotationToMatrix


### sin

**In plain words:** The element sine (radians).

**Kotlin:** `sin(sig: ByteArray, a: DoubleArray): DoubleArray`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
- `a`: an element, 2^n numbers

**Result:** The sine.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.


### sinh

**In plain words:** The element hyperbolic sine (dimensionless).

**Kotlin:** `sinh(sig: ByteArray, a: DoubleArray): DoubleArray`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
- `a`: an element, 2^n numbers

**Result:** The hyperbolic sine.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.


### slerp


### splitCos

**In plain words:** The split-complex cosine (radians) of `z`.

**Kotlin:** `splitCos(z: DoubleArray): DoubleArray`

**Inputs:**
- `z`: 2 numbers

**Result:** The cosine.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.


### splitFromPolar

**In plain words:** Builds a split-complex number from a radius and a rapidity. It is the reverse of `split_polar`.

**Kotlin:** `splitFromPolar(rho: Double, phi: Double): DoubleArray`

**Inputs:**
- `rho`: the radius
- `phi`: the hyperbolic angle

**Result:** The split-complex number, 2 numbers.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.


### splitOctonionMul


### splitPolar

**In plain words:** Turns a split-complex number into a radius and a boost size (rapidity). You need it to read how far and how fast something moves.

**Kotlin:** `splitPolar(z: DoubleArray): DoubleArray`

**Inputs:**
- `z`: 2 numbers

**Result:** The polar form [rho, phi].

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.


### splitQuaternionFromMatrix

**In plain words:** Reads a 2 by 2 matrix back as a split quaternion. It is the reverse of `split_quaternion_to_matrix`.

**Kotlin:** `splitQuaternionFromMatrix(m: DoubleArray): DoubleArray`

**Inputs:**
- `m`: 4 numbers

**Result:** The split quaternion, 4 numbers.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.


### splitQuaternionKind

**In plain words:** Tells you what kind the vector part of a split quaternion is: 1 for elliptic, 0 for parabolic (also when the vector part is zero) and -1 for hyperbolic.

**Kotlin:** `splitQuaternionKind(q: DoubleArray): Int`

**Inputs:**
- `q`: the split quaternion, 4 numbers

**Result:** The kind (unitless).

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.


### splitQuaternionToMatrix

**In plain words:** Writes a split quaternion as a 2 by 2 matrix. You need it to use matrix tools on split quaternions.

**Kotlin:** `splitQuaternionToMatrix(q: DoubleArray): DoubleArray`

**Inputs:**
- `q`: 4 numbers

**Result:** The 4 matrix entries, row by row.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.


### splitSin

**In plain words:** The split-complex sine (radians) of `z`.

**Kotlin:** `splitSin(z: DoubleArray): DoubleArray`

**Inputs:**
- `z`: 2 numbers

**Result:** The sine.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.


### splitSqrt

**In plain words:** The split-complex square root (unitless) of `z`.

**Kotlin:** `splitSqrt(z: DoubleArray): DoubleArray`

**Inputs:**
- `z`: 2 numbers

**Result:** The square root.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.


### tableProduct


### toAxisAngle


### toEuler


### toNullBasis

**In plain words:** Rewrites a split-complex number with two independent parts, one for each light-like direction. In these parts a product is a plain product of two numbers.

**Kotlin:** `toNullBasis(z: DoubleArray): DoubleArray`

**Inputs:**
- `z`: 2 numbers

**Result:** The null-basis coordinates.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.


### toRotationVector


### trialityIdentityHolds

**In plain words:** Tests the triality identity for a triple and two octonions. The float form.

**Kotlin:** `trialityIdentityHolds(u: DoubleArray, x: DoubleArray, y: DoubleArray): Boolean`

**Inputs:**
- `u`: the triple: 24 real numbers
- `x`: the first octonion: 8 real numbers
- `y`: the second octonion: 8 real numbers

**Result:** True when the identity holds.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.


### trialityIdentityHoldsI64

**In plain words:** Tests the triality identity for a triple and two octonions. The exact (whole numbers) form.

**Kotlin:** `trialityIdentityHoldsI64(u: LongArray, x: LongArray, y: LongArray): Boolean`

**Inputs:**
- `u`: the triple: 24 whole numbers
- `x`: the first octonion: 8 whole numbers
- `y`: the second octonion: 8 whole numbers

**Result:** True when the identity holds.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.


### trialityMatrices

**In plain words:** Gives the three triality matrices of a triple of octonions. The float form.

**Kotlin:** `trialityMatrices(u: DoubleArray): Array<DoubleArray>`

**Inputs:**
- `u`: the triple: 24 real numbers

**Result:** 3 matrices, each 64 numbers row by row.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.


### trialityMatricesI64

**In plain words:** Gives the three triality matrices of a triple of octonions. The exact (whole numbers) form.

**Kotlin:** `trialityMatricesI64(u: LongArray): Array<LongArray>`

**Inputs:**
- `u`: the triple: 24 whole numbers

**Result:** 3 matrices, each 64 numbers row by row.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.


### twoTermZeroDivisorCount

**In plain words:** Counts the two-term zero divisors of the Cayley-Dickson algebra of dimension 2^levels.

**Kotlin:** `twoTermZeroDivisorCount(levels: Int): LongArray`

**Inputs:**
- `levels`: the number of doublings, at most 6

**Result:** The number of elements and the number of planes, in this order.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.


### twoTermZeroDivisorPlanes

**In plain words:** Lists the planes of the two-term zero divisors of the Cayley-Dickson algebra of dimension 2^levels.

**Kotlin:** `twoTermZeroDivisorPlanes(levels: Int): Array<IntArray>`

**Inputs:**
- `levels`: the number of doublings, at most 6

**Result:** The planes, each a pair of basis indices.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.


### twoTermZeroDivisors

**In plain words:** Lists the two-term zero-divisor pairs of the algebra. Each pair is six numbers `[i, j, s, k, l, t]` (dimensionless).

**Kotlin:** `twoTermZeroDivisors(sig: ByteArray): Array<ByteArray>`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)

**Result:** The pairs, each an array of 6 numbers.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.


### version

**In plain words:** Gives the version of the C library that the package uses.

**Kotlin:** `version(): String`

**Result:** The version text.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.


### zeroDivisorFromOctonions

**In plain words:** Builds the zero divisor of dimension 16 from two octonions.

**Kotlin:** `zeroDivisorFromOctonions(a: DoubleArray, b: DoubleArray): DoubleArray`

**Inputs:**
- `a`: the first octonion: 8 numbers
- `b`: the second octonion: 8 numbers

**Result:** The zero divisor: 16 numbers.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.


### zeroDivisorQuartic


### zeroDivisorWorkLen

**In plain words:** Gives the size of the work array that the zero-divisor tests need.

**Kotlin:** `zeroDivisorWorkLen(levels: Int): Long`

**Inputs:**
- `levels`: the number of gamma values, at most 6

**Result:** The number of entries.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.


<!-- functions:end -->

## Release notes

### Unreleased

- The Kotlin package is a layer over the Java package. It has a function for each Java method.


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-algebras/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-algebras/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
