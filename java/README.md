# algebras

**Languages:** [Rust](https://github.com/ricemath/ricemath-algebras/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-algebras/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-algebras/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-algebras/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-algebras/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-algebras/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-algebras/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-algebras/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#ada) | [Kotlin](https://github.com/ricemath/ricemath-algebras/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-algebras/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-algebras/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-algebras/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-algebras/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-algebras/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-algebras/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-algebras/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-algebras/blob/main/vb/README.md)

This library does arithmetic with quaternions, octonions, sedenions and other numbers that have more than one part.

- A complex number has 2 parts, a quaternion has 4, an octonion has 8 and a sedenion has 16.
- You use such numbers to describe turns in space, motion in space-time and slopes of curves.
- A game maker uses quaternions to turn a 3D model without a flip.
- A physicist uses split-complex numbers to add speeds that are near the speed of light.
- A programmer uses dual numbers to get the exact slope of a formula.
- The library gives you the product, the inverse, the exponential and more for all these numbers.

The package `com.ricemath.algebras` gives Java programs the same functions as the C library.
It uses the Foreign Function and Memory API of Java 22.
It needs no JNI and no other package.

## Install

Until then, build it from the source. The package is not on Maven Central yet. Run these steps:

```sh
git clone https://github.com/ricemath/ricemath-algebras
cd ricemath-algebras
cargo build --release -p ricemath-algebras-capi
mkdir -p out
javac --release 22 -d out java/src/main/java/com/ricemath/algebras/*.java
jar --create --file ricemath-algebras.jar -C out .
```

Put `ricemath-algebras.jar` on your class path. Give the path of the C library with the system property `ricemath.algebras.lib`, for example `-Dricemath.algebras.lib=$PWD/target/release/libricemath_algebras_capi.so`.

When the package is on Maven Central, this command installs it:

Maven:

```xml
<dependency>
  <groupId>com.ricemath</groupId>
  <artifactId>ricemath-algebras</artifactId>
  <version>0.1.2</version>
</dependency>
```

Gradle (Kotlin or Groovy):

```
implementation("com.ricemath:ricemath-algebras:0.1.2")
```

The published jar will hold the C library for each platform.
Platforms in the jar (`native/<os>-<arch>/`): linux-x86_64, linux-aarch64, macos-x86_64,
macos-aarch64 and windows-x86_64. On another platform the error names the platform and the system
property `ricemath.algebras.lib`, with which you give the path of a library that you built.
The loader copies the file to a private temporary folder, loads it, and removes it when the process ends.

Use Java 22 or later. Run your program with `--enable-native-access=ALL-UNNAMED`.
The package finds the C library `ricemath_algebras_capi` in this order:

1. The file named by the system property `ricemath.algebras.lib`.
2. The file named by the environment variable `RICEMATH_ALGEBRAS_LIB`.
3. A library packed in the jar.
4. The system library path.

On Linux the file is `libricemath_algebras_capi.so`. On macOS it is `libricemath_algebras_capi.dylib`.
On Windows it is `ricemath_algebras_capi.dll`.
If no way works, the error message names the property and the expected file name.

## Quick start

An algebra is chosen by its signature, a `byte[]` of up to six values from -1, 0 and 1.
The signature `{-1}` is the complex numbers. An empty array is the real numbers.
This complete program multiplies two complex numbers and then shows an error.

```java
import com.ricemath.algebras.Algebras;
import com.ricemath.algebras.AlgebrasException;
import java.util.Arrays;

/** The example of java/README.md. */
public final class Quickstart {
    private Quickstart() {}

    public static void main(String[] args) {
        byte[] complex = {-1};
        double[] product = Algebras.mul(complex, new double[] {1, 2}, new double[] {3, 4});
        System.out.println("(1 + 2i)(3 + 4i) = " + Arrays.toString(product));
        try {
            Algebras.inverse(complex, new double[] {0, 0});
        } catch (AlgebrasException e) {
            System.out.println("kind: " + e.kind());
            System.out.println("message: " + e.getMessage());
        }
    }
}
```

```text
(1 + 2i)(3 + 4i) = [-5.0, 10.0]
kind: NO_VALUE
message: NO_VALUE: the element is 0
```

## More examples

An integral quaternion or octonion holds doubled coordinates: the value 1/2 is the number 1.
The first example divides two integral octonions of the order 1 with remainder.
The second example tests an element of dimension 32 for a zero divisor and counts the two-term zero divisors of that dimension.

```java
import com.ricemath.algebras.Algebras;
import java.util.Arrays;

/** The octonion examples of java/README.md. */
public final class OctExample {
    private OctExample() {}

    public static void main(String[] args) {
        long[] a = {10, 4, 2, 6, 0, 0, 0, 0};
        long[] b = {4, 2, 0, 0, 0, 0, 0, 0};
        Algebras.DivRem d = Algebras.octonionDivRemRight(1, a, b);
        System.out.println("quotient " + Arrays.toString(d.quotient()));
        System.out.println("remainder " + Arrays.toString(d.remainder()));
        byte[] sig = {-1, -1, -1, -1, -1};
        long[] v = new long[32];
        v[1] = 1;
        v[10] = 1;
        System.out.println("zero divisor " + Algebras.isZeroDivisorIn(sig, "left", v));
        System.out.println("annihilator rows " + Algebras.annihilatorIn(sig, "left", v).length);
        System.out.println("two-term zero divisors " + Arrays.toString(Algebras.twoTermZeroDivisorCount(5)));
    }
}
```

```text
quotient [5, -1, -1, 3, 0, 0, 0, 0]
remainder [-1, 1, 1, -1, 0, 0, 0, 0]
zero divisor true
annihilator rows 8
two-term zero divisors [588, 294]
```

## Errors

A call that the library rejects throws `AlgebrasException`. It is an unchecked exception.
The method `kind()` gives the `ErrorKind`:

- `INVALID_INPUT`: an input is wrong, for example a wrong length, NaN or infinity.
- `NO_VALUE`: the inputs are valid but the result does not exist, for example the inverse of zero.
- `NULL_POINTER`: an argument of the C library is null.
- `PANIC`: the library had an internal error.
- `UNKNOWN_ERROR`: an error kind that this version does not know.

The methods `argumentPosition()`, `field()` and `reason()` say which argument is at fault and why.
The methods `expected()`, `found()`, `index()`, `expectedValue()` and `foundValue()` give numbers when the library has them.
A status code of the C library is never given as a number.
The process does not stop on an error.

## Functions

An element is an array of `double` with the real part first.
A signature is a `byte[]` of up to six values from -1, 0 and 1.
All methods are `static` methods of the class `Algebras`. Names are in lowerCamelCase.
A method uses a confined memory arena for each call and keeps no memory after the call.
Methods are safe to call from more than one thread.
Numbers have no physical unit unless the text says so. An angle is in radians.
A dual number `[a, b]` stores a value and a slope.
An integral quaternion or octonion is a `long[]` of doubled coordinates (4 or 8 numbers; the value 1/2 is the number 1).
A matrix of 8 by 8 is a `double[]` or a `long[]` of 64 numbers, row by row.
A side is the text `"left"` or `"right"`.
The methods that divide with remainder return a `DivRem` record, and `expDerivation` returns an `ExpDerivation` record.

The package includes these methods:

- [`annihilatorAngles`](#annihilatorangles)
- [`annihilatorFloatIn`](#annihilatorfloatin)
- [`annihilatorIn`](#annihilatorin)
- [`associator`](#associator)
- [`automorphismDefect`](#automorphismdefect)
- [`automorphismFromTriple`](#automorphismfromtriple)
- [`automorphismFromTripleFloat`](#automorphismfromtriplefloat)
- [`automorphismFromTripleI64`](#automorphismfromtriplei64)
- [`basisProduct`](#basisproduct)
- [`commutator`](#commutator)
- [`conj`](#conj)
- [`cos`](#cos)
- [`cosh`](#cosh)
- [`cross7`](#cross7)
- [`derivationBasis`](#derivationbasis)
- [`derivationBasisI64`](#derivationbasisi64)
- [`derivationDefect`](#derivationdefect)
- [`derivationMatrix`](#derivationmatrix)
- [`derivationMatrixI64`](#derivationmatrixi64)
- [`divLeft`](#divleft)
- [`divRight`](#divright)
- [`dualAcos`](#dualacos)
- [`dualAcosh`](#dualacosh)
- [`dualAsin`](#dualasin)
- [`dualAsinh`](#dualasinh)
- [`dualAtan`](#dualatan)
- [`dualAtanh`](#dualatanh)
- [`dualCos`](#dualcos)
- [`dualCosh`](#dualcosh)
- [`dualExpM1`](#dualexpm1)
- [`dualLn1p`](#dualln1p)
- [`dualPowf`](#dualpowf)
- [`dualSin`](#dualsin)
- [`dualSinh`](#dualsinh)
- [`dualSqrt`](#dualsqrt)
- [`dualTan`](#dualtan)
- [`dualTanh`](#dualtanh)
- [`exp`](#exp)
- [`expDerivation`](#expderivation)
- [`fromNullBasis`](#fromnullbasis)
- [`hurwitzCount`](#hurwitzcount)
- [`hurwitzDivRemLeft`](#hurwitzdivremleft)
- [`hurwitzDivRemRight`](#hurwitzdivremright)
- [`hurwitzForEach`](#hurwitzforeach)
- [`hurwitzMul`](#hurwitzmul)
- [`hurwitzNearest`](#hurwitznearest)
- [`hurwitzNearestExact`](#hurwitznearestexact)
- [`hurwitzNorm`](#hurwitznorm)
- [`hurwitzUnit`](#hurwitzunit)
- [`integralOctonionMul`](#integraloctonionmul)
- [`inverse`](#inverse)
- [`isAlternative`](#isalternative)
- [`isAssociative`](#isassociative)
- [`isAutomorphism`](#isautomorphism)
- [`isAutomorphismI64`](#isautomorphismi64)
- [`isCommutative`](#iscommutative)
- [`isComposition`](#iscomposition)
- [`isDerivation`](#isderivation)
- [`isDerivationI64`](#isderivationi64)
- [`isFlexible`](#isflexible)
- [`isHurwitz`](#ishurwitz)
- [`isIntegralOctonion`](#isintegraloctonion)
- [`isZeroDivisorFloatIn`](#iszerodivisorfloatin)
- [`isZeroDivisorIn`](#iszerodivisorin)
- [`isZeroDivisorPair`](#iszerodivisorpair)
- [`leftMulMatrix`](#leftmulmatrix)
- [`ln`](#ln)
- [`moufangLeft`](#moufangleft)
- [`moufangMiddle`](#moufangmiddle)
- [`moufangRight`](#moufangright)
- [`mul`](#mul)
- [`norm`](#norm)
- [`octonionCount`](#octonioncount)
- [`octonionDivRemLeft`](#octoniondivremleft)
- [`octonionDivRemRight`](#octoniondivremright)
- [`octonionForEach`](#octonionforeach)
- [`octonionNearest`](#octonionnearest)
- [`octonionNearestExact`](#octonionnearestexact)
- [`octonionNorm`](#octonionnorm)
- [`octonionUnit`](#octonionunit)
- [`powf`](#powf)
- [`rightMulMatrix`](#rightmulmatrix)
- [`sin`](#sin)
- [`sinh`](#sinh)
- [`splitCos`](#splitcos)
- [`splitFromPolar`](#splitfrompolar)
- [`splitPolar`](#splitpolar)
- [`splitQuaternionFromMatrix`](#splitquaternionfrommatrix)
- [`splitQuaternionKind`](#splitquaternionkind)
- [`splitQuaternionToMatrix`](#splitquaterniontomatrix)
- [`splitSin`](#splitsin)
- [`splitSqrt`](#splitsqrt)
- [`toNullBasis`](#tonullbasis)
- [`trialityIdentityHolds`](#trialityidentityholds)
- [`trialityIdentityHoldsI64`](#trialityidentityholdsi64)
- [`trialityMatrices`](#trialitymatrices)
- [`trialityMatricesI64`](#trialitymatricesi64)
- [`twoTermZeroDivisorCount`](#twotermzerodivisorcount)
- [`twoTermZeroDivisorPlanes`](#twotermzerodivisorplanes)
- [`twoTermZeroDivisors`](#twotermzerodivisors)
- [`version`](#version)
- [`zeroDivisorFromOctonions`](#zerodivisorfromoctonions)
- [`zeroDivisorWorkLen`](#zerodivisorworklen)

### Expressions, intervals, fractions and rotation conversions

These methods also belong to `Algebras`. An interval input is a `double[][]`: one `(lo, hi)`
pair per coefficient. A list of interval elements is a `double[][][]`. An interval result is
flat: `lo, hi, lo, hi, ...`. The signature has the same form as for `mul`.

| C header function | Java method | Result |
| --- | --- | --- |
| `associator_interval` | `associatorInterval(byte[] sig, double[][] a, double[][] b, double[][] c)` | Bounds for `(ab)c - a(bc)` |
| `balanced_bracketing` | `balancedBracketing(long n)` | `int[]` postfix codes for a balanced product |
| `big_ratio_normalize` | `bigRatioNormalize(String x)` | Reduced `p/q` text with positive denominator |
| `bracketing_count` | `bracketingCount(long n)` | Exact unsigned 64-bit count as `BigInteger` |
| `bracketing_length` | `bracketingLength(long n)` | Number of postfix steps as `long` |
| `check_expression` | `checkExpression(int[] steps, long inputCount)` | Maximum stack size in elements as `long` |
| `conj_interval` | `conjInterval(byte[] sig, double[][] a)` | Bounds for the conjugate |
| `evaluate_interval` | `evaluateInterval(byte[] sig, int[] steps, double[][][] inputs)` | Bounds for a postfix expression |
| `from_euler` | `fromEuler(double[] angles, int order)` | Quaternion `[w, x, y, z]` |
| `from_rotation_vector` | `fromRotationVector(double[] vector)` | Quaternion `[w, x, y, z]` |
| `interval_inverse` | `intervalInverse(byte[] sig, double[][] a)` | Bounds for the inverse |
| `left_bracketing` | `leftBracketing(long n)` | `int[]` postfix codes for a left-associated product |
| `mean_rotation` | `meanRotation(double[][] quaternions, double[] weights)` | Weighted mean quaternion |
| `next_bracketing` | `nextBracketing(int[] word)` | Updates `word`; returns whether a successor exists |
| `product_all_orders_interval` | `productAllOrdersInterval(byte[] sig, double[][][] factors)` | Bounds over every bracketing |
| `quaternion_mul` | `quaternionMul(double[] a, double[] b)` | Fast quaternion product, four coefficients |
| `ratio_new` | `ratioNew(BigInteger num, BigInteger den)` | Reduced numerator and denominator as `BigInteger[]` |
| `right_bracketing` | `rightBracketing(long n)` | `int[]` postfix codes for a right-associated product |
| `rotation_from_matrix` | `rotationFromMatrix(double[] matrix)` | Quaternion from nine matrix entries, row by row |
| `to_axis_angle` | `toAxisAngle(double[] q)` | `[axisX, axisY, axisZ, angle]` |
| `to_euler` | `toEuler(double[] q, int order)` | `EulerAngles` record with `angles()` and `gimbal()` |
| `to_rotation_vector` | `toRotationVector(double[] q)` | Three rotation-vector components |

All angles are in radians. A rotation vector has length equal to its angle. Euler order codes are
0 xyz, 1 xzy, 2 yxz, 3 yzx, 4 zxy, 5 zyx, 6 xyx, 7 xzx, 8 yxy, 9 yzy, 10 zxz and 11 zyz.
`meanRotation` accepts at most 64 quaternions, with one weight for each quaternion.

Postfix codes are input indices for nonnegative numbers, -1 multiply, -2 add, -3 subtract,
-4 negate, -5 conjugate and -6 inverse. Start enumeration with `rightBracketing(n)` and call
`nextBracketing(word)` until it returns false. The last word stays unchanged. Factor counts must
be positive; Java arrays also impose their usual length limit.

`ratioNew` uses signed 128-bit parts and accepts a negative denominator. `bigRatioNormalize` accepts
arbitrarily large decimal integers as `p` or `p/q`; its input denominator must be positive.
Both methods reject a zero denominator. Interval inversion throws `NO_VALUE` when the norm bounds
contain zero. Other rejected inputs throw `AlgebrasException` with the native error details.

`LanguageGapsTest`, called by `RotationTest`, replays `tests/data/plain_api.tsv` and the twelve
Euler orders in the rotation reference table. It checks bracketing enumeration, interval bounds,
unsigned counts, gimbal lock and invalid inputs.

### Functions without a Java method

These functions of the C library have no Java method:

- `rm_algebras_error_kind` and `rm_algebras_error_kind_name` read the status code of the C library.
  The binding turns each status code into an `ErrorKind`, so a status code never reaches the caller.

The C library has only the `double` form of each function, so the package has no `float` overload.
The methods `hurwitzForEach` and `octonionForEach` collect the elements that the C library gives to a callback and return them as an array.


### annihilatorAngles

**In plain words:** Gives the four angles of the annihilators of two zero divisors of dimension 16.

**Java:** `double[] annihilatorAngles(double[] v, double[] u)`

**Inputs:**
- `v`: the first zero divisor: 16 numbers
- `u`: the second zero divisor: 16 numbers

**Result:** The four angles, in radians.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### annihilatorFloatIn

**In plain words:** Gives a basis of the annihilator of the element.

**Java:** `double[][] annihilatorFloatIn(byte[] sig, String side0, double[] v)`

**Inputs:**
- `sig`: the gamma values of the algebra: at most 6 values, each -1, 0 or 1
- `side0`: the side: "left" or "right"
- `v`: the element: 2^n numbers for n gamma values

**Result:** The basis vectors of the annihilator, one per row.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### annihilatorIn

**In plain words:** Gives a basis of the annihilator of the element.

**Java:** `long[][] annihilatorIn(byte[] sig, String side0, long[] v)`

**Inputs:**
- `sig`: the gamma values of the algebra: at most 6 values, each -1, 0 or 1
- `side0`: the side: "left" or "right"
- `v`: the element: 2^n numbers for n gamma values, whole numbers (doubled coordinates)

**Result:** The basis vectors of the annihilator, one per row.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### associator

**In plain words:** Tells you how much the grouping of three elements changes their product. The answer is zero when grouping does not matter.

**Java:** `double[] associator(byte[] sig, double[] a, double[] b, double[] c)`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
- `a`: an element, 2^n numbers
- `b`: an element, 2^n numbers
- `c`: an element, 2^n numbers

**Result:** The associator (a b) c - a (b c).

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### automorphismDefect

**In plain words:** Gives how far a matrix is from a automorphism of the octonions.

**Java:** `double automorphismDefect(double[] m)`

**Inputs:**
- `m`: the matrix of 8 by 8: 64 numbers row by row

**Result:** The defect, 0 for an exact automorphism.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### automorphismFromTriple

**In plain words:** Gives the automorphism matrix of a triple of octonions. The float form.

**Java:** `double[] automorphismFromTriple(double[] u)`

**Inputs:**
- `u`: the triple: 24 real numbers

**Result:** The matrix of 8 by 8, 64 numbers row by row.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### automorphismFromTripleFloat

**In plain words:** Gives the automorphism matrix of a triple of octonions that is near a valid triple.

**Java:** `double[] automorphismFromTripleFloat(double[] u, double tol)`

**Inputs:**
- `u`: the triple: 24 numbers
- `tol`: the tolerance, above 0

**Result:** The matrix of 8 by 8, 64 numbers row by row.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### automorphismFromTripleI64

**In plain words:** Gives the automorphism matrix of a triple of octonions. The exact (whole numbers) form.

**Java:** `long[] automorphismFromTripleI64(long[] u)`

**Inputs:**
- `u`: the triple: 24 whole numbers

**Result:** The matrix of 8 by 8, 64 numbers row by row.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### basisProduct

**In plain words:** Tells you what you get when you multiply two basic building blocks of an algebra. You need it when you build your own products from the blocks.

**Java:** `BasisProduct basisProduct(byte[] gammas, long i, long j)`

**Inputs:**
- `gammas`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
- `i`: the index of the first basis element
- `j`: the index of the second basis element

**Result:** The sign and the index of the product.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### commutator

**In plain words:** Tells you how much the order of two elements changes their product. The answer is zero when order does not matter.

**Java:** `double[] commutator(byte[] sig, double[] a, double[] b)`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
- `a`: an element, 2^n numbers
- `b`: an element, 2^n numbers

**Result:** The commutator a b - b a.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### conj

**In plain words:** Flips the sign of every part of an element except its real part. You need it to find the partner that gives the squared size of an element.

**Java:** `double[] conj(byte[] sig, double[] a)`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
- `a`: an element, 2^n numbers

**Result:** The conjugate of a.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### cos

**In plain words:** The element cosine (radians).

**Java:** `double[] cos(byte[] sig, double[] a)`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
- `a`: an element, 2^n numbers

**Result:** The cosine.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### cosh

**In plain words:** The element hyperbolic cosine (dimensionless).

**Java:** `double[] cosh(byte[] sig, double[] a)`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
- `a`: an element, 2^n numbers

**Result:** The hyperbolic cosine.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### cross7

**In plain words:** Gives a vector at a right angle to two vectors in seven dimensions. You need it for the 7D cross product of the octonions.

**Java:** `double[] cross7(double[] u, double[] v)`

**Inputs:**
- `u`: 7 numbers
- `v`: 7 numbers

**Result:** The cross product, 7 numbers.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### derivationBasis

**In plain words:** Gives the 14 derivation matrices that span the derivation algebra. The float form.

**Java:** `double[][] derivationBasis()`

**Result:** 14 matrices, each 64 numbers row by row.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### derivationBasisI64

**In plain words:** Gives the 14 derivation matrices that span the derivation algebra. The exact (whole numbers) form.

**Java:** `long[][] derivationBasisI64()`

**Result:** 14 matrices, each 64 numbers row by row.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### derivationDefect

**In plain words:** Gives how far a matrix is from a derivation of the octonions.

**Java:** `double derivationDefect(double[] m)`

**Inputs:**
- `m`: the matrix of 8 by 8: 64 numbers row by row

**Result:** The defect, 0 for an exact derivation.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### derivationMatrix

**In plain words:** Gives the derivation matrix of an octonion pair. The float form.

**Java:** `double[] derivationMatrix(double[] a, double[] b)`

**Inputs:**
- `a`: the first octonion: 8 real numbers
- `b`: the second octonion: 8 real numbers

**Result:** The matrix of 8 by 8, 64 numbers row by row.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### derivationMatrixI64

**In plain words:** Gives the derivation matrix of an octonion pair. The exact (whole numbers) form.

**Java:** `long[] derivationMatrixI64(long[] a, long[] b)`

**Inputs:**
- `a`: the first octonion: 8 whole numbers
- `b`: the second octonion: 8 whole numbers

**Result:** The matrix of 8 by 8, 64 numbers row by row.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### divLeft

**In plain words:** Divides `a` by `b` when `b` stands on the left. You need it to solve `b * x = a`.

**Java:** `double[] divLeft(byte[] sig, double[] a, double[] b)`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
- `a`: an element, 2^n numbers
- `b`: an element, 2^n numbers

**Result:** The left quotient b^-1 a.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### divRight

**In plain words:** Divides `a` by `b` when `b` stands on the right. You need it to solve `x * b = a`.

**Java:** `double[] divRight(byte[] sig, double[] a, double[] b)`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
- `a`: an element, 2^n numbers
- `b`: an element, 2^n numbers

**Result:** The right quotient a b^-1.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### dualAcos

**In plain words:** The dual arc cosine: the value and its seeded derivative.

**Java:** `double[] dualAcos(double[] x)`

**Inputs:**
- `x`: the value and its seeded derivative, 2 numbers

**Result:** The arc cosine: the value and its derivative.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### dualAcosh

**In plain words:** The dual inverse hyperbolic cosine: the value and its seeded derivative.

**Java:** `double[] dualAcosh(double[] x)`

**Inputs:**
- `x`: the value and its seeded derivative, 2 numbers

**Result:** The inverse hyperbolic cosine: the value and its derivative.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### dualAsin

**In plain words:** The dual arc sine: the value and its seeded derivative.

**Java:** `double[] dualAsin(double[] x)`

**Inputs:**
- `x`: the value and its seeded derivative, 2 numbers

**Result:** The arc sine: the value and its derivative.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### dualAsinh

**In plain words:** The dual inverse hyperbolic sine: the value and its seeded derivative.

**Java:** `double[] dualAsinh(double[] x)`

**Inputs:**
- `x`: the value and its seeded derivative, 2 numbers

**Result:** The inverse hyperbolic sine: the value and its derivative.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### dualAtan

**In plain words:** Gives the angle whose tangent is the number, and its slope.

**Java:** `double[] dualAtan(double[] x)`

**Inputs:**
- `x`: the value and its seeded derivative, 2 numbers

**Result:** The arc tangent: the value and its derivative.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### dualAtanh

**In plain words:** The dual inverse hyperbolic tangent: the value and its seeded derivative.

**Java:** `double[] dualAtanh(double[] x)`

**Inputs:**
- `x`: the value and its seeded derivative, 2 numbers

**Result:** The inverse hyperbolic tangent: the value and its derivative.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### dualCos

**In plain words:** Gives the cosine of a number and its slope.

**Java:** `double[] dualCos(double[] x)`

**Inputs:**
- `x`: the value and its seeded derivative, 2 numbers

**Result:** The cosine: the value and its derivative.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### dualCosh

**In plain words:** Gives the hyperbolic cosine of a number and its slope.

**Java:** `double[] dualCosh(double[] x)`

**Inputs:**
- `x`: the value and its seeded derivative, 2 numbers

**Result:** The hyperbolic cosine: the value and its derivative.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### dualExpM1

**In plain words:** The dual `exp(x) - 1`: the value and its seeded derivative.

**Java:** `double[] dualExpM1(double[] x)`

**Inputs:**
- `x`: the value and its seeded derivative, 2 numbers

**Result:** Exp(x) - 1: the value and its derivative.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### dualLn1p

**In plain words:** The dual `ln(1 + x)`: the value and its seeded derivative.

**Java:** `double[] dualLn1p(double[] x)`

**Inputs:**
- `x`: the value and its seeded derivative, 2 numbers

**Result:** Ln(1 + x): the value and its derivative.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### dualPowf

**In plain words:** Raises a positive number to a real power and gives its slope. Use it when the power is not a whole number.

**Java:** `double[] dualPowf(double[] x, double p)`

**Inputs:**
- `x`: the value and its seeded derivative, 2 numbers
- `p`: the real power

**Result:** X to the real power p: the value and its derivative.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### dualSin

**In plain words:** Gives the sine of a number and its slope. Use it when you need the sine and its derivative in one call.

**Java:** `double[] dualSin(double[] x)`

**Inputs:**
- `x`: the value and its seeded derivative, 2 numbers

**Result:** The sine: the value and its derivative.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### dualSinh

**In plain words:** Gives the hyperbolic sine of a number and its slope.

**Java:** `double[] dualSinh(double[] x)`

**Inputs:**
- `x`: the value and its seeded derivative, 2 numbers

**Result:** The hyperbolic sine: the value and its derivative.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### dualSqrt

**In plain words:** Gives the square root of a number and its slope. Use it for a positive value only.

**Java:** `double[] dualSqrt(double[] x)`

**Inputs:**
- `x`: the value and its seeded derivative, 2 numbers

**Result:** The square root: the value and its derivative.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### dualTan

**In plain words:** Gives the tangent of a number and its slope.

**Java:** `double[] dualTan(double[] x)`

**Inputs:**
- `x`: the value and its seeded derivative, 2 numbers

**Result:** The tangent: the value and its derivative.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### dualTanh

**In plain words:** Gives the hyperbolic tangent of a number and its slope.

**Java:** `double[] dualTanh(double[] x)`

**Inputs:**
- `x`: the value and its seeded derivative, 2 numbers

**Result:** The hyperbolic tangent: the value and its derivative.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### exp

**In plain words:** Gives `e` raised to an element. You need it to turn a small rotation or boost into a full one.

**Java:** `double[] exp(byte[] sig, double[] a)`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
- `a`: an element, 2^n numbers

**Result:** The exponential.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### expDerivation

**In plain words:** Gives the exponential of a derivation matrix.

**Java:** `ExpDerivation expDerivation(double[] d)`

**Inputs:**
- `d`: the derivation matrix of 8 by 8: 64 numbers row by row

**Result:** The matrix and its defect.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### fromNullBasis

**In plain words:** Turns the two light-like parts back into the usual two parts. It is the reverse of `to_null_basis`.

**Java:** `double[] fromNullBasis(double[] p)`

**Inputs:**
- `p`: 2 numbers

**Result:** The split-complex number.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### hurwitzCount

**In plain words:** Counts the Hurwitz quaternions of norm n.

**Java:** `long hurwitzCount(long n)`

**Inputs:**
- `n`: the norm, a whole number from 0

**Result:** The number of elements.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### hurwitzDivRemLeft

**In plain words:** Divides with remainder on the left: a = quotient b + remainder or a = b quotient + remainder as the library defines for the left side, with the remainder of smaller norm than b.

**Java:** `DivRem hurwitzDivRemLeft(long[] a, long[] b)`

**Inputs:**
- `a`: the dividend: the 4 doubled coordinates of the element (the value 1/2 is the number 1)
- `b`: the divisor, not zero: the 4 doubled coordinates of the element (the value 1/2 is the number 1)

**Result:** The quotient and the remainder.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### hurwitzDivRemRight

**In plain words:** Divides with remainder on the right: a = quotient b + remainder or a = b quotient + remainder as the library defines for the right side, with the remainder of smaller norm than b.

**Java:** `DivRem hurwitzDivRemRight(long[] a, long[] b)`

**Inputs:**
- `a`: the dividend: the 4 doubled coordinates of the element (the value 1/2 is the number 1)
- `b`: the divisor, not zero: the 4 doubled coordinates of the element (the value 1/2 is the number 1)

**Result:** The quotient and the remainder.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### hurwitzForEach

**In plain words:** Lists the Hurwitz quaternions of norm n. The list is held in memory: the library bounds n.

**Java:** `long[][] hurwitzForEach(long n)`

**Inputs:**
- `n`: the norm, a whole number from 0

**Result:** The elements, each in the same form.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### hurwitzMul

**In plain words:** Multiplies two Hurwitz quaternions.

**Java:** `long[] hurwitzMul(long[] a, long[] b)`

**Inputs:**
- `a`: the first factor: the 4 doubled coordinates of the element (the value 1/2 is the number 1)
- `b`: the second factor: the 4 doubled coordinates of the element (the value 1/2 is the number 1)

**Result:** The product, in the same form.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### hurwitzNearest

**In plain words:** Gives the Hurwitz quaternion nearest to a point.

**Java:** `long[] hurwitzNearest(double[] p)`

**Inputs:**
- `p`: the point: 4 real coordinates (not doubled)

**Result:** The nearest element.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### hurwitzNearestExact

**In plain words:** Gives the Hurwitz quaternion nearest to a point with exact rational coordinates, with no rounding.

**Java:** `long[] hurwitzNearestExact(long[] num, long[] den)`

**Inputs:**
- `num`: the 4 numerators
- `den`: the 4 denominators, each above 0

**Result:** The nearest element.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### hurwitzNorm

**In plain words:** Gives the norm of a Hurwitz quaternion, as the library defines it for doubled coordinates.

**Java:** `long hurwitzNorm(long[] a)`

**Inputs:**
- `a`: the 4 doubled coordinates of the element (the value 1/2 is the number 1)

**Result:** The norm.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### hurwitzUnit

**In plain words:** Gives a Hurwitz quaternion of norm 1 by its index.

**Java:** `long[] hurwitzUnit(int index)`

**Inputs:**
- `index`: the index of the unit, from 0

**Result:** The unit.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### integralOctonionMul

**In plain words:** Multiplies two integral octonions.

**Java:** `long[] integralOctonionMul(int order, long[] a, long[] b)`

**Inputs:**
- `order`: the order of the integral octonions (a whole number, checked by the library)
- `a`: the first factor: the 8 doubled coordinates of the element (the value 1/2 is the number 1)
- `b`: the second factor: the 8 doubled coordinates of the element (the value 1/2 is the number 1)

**Result:** The product, in the same form.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### inverse

**In plain words:** Tells you the element that undoes `a`, the same as 1 divided by `a`. You need it to solve `a * x = 1`.

**Java:** `double[] inverse(byte[] sig, double[] a)`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
- `a`: an element, 2^n numbers

**Result:** The inverse of a.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### isAlternative

**In plain words:** Tells you if regrouping a product that repeats one element is safe in this algebra. The octonions pass; the sedenions do not.

**Java:** `boolean isAlternative(byte[] sig)`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)

**Result:** True when the algebra has the property.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### isAssociative

**In plain words:** Tells you if the grouping of a product never matters in this algebra. The quaternions pass; the octonions do not.

**Java:** `boolean isAssociative(byte[] sig)`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)

**Result:** True when the algebra has the property.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### isAutomorphism

**In plain words:** Tests whether a matrix is a automorphism of the octonions. The float form.

**Java:** `boolean isAutomorphism(double[] m)`

**Inputs:**
- `m`: the matrix of 8 by 8: 64 real numbers row by row

**Result:** True when it is.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### isAutomorphismI64

**In plain words:** Tests whether a matrix is a automorphism of the octonions. The exact (whole numbers) form.

**Java:** `boolean isAutomorphismI64(long[] m)`

**Inputs:**
- `m`: the matrix of 8 by 8: 64 whole numbers row by row

**Result:** True when it is.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### isCommutative

**In plain words:** Tells you if the order of a product never matters in this algebra. The real and complex numbers pass; the quaternions do not.

**Java:** `boolean isCommutative(byte[] sig)`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)

**Result:** True when the algebra has the property.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### isComposition

**In plain words:** Tells you if the size of a product always equals the product of the sizes in this algebra. You need it to know if the algebra keeps sizes under products.

**Java:** `boolean isComposition(byte[] sig)`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)

**Result:** True when the algebra has the property.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### isDerivation

**In plain words:** Tests whether a matrix is a derivation of the octonions. The float form.

**Java:** `boolean isDerivation(double[] m)`

**Inputs:**
- `m`: the matrix of 8 by 8: 64 real numbers row by row

**Result:** True when it is.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### isDerivationI64

**In plain words:** Tests whether a matrix is a derivation of the octonions. The exact (whole numbers) form.

**Java:** `boolean isDerivationI64(long[] m)`

**Inputs:**
- `m`: the matrix of 8 by 8: 64 whole numbers row by row

**Result:** True when it is.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### isFlexible

**In plain words:** Tells you if `(a*b)*a` equals `a*(b*a)` in this algebra.

**Java:** `boolean isFlexible(byte[] sig)`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)

**Result:** True when the algebra has the property.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### isHurwitz

**In plain words:** Tests whether the element is a Hurwitz quaternion.

**Java:** `boolean isHurwitz(long[] x)`

**Inputs:**
- `x`: the 4 doubled coordinates of the element (the value 1/2 is the number 1)

**Result:** True when it is.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### isIntegralOctonion

**In plain words:** Tests whether the element is a integral octonion.

**Java:** `boolean isIntegralOctonion(int order, long[] x)`

**Inputs:**
- `order`: the order of the integral octonions (a whole number, checked by the library)
- `x`: the 8 doubled coordinates of the element (the value 1/2 is the number 1)

**Result:** True when it is.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### isZeroDivisorFloatIn

**In plain words:** Tests whether the element is a zero divisor, with a float test that may not decide.

**Java:** `java.util.Optional<Boolean> isZeroDivisorFloatIn(byte[] sig, String side0, double[] v)`

**Inputs:**
- `sig`: the gamma values of the algebra: at most 6 values, each -1, 0 or 1
- `side0`: the side: "left" or "right"
- `v`: the element: 2^n numbers for n gamma values

**Result:** True or false, or empty when the float test cannot decide.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### isZeroDivisorIn

**In plain words:** Tests whether the element is a zero divisor.

**Java:** `boolean isZeroDivisorIn(byte[] sig, String side0, long[] v)`

**Inputs:**
- `sig`: the gamma values of the algebra: at most 6 values, each -1, 0 or 1
- `side0`: the side: "left" or "right"
- `v`: the element: 2^n numbers for n gamma values, whole numbers (doubled coordinates)

**Result:** True when it is a zero divisor.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### isZeroDivisorPair

**In plain words:** Tests whether an ordered pair of nonzero elements is a zero-divisor pair, exactly.

**Java:** `boolean isZeroDivisorPair(byte[] sig, double[] a, double[] b)`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
- `a`: the first element
- `b`: the second element

**Result:** True when the product of the pair is zero.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### leftMulMatrix

**In plain words:** Gives the matrix that multiplies by `a` on the left. You need it to run a product as a matrix by vector product.

**Java:** `double[] leftMulMatrix(byte[] sig, double[] a)`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
- `a`: an element, 2^n numbers

**Result:** The matrix, row by row, 4^n numbers.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### ln

**In plain words:** Gives the natural logarithm of an element, the opposite of `exp`. You need it to find the rotation or boost that leads to an element.

**Java:** `double[] ln(byte[] sig, double[] a)`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
- `a`: an element, 2^n numbers

**Result:** The principal logarithm.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### moufangLeft

**In plain words:** The left Moufang defect (unitless).

**Java:** `double[] moufangLeft(byte[] sig, double[] x, double[] y, double[] z)`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
- `x`: an element, 2^n numbers
- `y`: an element, 2^n numbers
- `z`: an element, 2^n numbers

**Result:** The left Moufang defect.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### moufangMiddle

**In plain words:** The middle Moufang defect (unitless).

**Java:** `double[] moufangMiddle(byte[] sig, double[] x, double[] y, double[] z)`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
- `x`: an element, 2^n numbers
- `y`: an element, 2^n numbers
- `z`: an element, 2^n numbers

**Result:** The middle Moufang defect.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### moufangRight

**In plain words:** The right Moufang defect (unitless).

**Java:** `double[] moufangRight(byte[] sig, double[] x, double[] y, double[] z)`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
- `x`: an element, 2^n numbers
- `y`: an element, 2^n numbers
- `z`: an element, 2^n numbers

**Result:** The right Moufang defect.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### mul

**In plain words:** Multiplies two elements of the same algebra. You need it to combine two rotations, two split numbers or any two elements.

**Java:** `double[] mul(byte[] sig, double[] a, double[] b)`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
- `a`: an element, 2^n numbers
- `b`: an element, 2^n numbers

**Result:** The product a b.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### norm

**In plain words:** Tells you the squared size of an element. It is the number that you divide by when you invert an element.

**Java:** `double norm(byte[] sig, double[] a)`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
- `a`: an element

**Result:** The norm (unitless).

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### octonionCount

**In plain words:** Counts the integral octonions of norm n.

**Java:** `long octonionCount(long n)`

**Inputs:**
- `n`: the norm, a whole number from 0

**Result:** The number of elements.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### octonionDivRemLeft

**In plain words:** Divides with remainder on the left: a = quotient b + remainder or a = b quotient + remainder as the library defines for the left side, with the remainder of smaller norm than b.

**Java:** `DivRem octonionDivRemLeft(int order, long[] a, long[] b)`

**Inputs:**
- `order`: the order of the integral octonions (a whole number, checked by the library)
- `a`: the dividend: the 8 doubled coordinates of the element (the value 1/2 is the number 1)
- `b`: the divisor, not zero: the 8 doubled coordinates of the element (the value 1/2 is the number 1)

**Result:** The quotient and the remainder.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### octonionDivRemRight

**In plain words:** Divides with remainder on the right: a = quotient b + remainder or a = b quotient + remainder as the library defines for the right side, with the remainder of smaller norm than b.

**Java:** `DivRem octonionDivRemRight(int order, long[] a, long[] b)`

**Inputs:**
- `order`: the order of the integral octonions (a whole number, checked by the library)
- `a`: the dividend: the 8 doubled coordinates of the element (the value 1/2 is the number 1)
- `b`: the divisor, not zero: the 8 doubled coordinates of the element (the value 1/2 is the number 1)

**Result:** The quotient and the remainder.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### octonionForEach

**In plain words:** Lists the integral octonions of norm n. The list is held in memory: the library bounds n.

**Java:** `long[][] octonionForEach(int order, long n)`

**Inputs:**
- `order`: the order of the integral octonions (a whole number, checked by the library)
- `n`: the norm, a whole number from 0

**Result:** The elements, each in the same form.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### octonionNearest

**In plain words:** Gives the integral octonion nearest to a point.

**Java:** `long[] octonionNearest(int order, double[] p)`

**Inputs:**
- `order`: the order of the integral octonions (a whole number, checked by the library)
- `p`: the point: 8 real coordinates (not doubled)

**Result:** The nearest element.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### octonionNearestExact

**In plain words:** Gives the integral octonion nearest to a point with exact rational coordinates, with no rounding.

**Java:** `long[] octonionNearestExact(int order, long[] num, long[] den)`

**Inputs:**
- `order`: the order of the integral octonions (a whole number, checked by the library)
- `num`: the 8 numerators
- `den`: the 8 denominators, each above 0

**Result:** The nearest element.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### octonionNorm

**In plain words:** Gives the norm of a integral octonion, as the library defines it for doubled coordinates.

**Java:** `long octonionNorm(int order, long[] a)`

**Inputs:**
- `order`: the order of the integral octonions (a whole number, checked by the library)
- `a`: the 8 doubled coordinates of the element (the value 1/2 is the number 1)

**Result:** The norm.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### octonionUnit

**In plain words:** Gives a integral octonion of norm 1 by its index.

**Java:** `long[] octonionUnit(int order, int index)`

**Inputs:**
- `order`: the order of the integral octonions (a whole number, checked by the library)
- `index`: the index of the unit, from 0

**Result:** The unit.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### powf

**In plain words:** Raises an element to a real power, such as 0.5 for a square root. You need it for smooth steps between two rotations.

**Java:** `double[] powf(byte[] sig, double[] a, double p)`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
- `a`: an element, 2^n numbers
- `p`: the real power

**Result:** A to the real power p.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### rightMulMatrix

**In plain words:** Gives the matrix that multiplies by `a` on the right.

**Java:** `double[] rightMulMatrix(byte[] sig, double[] a)`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
- `a`: an element, 2^n numbers

**Result:** The matrix, row by row, 4^n numbers.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### sin

**In plain words:** The element sine (radians).

**Java:** `double[] sin(byte[] sig, double[] a)`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
- `a`: an element, 2^n numbers

**Result:** The sine.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### sinh

**In plain words:** The element hyperbolic sine (dimensionless).

**Java:** `double[] sinh(byte[] sig, double[] a)`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
- `a`: an element, 2^n numbers

**Result:** The hyperbolic sine.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### splitCos

**In plain words:** The split-complex cosine (radians) of `z`.

**Java:** `double[] splitCos(double[] z)`

**Inputs:**
- `z`: 2 numbers

**Result:** The cosine.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### splitFromPolar

**In plain words:** Builds a split-complex number from a radius and a rapidity. It is the reverse of `split_polar`.

**Java:** `double[] splitFromPolar(double rho, double phi)`

**Inputs:**
- `rho`: the radius
- `phi`: the hyperbolic angle

**Result:** The split-complex number, 2 numbers.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### splitPolar

**In plain words:** Turns a split-complex number into a radius and a boost size (rapidity). You need it to read how far and how fast something moves.

**Java:** `double[] splitPolar(double[] z)`

**Inputs:**
- `z`: 2 numbers

**Result:** The polar form [rho, phi].

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### splitQuaternionFromMatrix

**In plain words:** Reads a 2 by 2 matrix back as a split quaternion. It is the reverse of `split_quaternion_to_matrix`.

**Java:** `double[] splitQuaternionFromMatrix(double[] m)`

**Inputs:**
- `m`: 4 numbers

**Result:** The split quaternion, 4 numbers.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### splitQuaternionKind

**In plain words:** Tells you what kind the vector part of a split quaternion is: 1 for elliptic, 0 for parabolic (also when the vector part is zero) and -1 for hyperbolic.

**Java:** `int splitQuaternionKind(double[] q)`

**Inputs:**
- `q`: the split quaternion, 4 numbers

**Result:** The kind (unitless).

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### splitQuaternionToMatrix

**In plain words:** Writes a split quaternion as a 2 by 2 matrix. You need it to use matrix tools on split quaternions.

**Java:** `double[] splitQuaternionToMatrix(double[] q)`

**Inputs:**
- `q`: 4 numbers

**Result:** The 4 matrix entries, row by row.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### splitSin

**In plain words:** The split-complex sine (radians) of `z`.

**Java:** `double[] splitSin(double[] z)`

**Inputs:**
- `z`: 2 numbers

**Result:** The sine.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### splitSqrt

**In plain words:** The split-complex square root (unitless) of `z`.

**Java:** `double[] splitSqrt(double[] z)`

**Inputs:**
- `z`: 2 numbers

**Result:** The square root.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### toNullBasis

**In plain words:** Rewrites a split-complex number with two independent parts, one for each light-like direction. In these parts a product is a plain product of two numbers.

**Java:** `double[] toNullBasis(double[] z)`

**Inputs:**
- `z`: 2 numbers

**Result:** The null-basis coordinates.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### trialityIdentityHolds

**In plain words:** Tests the triality identity for a triple and two octonions. The float form.

**Java:** `boolean trialityIdentityHolds(double[] u, double[] x, double[] y)`

**Inputs:**
- `u`: the triple: 24 real numbers
- `x`: the first octonion: 8 real numbers
- `y`: the second octonion: 8 real numbers

**Result:** True when the identity holds.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### trialityIdentityHoldsI64

**In plain words:** Tests the triality identity for a triple and two octonions. The exact (whole numbers) form.

**Java:** `boolean trialityIdentityHoldsI64(long[] u, long[] x, long[] y)`

**Inputs:**
- `u`: the triple: 24 whole numbers
- `x`: the first octonion: 8 whole numbers
- `y`: the second octonion: 8 whole numbers

**Result:** True when the identity holds.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### trialityMatrices

**In plain words:** Gives the three triality matrices of a triple of octonions. The float form.

**Java:** `double[][] trialityMatrices(double[] u)`

**Inputs:**
- `u`: the triple: 24 real numbers

**Result:** 3 matrices, each 64 numbers row by row.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### trialityMatricesI64

**In plain words:** Gives the three triality matrices of a triple of octonions. The exact (whole numbers) form.

**Java:** `long[][] trialityMatricesI64(long[] u)`

**Inputs:**
- `u`: the triple: 24 whole numbers

**Result:** 3 matrices, each 64 numbers row by row.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### twoTermZeroDivisorCount

**In plain words:** Counts the two-term zero divisors of the Cayley-Dickson algebra of dimension 2^levels.

**Java:** `long[] twoTermZeroDivisorCount(int levels)`

**Inputs:**
- `levels`: the number of doublings, at most 6

**Result:** The number of elements and the number of planes, in this order.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### twoTermZeroDivisorPlanes

**In plain words:** Lists the planes of the two-term zero divisors of the Cayley-Dickson algebra of dimension 2^levels.

**Java:** `int[][] twoTermZeroDivisorPlanes(int levels)`

**Inputs:**
- `levels`: the number of doublings, at most 6

**Result:** The planes, each a pair of basis indices.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### twoTermZeroDivisors

**In plain words:** Lists the two-term zero-divisor pairs of the algebra. Each pair is six numbers `[i, j, s, k, l, t]` (dimensionless).

**Java:** `byte[][] twoTermZeroDivisors(byte[] sig)`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)

**Result:** The pairs, each an array of 6 numbers.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### version

**In plain words:** The functions of the library, as static methods over the C library `ricemath_algebras_capi`.  <p>An algebra is given by its gamma values, a `byte[]` of at most 6 entries, each -1, 0 or 1. An element of an algebra with n gamma values is a `double[]` of 2^n numbers. A method throws an {@link AlgebrasException} when the library rejects an input. The methods keep no state, so more than one thread may call them at the same time.  <p>The library is found in this order: the file named by the system property `ricemath.algebras.lib`, the file named by the environment variable `RICEMATH_ALGEBRAS_LIB`, a library packed in the jar, the system library path. / public final class Algebras {     private static final String LIB = "ricemath_algebras_capi";     private static final long DETAIL_SIZE = 208;     private static final Map<String, MethodHandle> HANDLES = new ConcurrentHashMap<>();     private static SymbolLookup lookup;      private Algebras() {}      // ---- loader ----      private static synchronized SymbolLookup lookup() {         if (lookup == null) {             lookup = openLibrary();         }         return lookup;     }      private static SymbolLookup openLibrary() {         String file = System.mapLibraryName(LIB);         String prop = System.getProperty("ricemath.algebras.lib");         String env = System.getenv("RICEMATH_ALGEBRAS_LIB");         for (String path : new String[] {prop, env}) {             if (path != null && !path.isEmpty()) {                 try {                     return SymbolLookup.libraryLookup(Path.of(path), Arena.global());                 } catch (IllegalArgumentException | UnsupportedOperationException e) {                     // Try the next place.                 }             }         }         try (InputStream in = Algebras.class.getResourceAsStream("/com/ricemath/algebras/native/" + file)) {             if (in != null) {                 Path tmp = Files.createTempFile("ricemath-", "-" + file);                 tmp.toFile().deleteOnExit();                 Files.copy(in, tmp, java.nio.file.StandardCopyOption.REPLACE_EXISTING);                 return SymbolLookup.libraryLookup(tmp, Arena.global());             }         } catch (IOException | IllegalArgumentException e) {             // Try the system path.         }         try {             return SymbolLookup.libraryLookup(file, Arena.global());         } catch (IllegalArgumentException e) {             throw new UnsatisfiedLinkError(                     "cannot load the library " + file + ": set the system property ricemath.algebras.lib"                             + " or the environment variable RICEMATH_ALGEBRAS_LIB to the path of " + file);         }     }      // ---- calls ----      private static MethodHandle handle(String name, FunctionDescriptor fd) {         return HANDLES.computeIfAbsent(name + fd, k -> {             MemorySegment sym = lookup().find("rm_algebras_" + name).orElseThrow(                     () -> new UnsatisfiedLinkError("the library has no function rm_algebras_" + name));             return Linker.nativeLinker().downcallHandle(sym, fd);         });     }      private static void call(String name, Arena arena, Object... args) {         MemorySegment detail = arena.allocate(DETAIL_SIZE, 8);         Object[] all = Arrays.copyOf(args, args.length + 1);         all[args.length] = detail;         MemoryLayout[] layouts = new MemoryLayout[all.length];         for (int i = 0; i < all.length; i++) {             Object v = all[i];             layouts[i] = v instanceof Long ? ValueLayout.JAVA_LONG                     : v instanceof Double ? ValueLayout.JAVA_DOUBLE : ValueLayout.ADDRESS;         }         MethodHandle h = handle(name, FunctionDescriptor.of(ValueLayout.JAVA_INT, layouts));         int code;         try {             code = (int) h.invokeWithArguments(all);         } catch (RuntimeException | Error e) {             throw e;         } catch (Throwable t) {             throw new IllegalStateException(t);         }         if (code != 0) {             throw error(code, detail);         }     }      private static AlgebrasException error(int code, MemorySegment d) {         ErrorKind kind = switch (code & 255) {             case 1 -> ErrorKind.INVALID_INPUT;             case 2 -> ErrorKind.NO_VALUE;             case 3 -> ErrorKind.NULL_POINTER;             case 4 -> ErrorKind.PANIC;             default -> ErrorKind.UNKNOWN_ERROR;         };         int set = d.get(ValueLayout.JAVA_INT, 4);         long expected = d.get(ValueLayout.JAVA_LONG, 8);         long found = d.get(ValueLayout.JAVA_LONG, 16);         long index = d.get(ValueLayout.JAVA_LONG, 24);         return new AlgebrasException(                 kind,                 (code >> 8) - 1,                 d.asSlice(48, 32).getString(0),                 d.asSlice(80, 128).getString(0),                 (set & 1) != 0 ? OptionalLong.of(expected) : OptionalLong.empty(),                 (set & 2) != 0 ? OptionalLong.of(found) : OptionalLong.empty(),                 (set & 4) != 0 ? OptionalLong.of(index) : OptionalLong.empty(),                 (set & 8) != 0 ? OptionalDouble.of(d.get(ValueLayout.JAVA_DOUBLE, 32)) : OptionalDouble.empty(),                 (set & 16) != 0 ? OptionalDouble.of(d.get(ValueLayout.JAVA_DOUBLE, 40)) : OptionalDouble.empty());     }      private static AlgebrasException invalid(String field, int position, String reason, long expected, long found) {         return new AlgebrasException(ErrorKind.INVALID_INPUT, position, field, reason, OptionalLong.of(expected),                 OptionalLong.of(found), OptionalLong.empty(), OptionalDouble.empty(), OptionalDouble.empty());     }      private static MemorySegment vec(Arena arena, double[] v) {         MemorySegment s = arena.allocate(Math.max(1L, v.length) * 8L, 8);         MemorySegment.copy(v, 0, s, ValueLayout.JAVA_DOUBLE, 0, v.length);         return s;     }      private static MemorySegment gammas(Arena arena, byte[] g) {         MemorySegment s = arena.allocate(Math.max(1L, g.length), 1);         MemorySegment.copy(g, 0, s, ValueLayout.JAVA_BYTE, 0, g.length);         return s;     }      private static MemorySegment outBuf(Arena arena, long n) {         return arena.allocate(Math.max(1L, n) * 8L, 8);     }      private static double[] read(MemorySegment s, int n) {         return s.asSlice(0, n * 8L).toArray(ValueLayout.JAVA_DOUBLE);     }      private static int dim(byte[] sig) {         return 1 << Math.min(sig.length, 7);     }      private static double[] element(String fn, byte[] sig, int outLen, Double p, double[]... vs) {         try (Arena arena = Arena.ofConfined()) {             Object[] args = new Object[2 + 2 * vs.length + (p == null ? 0 : 1) + 2];             int k = 0;             args[k++] = gammas(arena, sig);             args[k++] = (long) sig.length;             for (double[] v : vs) {                 args[k++] = vec(arena, v);                 args[k++] = (long) v.length;             }             if (p != null) {                 args[k++] = p;             }             MemorySegment out = outBuf(arena, outLen);             args[k++] = out;             args[k] = (long) outLen;             call(fn, arena, args);             return read(out, outLen);         }     }      private static double[] dual(String fn, double[] x, Double p) {         try (Arena arena = Arena.ofConfined()) {             MemorySegment out = outBuf(arena, 2);             if (p == null) {                 call(fn, arena, vec(arena, x), (long) x.length, out, 2L);             } else {                 call(fn, arena, vec(arena, x), (long) x.length, p, out, 2L);             }             return read(out, 2);         }     }      private static void length(String name, int position, double[] v, int n) {         if (v.length != n) {             throw invalid(name, position, "the length must be " + n, n, v.length);         }     }      private static double[] fixed(String fn, int outLen, String[] names, int[] lens, double[]... vs) {         try (Arena arena = Arena.ofConfined()) {             Object[] args = new Object[vs.length + 1];             for (int i = 0; i < vs.length; i++) {                 length(names[i], i, vs[i], lens[i]);                 args[i] = vec(arena, vs[i]);             }             MemorySegment out = outBuf(arena, outLen);             args[vs.length] = out;             call(fn, arena, args);             return read(out, outLen);         }     }      private static boolean property(String fn, byte[] sig, double[]... vs) {         try (Arena arena = Arena.ofConfined()) {             Object[] args = new Object[2 + 2 * vs.length + 1];             int k = 0;             args[k++] = gammas(arena, sig);             args[k++] = (long) sig.length;             for (double[] v : vs) {                 args[k++] = vec(arena, v);                 args[k++] = (long) v.length;             }             MemorySegment out = arena.allocate(4, 4);             args[k] = out;             call(fn, arena, args);             return out.get(ValueLayout.JAVA_INT, 0) != 0;         }     }      // ---- hand-written functions ----      /** Gives the version of the C library.

**Java:** `String version()`

**Result:** The version text.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### zeroDivisorFromOctonions

**In plain words:** Builds the zero divisor of dimension 16 from two octonions.

**Java:** `double[] zeroDivisorFromOctonions(double[] a, double[] b)`

**Inputs:**
- `a`: the first octonion: 8 numbers
- `b`: the second octonion: 8 numbers

**Result:** The zero divisor: 16 numbers.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### zeroDivisorWorkLen

**In plain words:** Gives the size of the work array that the zero-divisor tests need.

**Java:** `long zeroDivisorWorkLen(int levels)`

**Inputs:**
- `levels`: the number of gamma values, at most 6

**Result:** The number of entries.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### Exact division, determinant and uncertain quotient

These methods give the nine functions `associatorExact`, `inverseExact`, `divRightExact`, `divLeftExact`, `zeroDivisorQuartic`, `leftDeterminant`, `divRightU`, `divLeftU` and `evaluateU`.

- An exact element is a `Ratio[]` of 2^n fractions. A `Ratio` holds a numerator and a denominator of 128 bits at most; a larger part throws `AlgebrasException`.
- `inverseExact`, `divRightExact` and `divLeftExact` throw `AlgebrasException` with the kind `NO_VALUE` when the norm of the divisor is 0.
- `zeroDivisorQuartic` and `leftDeterminant` take a sedenion of 16 fractions. Another length throws `INVALID_INPUT`.
- `divRightU`, `divLeftU` and `evaluateU` take covariances of 4^n numbers, row by row, and return the value and its covariance as a `double[][]`.
- `evaluateU` has no callback, so an error in a callback cannot cross the C call.

## Rotations, intervals, exact values and tables

These methods call the functions of `ricemath_algebras_exact.h`. A length that is not right gives an `AlgebrasException` of the kind `INVALID_INPUT` with the name of the argument.

- `rotate(q, v)`, `rotationToMatrix(q)`, `fromAxisAngle(axis, angle)`, `angleBetween(a, b)` and `slerp(a, b, t)` work with a quaternion `[w, x, y, z]`.
- `rotateU`, `composeU`, `inverseRotationU` and `mulU` are the forms with an uncertainty (`rm_algebras_rotate_u`, `rm_algebras_compose_u`, `rm_algebras_inverse_rotation_u` and `rm_algebras_mul_u`). Each gives the value and the covariance as `double[][]`.
- `splitOctonionMul(a, b)` is the fast product of two split octonions.
- `intervalMul(sig, a, b)` and `intervalNorm(sig, a)` take an element as an array of intervals `[lo, hi]` and give the bounds.
- `bigRatioQuotient(x, y)` divides two big fractions that are written as text; a zero divisor gives `NO_VALUE`. `ratioInverse(num, den)` gives the exact inverse of a fraction (`BigInteger`, 127 bits at most); zero gives `NO_VALUE`.
- `tableProduct(table, i, j)` gives the sign and the index of the product of two basis elements of the octonions (`rm_algebras_octonion_table_product`).

## Release notes

### Unreleased

- The Java binding calls the C library with the Foreign Function and Memory API.
- It has a method for each function of the C library, one error class and the loader described above.

See the [full release notes](https://github.com/ricemath/ricemath-algebras/blob/main/CHANGELOG.md).
The binding version follows the version of the C library.

## Help

Report a problem on the [issues page](https://github.com/ricemath/ricemath-algebras/issues).
The source of this binding is in the [java folder](https://github.com/ricemath/ricemath-algebras/tree/main/java).

## Technical notes

The tests are plain Java programs. They replay results of the C library, check the error values,
check that every function of the header has a method, and call the methods from 4 threads.
They run with `--enable-native-access=ALL-UNNAMED`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-algebras/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-algebras/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
