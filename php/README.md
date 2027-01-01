# algebras

**Languages:** [Rust](https://github.com/ricemath/ricemath-algebras/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-algebras/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-algebras/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-algebras/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-algebras/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-algebras/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-algebras/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-algebras/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#ada) | [Kotlin](https://github.com/ricemath/ricemath-algebras/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-algebras/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-algebras/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-algebras/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-algebras/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-algebras/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-algebras/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-algebras/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-algebras/blob/main/vb/README.md)

This library does arithmetic with quaternions, octonions, sedenions and other numbers that have more than one part.

- A complex number has 2 parts, a quaternion has 4, an octonion has 8 and a sedenion has 16.
- You use such numbers to describe turns in space, motion in space-time and slopes of curves.
- A game maker uses quaternions to turn a 3D model without a flip.
- A physicist uses split-complex numbers to add speeds that are near the speed of light.
- A programmer uses dual numbers to get the exact slope of a formula.
- The library gives you the product, the inverse, the exponential and more for all these numbers.

The package `ricemath/algebras` gives PHP programs the same functions as the C library.
It uses the FFI extension of PHP. It needs no other package.
The namespace is `RiceMath\Algebras`. Every method is a `static` method of the class `Algebras`.

## Install

Install version 0.1.2 with Composer:

```sh
composer require ricemath/algebras:0.1.2
```

If the registry does not have this version, build it from the source:

```sh
git clone https://github.com/ricemath/ricemath-algebras
cd ricemath-algebras
cargo build --release -p ricemath-algebras-capi
```

Copy the folder `php/` to your project, for example to `libs/ricemath-algebras/`.
Then add a Composer path repository to the `composer.json` of your project and require the package:

```json
{
    "repositories": [{"type": "path", "url": "libs/ricemath-algebras"}],
    "require": {"ricemath/algebras": "*"}
}
```

Without Composer, use `require 'libs/ricemath-algebras/src/autoload.php';`.

Use PHP 8.2 or later with the extension `ffi`. The package runs on PHP 8.2 to 8.5 and gives no notice at `error_reporting(E_ALL)`.
The package finds the C library `ricemath_algebras_capi` in this order:

1. The file named by the environment variable `RICEMATH_ALGEBRAS_LIB`.
2. The folder `lib/` of the package (copy the built library there).
3. The system search of the operating system.

On Linux the file is `libricemath_algebras_capi.so`. On macOS it is `libricemath_algebras_capi.dylib`.
On Windows it is `ricemath_algebras_capi.dll`.
If no way works, the exception names each place that was tried.

### The setting ffi.enable

The setting `ffi.enable` has the default `preload`. With this default the FFI works only in a program that you start from the command line when it is set to `1`, and in a web server only for a preloaded file.

- Command line: run `php -d ffi.enable=1 program.php`.
- Web server (FPM or Apache): set `ffi.enable=preload` in `php.ini`, and set `opcache.preload` to a file that loads the package, for example a file that does `require 'libs/ricemath-algebras/src/autoload.php';` and then calls `\RiceMath\Algebras\Runtime::ffi();`. A request program can then use the package. `ffi.enable=1` is not safe for a web server that runs code of other users.

## Quick start

An algebra is chosen by its signature, an array of up to six values from -1, 0 and 1.
The signature `[-1]` is the complex numbers. An empty array is the real numbers.
An element is an array of `float` with the real part first.
This complete program multiplies two complex numbers and then shows an error.

```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use RiceMath\Algebras\Algebras;
use RiceMath\Algebras\AlgebrasException;

$complex = [-1];
$product = Algebras::mul($complex, [1.0, 2.0], [3.0, 4.0]);
echo '(1 + 2i)(3 + 4i) = ', json_encode($product), "\n";
try {
    Algebras::inverse($complex, [0.0, 0.0]);
} catch (AlgebrasException $e) {
    echo 'kind: ', $e->kind->name, "\n";
    echo 'message: ', $e->getMessage(), "\n";
}
```

```text
(1 + 2i)(3 + 4i) = [-5,10]
kind: NoValue
message: NoValue: the element is 0
```

## Errors

A call that the library rejects throws `AlgebrasException`. The property `kind` is an `ErrorKind`:

- `InvalidInput`: an input is wrong, for example a wrong length, NaN or infinity.
- `NoValue`: the inputs are valid but the result does not exist, for example the inverse of zero.
- `NullPointer`: an argument of the C library is null.
- `Panic`: the library had an internal error.
- `UnknownError`: an error kind that this version does not know.

The properties `argumentPosition`, `field` and `reason` say which argument is at fault and why.
The properties `expected`, `found`, `index`, `expectedValue` and `foundValue` give numbers when the library has them, and are `null` when it has not.
A status code of the C library is never given as a number. The program does not stop on an error.
The package also checks the length of an array that has a fixed length before the call, and throws `InvalidInput` with the name of the argument.

## Functions

An element is an array of `float` with the real part first.
A signature is an array of up to six `int` values from -1, 0 and 1.
Numbers have no physical unit unless the table says so. An angle is in radians.
A dual number `[a, b]` stores a value and a slope.
An integral quaternion or octonion is an array of `int` of doubled coordinates (4 or 8 numbers; the value 1/2 is the number 1).
A matrix of 8 by 8 is an array of 64 numbers, row by row.
A side is the text `"left"` or `"right"`.
An interval is an array `[lo, hi]`, and a list of intervals is an array of such pairs.
A method that gives more than one result returns an `Outputs` object. Read a result with `get('name')`, where the name is the name of the output argument of the C function.
The C library has only the `double` form of each function. The functions of large dimension also have a `float` form: their methods end with `F32` and use 32-bit numbers.
The `float` form and the `double` form share the line of the table when the name is the same except for `F32`.

### Results with a standard deviation

A method with the ending `U` (for example `mulU`) takes the covariance matrix of each input and returns an `Outputs` object. The result `out` is the value. The result `cov_out` is the covariance matrix, row by row, with the unit of the value squared. The standard deviation of the part `i` is the square root of `cov_out[i * dim + i]`, where `dim` is the number of parts of the element. A method of the rotation family takes a covariance of 3 by 3 numbers, in radians squared.
The methods for intervals take and give `[lo, hi]` pairs. The true value is inside the interval.

### The table of the functions

Each line has the method, its inputs, its result and its unit. Each function of the C library has a line. The headers have no `bulk` or `batch` call now; the generator adds a line for each one that comes.

<!-- function table: begin -->

| Method | Inputs | Result | Unit |
| --- | --- | --- | --- |
| `errorKind` | `$code` | `int` | none |
| `errorKindName` | `$code` | `string` | none |
| `version` | `none` | `string` | none |
| `basisProduct` | `$gammas, $i, $j` | `Outputs` | none |
| `mul` | `$sig, $a, $b` | `array` | none |
| `conj` | `$sig, $a` | `array` | none |
| `inverse` | `$sig, $a` | `array` | none |
| `divRight` | `$sig, $a, $b` | `array` | none |
| `divLeft` | `$sig, $a, $b` | `array` | none |
| `commutator` | `$sig, $a, $b` | `array` | none |
| `associator` | `$sig, $a, $b, $c` | `array` | none |
| `moufangLeft` | `$sig, $x, $y, $z` | `array` | none |
| `moufangRight` | `$sig, $x, $y, $z` | `array` | none |
| `moufangMiddle` | `$sig, $x, $y, $z` | `array` | none |
| `norm` | `$sig, $a` | `float` | none |
| `dualSin` | `$x` | `array` | none |
| `dualCos` | `$x` | `array` | none |
| `dualTan` | `$x` | `array` | none |
| `dualSinh` | `$x` | `array` | none |
| `dualCosh` | `$x` | `array` | none |
| `dualTanh` | `$x` | `array` | none |
| `dualAtan` | `$x` | `array` | none |
| `dualSqrt` | `$x` | `array` | none |
| `dualPowf` | `$x, $p` | `array` | none |
| `dualAsin` | `$x` | `array` | none |
| `dualAcos` | `$x` | `array` | none |
| `dualAsinh` | `$x` | `array` | none |
| `dualAcosh` | `$x` | `array` | none |
| `dualAtanh` | `$x` | `array` | none |
| `dualExpM1` | `$x` | `array` | none |
| `dualLn1p` | `$x` | `array` | none |
| `exp` | `$sig, $a` | `array` | none |
| `ln` | `$sig, $a` | `array` | none |
| `powf` | `$sig, $a, $p` | `array` | none |
| `sin` | `$sig, $a` | `array` | radians |
| `cos` | `$sig, $a` | `array` | radians |
| `sinh` | `$sig, $a` | `array` | none |
| `cosh` | `$sig, $a` | `array` | none |
| `leftMulMatrix` | `$sig, $a` | `array` | none |
| `rightMulMatrix` | `$sig, $a` | `array` | none |
| `cross7` | `$u, $v` | `array` | none |
| `isZeroDivisorPair` | `$sig, $a, $b` | `bool` | none |
| `isCommutative` | `$sig` | `bool` | none |
| `isAssociative` | `$sig` | `bool` | none |
| `isAlternative` | `$sig` | `bool` | none |
| `isFlexible` | `$sig` | `bool` | none |
| `isComposition` | `$sig` | `bool` | none |
| `splitPolar` | `$z` | `array` | none |
| `toNullBasis` | `$z` | `array` | none |
| `fromNullBasis` | `$p` | `array` | none |
| `splitSqrt` | `$z` | `array` | none |
| `splitSin` | `$z` | `array` | radians |
| `splitCos` | `$z` | `array` | radians |
| `splitQuaternionToMatrix` | `$q` | `array` | none |
| `splitQuaternionFromMatrix` | `$m` | `array` | none |
| `splitFromPolar` | `$rho, $phi` | `array` | none |
| `splitQuaternionKind` | `$q` | `int` | none |
| `intervalMul` | `$sig, $a, $b` | `array` | product of the units |
| `intervalInverse` | `$sig, $a` | `array` | inverse of the unit of a |
| `intervalNorm` | `$sig, $a` | `array` | square of the unit of a |
| `bracketingLength` | `$n` | `int` | none |
| `checkExpression` | `$steps, $input_count` | `int` | none |
| `leftBracketing` | `$n` | `Outputs` | none |
| `rightBracketing` | `$n` | `Outputs` | none |
| `balancedBracketing` | `$n` | `Outputs` | none |
| `bracketingCount` | `$n` | `int` | none |
| `conjInterval` | `$sig, $a` | `array` | none |
| `associatorInterval` | `$sig, $a, $b, $c` | `array` | none |
| `evaluateInterval` | `$sig, $steps, $inputs, $input_count` | `array` | none |
| `productAllOrdersInterval` | `$sig, $factors, $factor_count` | `array` | none |
| `quaternionMul` | `$a, $b` | `array` | none |
| `octonionMul` | `$a, $b` | `array` | none |
| `splitOctonionMul` | `$a, $b` | `array` | none |
| `rotate` | `$q, $v` | `array` | none |
| `rotationToMatrix` | `$q` | `array` | none |
| `fromAxisAngle` | `$axis, $angle` | `array` | none |
| `angleBetween` | `$a, $b` | `float` | none |
| `slerp` | `$a, $b, $t` | `array` | none |
| `rotateU` | `$q, $cq, $v, $cv` | `Outputs` | none |
| `composeU` | `$a, $ca, $b, $cb` | `Outputs` | none |
| `inverseRotationU` | `$q, $cq` | `Outputs` | none |
| `rotationFromMatrix` | `$matrix` | `array` | radians |
| `toAxisAngle` | `$q` | `Outputs` | none |
| `fromRotationVector` | `$vector` | `array` | none |
| `toRotationVector` | `$q` | `array` | none |
| `fromEuler` | `$angles, $order` | `array` | none |
| `toEuler` | `$q, $order` | `Outputs` | none |
| `meanRotation` | `$quaternions, $weights, $n` | `array` | none |
| `mulU` | `$sig, $a, $cov_a, $b, $cov_b` | `Outputs` | none |
| `divRightU` | `$sig, $a, $cov_a, $b, $cov_b` | `Outputs` | none |
| `divLeftU` | `$sig, $a, $cov_a, $b, $cov_b` | `Outputs` | none |
| `evaluateU` | `$sig, $steps, $inputs, $covs, $input_count` | `Outputs` | none |
| `octonionTableProduct` | `$table, $i, $j` | `Outputs` | none |
| `largeWorkLen` | `$n` | `int` | none |
| `mulLarge` | `$gammas, $a, $b` | `array` | none |
| `mulLargeF32` | `$gammas, $a, $b` | `array` | none |
| `mulLargeFast` | `$gammas, $a, $b` | `array` | none |
| `mulLargeFastF32` | `$gammas, $a, $b` | `array` | none |
| `mulLargeDirect` | `$gammas, $a, $b` | `array` | none |
| `mulLargeDirectF32` | `$gammas, $a, $b` | `array` | none |
| `conjLarge` | `$gammas, $a` | `array` | none |
| `conjLargeF32` | `$gammas, $a` | `array` | none |
| `normLarge` | `$gammas, $a` | `float` | none |
| `normLargeF32` | `$gammas, $a` | `float` | none |
| `largeFastMultiplicationCount` | `$gammas` | `int` | none |
| `largeMultiplicationCount` | `$gammas` | `int` | none |
| `isHurwitz` | `$x` | `bool` | none |
| `isIntegralOctonion` | `$order, $x` | `bool` | none |
| `hurwitzMul` | `$a, $b` | `array` | none |
| `hurwitzNorm` | `$a` | `int` | none |
| `integralOctonionMul` | `$order, $a, $b` | `array` | none |
| `octonionNorm` | `$order, $a` | `int` | none |
| `hurwitzCount` | `$n` | `int` | none |
| `octonionCount` | `$n` | `int` | none |
| `hurwitzUnit` | `$index` | `array` | none |
| `octonionUnit` | `$order, $index` | `array` | none |
| `hurwitzNearest` | `$p` | `array` | none |
| `hurwitzNearestExact` | `$num, $den` | `array` | none |
| `octonionNearest` | `$order, $p` | `array` | none |
| `octonionNearestExact` | `$order, $num, $den` | `array` | none |
| `hurwitzDivRemRight` | `$a, $b` | `Outputs` | none |
| `hurwitzDivRemLeft` | `$a, $b` | `Outputs` | none |
| `octonionDivRemRight` | `$order, $a, $b` | `Outputs` | none |
| `octonionDivRemLeft` | `$order, $a, $b` | `Outputs` | none |
| `zeroDivisorWorkLen` | `$levels` | `int` | none |
| `isZeroDivisorIn` | `$sig, $side, $v` | `bool` | none |
| `isZeroDivisorFloatIn` | `$sig, $side, $v` | `bool` | none |
| `twoTermZeroDivisorCount` | `$levels` | `Outputs` | none |
| `annihilatorAngles` | `$v, $u` | `array` | none |
| `zeroDivisorFromOctonions` | `$a, $b` | `array` | none |
| `derivationMatrix` | `$a, $b` | `array` | none |
| `isDerivation` | `$m` | `bool` | none |
| `isAutomorphism` | `$m` | `bool` | none |
| `derivationBasis` | `none` | `array` | none |
| `automorphismFromTriple` | `$u` | `array` | none |
| `trialityMatrices` | `$u` | `array` | none |
| `trialityIdentityHolds` | `$u, $x, $y` | `bool` | none |
| `derivationMatrixI64` | `$a, $b` | `int` | none |
| `isDerivationI64` | `$m` | `bool` | none |
| `isAutomorphismI64` | `$m` | `bool` | none |
| `derivationBasisI64` | `none` | `int` | none |
| `automorphismFromTripleI64` | `$u` | `int` | none |
| `trialityMatricesI64` | `$u` | `int` | none |
| `trialityIdentityHoldsI64` | `$u, $x, $y` | `int` | none |
| `derivationDefect` | `$m` | `float` | none |
| `automorphismDefect` | `$m` | `float` | none |
| `automorphismFromTripleFloat` | `$u, $tol` | `array` | none |
| `expDerivation` | `$d` | `Outputs` | none |

<!-- function table: end -->

### Functions without a PHP method

These functions of the C library have no PHP method. The file `php/not-in-this-package.tsv` gives the reason for each one.

- The functions of the exact fraction: PHP cannot declare the 128-bit integers of the fraction.
- `hurwitzForEach` and `octonionForEach` call a function for each element. Use `hurwitzCount` and `hurwitzUnit`.
- `annihilatorIn`, `annihilatorFloatIn`, `twoTermZeroDivisors`, `twoTermZeroDivisorPlanes`, `bigRatioNormalize` and `bigRatioQuotient` give a result of a size that is known only after the call.
- `nextBracketing` changes its input.

### The plain words of each function

<!-- plain words: begin -->

### angleBetween

**In plain words:** Gives the smallest angle between two rotations.

### annihilatorAngles

**In plain words:** Measures how far the killed spaces of two sedenion zero divisors are from each other. You need it to compare two zero divisors.

### associator

**In plain words:** Tells you how much the grouping of three elements changes their product. The answer is zero when grouping does not matter.

### associatorInterval

**In plain words:** Gives a sure bound for `(a b) c - a (b c)` of three elements that are given as intervals. You need it to see how far the grouping of a product matters.

### automorphismDefect

**In plain words:** Measures how far a float matrix is from an automorphism.

### automorphismFromTriple

**In plain words:** Makes the automorphism that sends `e_1`, `e_2`, `e_4` to a basic triple `u1`, `u2`, `u3`.

### automorphismFromTripleFloat

**In plain words:** Makes the automorphism of a basic triple, for floats, with a tolerance.

### balancedBracketing

**In plain words:** Writes a grouping that splits the factors in halves at every level. You need it for a product tree that is as flat as possible.

### basisProduct

**In plain words:** Tells you what you get when you multiply two basic building blocks of an algebra. You need it when you build your own products from the blocks.

### bracketingCount

**In plain words:** Tells how many groupings a product of `n` factors has. You need it to know how long a walk over all groupings is.

### checkExpression

**In plain words:** Checks an expression and tells how big a stack it needs. You need it before you run `evaluate`.

### commutator

**In plain words:** Tells you how much the order of two elements changes their product. The answer is zero when order does not matter.

### composeU

**In plain words:** Multiplies two rotations and gives the uncertainty of the product.

### conj

**In plain words:** Flips the sign of every part of an element except its real part. You need it to find the partner that gives the squared size of an element.

### conjInterval

**In plain words:** Gives the conjugate of an element that is given as intervals. You need it to build an inverse with a sure bound.

### conjLarge

**In plain words:** Gives the conjugate of an element with 2 to 4096 parts. The first part stays and the others change sign.

### cos

**In plain words:** Gives the cosine of an element of any algebra with a quadratic relation.

### cosh

**In plain words:** Gives the hyperbolic cosine of an element.

### cross7

**In plain words:** Gives a vector at a right angle to two vectors in seven dimensions. You need it for the 7D cross product of the octonions.

### derivationBasis

**In plain words:** Gives 14 derivations that span all derivations of the octonions.

### derivationDefect

**In plain words:** Measures how far a float matrix is from a derivation.

### derivationMatrix

**In plain words:** Makes a derivation of the octonions from two octonions. You need it to build an element of the Lie algebra of G2.

### divLeft

**In plain words:** Divides `a` by `b` when `b` stands on the left. You need it to solve `b * x = a`.

### divLeftU

**In plain words:** Divides one element by another from the left and tells how uncertain the quotient is.

### divRight

**In plain words:** Divides `a` by `b` when `b` stands on the right. You need it to solve `x * b = a`.

### divRightU

**In plain words:** Divides one element by another from the right and tells how uncertain the quotient is.

### dualAcos

**In plain words:** Gives the inverse cosine of a dual number, with its exact slope.

### dualAcosh

**In plain words:** Gives the inverse hyperbolic cosine of a dual number, with its exact slope.

### dualAsin

**In plain words:** Gives the inverse sine of a dual number, with its exact slope.

### dualAsinh

**In plain words:** Gives the inverse hyperbolic sine of a dual number, with its exact slope.

### dualAtan

**In plain words:** Gives the angle whose tangent is the number, and its slope.

### dualAtanh

**In plain words:** Gives the inverse hyperbolic tangent of a dual number, with its exact slope.

### dualCos

**In plain words:** Gives the cosine of a number and its slope.

### dualCosh

**In plain words:** Gives the hyperbolic cosine of a number and its slope.

### dualPowf

**In plain words:** Raises a positive number to a real power and gives its slope. Use it when the power is not a whole number.

### dualSin

**In plain words:** Gives the sine of a number and its slope. Use it when you need the sine and its derivative in one call.

### dualSinh

**In plain words:** Gives the hyperbolic sine of a number and its slope.

### dualSqrt

**In plain words:** Gives the square root of a number and its slope. Use it for a positive value only.

### dualTan

**In plain words:** Gives the tangent of a number and its slope.

### dualTanh

**In plain words:** Gives the hyperbolic tangent of a number and its slope.

### evaluateInterval

**In plain words:** Works out an expression on intervals and gives a sure bound for the result. You need it to bound a whole formula with your own brackets.

### evaluateU

**In plain words:** Works out a whole expression and tells how uncertain the result is. You need it for a formula where one input occurs more than once.

### exp

**In plain words:** Gives `e` raised to an element. You need it to turn a small rotation or boost into a full one.

### expDerivation

**In plain words:** Turns a derivation into an automorphism with the matrix exponential, and gives the error of the result.

### fromAxisAngle

**In plain words:** Makes a rotation from an axis and an angle.

### fromEuler

**In plain words:** Makes a rotation from three Euler angles.

### fromNullBasis

**In plain words:** Turns the two light-like parts back into the usual two parts. It is the reverse of `to_null_basis`.

### fromRotationVector

**In plain words:** Makes a rotation from a rotation vector.

### hurwitzCount

**In plain words:** Counts the Hurwitz quaternions of one norm.

### hurwitzDivRemLeft

**In plain words:** Divides one Hurwitz quaternion by another from the left and gives a quotient and a remainder.

### hurwitzDivRemRight

**In plain words:** Divides one Hurwitz quaternion by another and gives a quotient and a remainder.

### hurwitzMul

**In plain words:** Multiplies two Hurwitz quaternions and gives a Hurwitz quaternion. You need it to stay inside the integral set.

### hurwitzNearest

**In plain words:** Finds the Hurwitz quaternion that is nearest to a float point.

### hurwitzNearestExact

**In plain words:** Finds the Hurwitz quaternion that is nearest to an exact point of fractions.

### hurwitzNorm

**In plain words:** Gives the norm of a Hurwitz quaternion as a whole number.

### hurwitzUnit

**In plain words:** Gives one of the 24 Hurwitz units by its number.

### integralOctonionMul

**In plain words:** Multiplies two integral octonions of one order.

### inverse

**In plain words:** Tells you the element that undoes `a`, the same as 1 divided by `a`. You need it to solve `a * x = 1`.

### inverseRotationU

**In plain words:** Inverts a rotation and gives the uncertainty of the inverse.

### isAlternative

**In plain words:** Tells you if regrouping a product that repeats one element is safe in this algebra. The octonions pass; the sedenions do not.

### isAssociative

**In plain words:** Tells you if the grouping of a product never matters in this algebra. The quaternions pass; the octonions do not.

### isAutomorphism

**In plain words:** Tells you, exactly, if a matrix keeps octonion products.

### isCommutative

**In plain words:** Tells you if the order of a product never matters in this algebra. The real and complex numbers pass; the quaternions do not.

### isComposition

**In plain words:** Tells you if the size of a product always equals the product of the sizes in this algebra. You need it to know if the algebra keeps sizes under products.

### isDerivation

**In plain words:** Tells you, exactly, if a matrix is a derivation of the octonions.

### isFlexible

**In plain words:** Tells you if `(a*b)*a` equals `a*(b*a)` in this algebra.

### isHurwitz

**In plain words:** Tells you if four numbers are a Hurwitz quaternion. You need it to check a value before you use it.

### isIntegralOctonion

**In plain words:** Tells you if eight numbers are an integral octonion of a given order.

### isZeroDivisorFloatIn

**In plain words:** Tells you if a float element is a zero divisor, with three answers: yes, no or unknown. You need it when the numbers are not exact.

### isZeroDivisorIn

**In plain words:** Tells you, exactly, if an element is a zero divisor in an algebra of any size. You need it for algebras with more than 16 parts.

### isZeroDivisorPair

**In plain words:** Tells you if two elements that are not zero multiply to zero. You need it to check a pair you found.

### largeFastMultiplicationCount

**In plain words:** Counts the multiplications of the parts that [mul_large_fast](#mul_large_fast) does. You need it to plan the work.

### largeMultiplicationCount

**In plain words:** Counts the multiplications of the parts that [mul_large](#mul_large) does.

### largeWorkLen

**In plain words:** Gives the scratch room that the fast products of large elements need. You need it before you call [mul_large](#mul_large).

### leftBracketing

**In plain words:** Writes the steps of `((x0 x1) x2) ...` for `n` factors. You need it for the grouping that multiplies the running product by the next factor.

### leftMulMatrix

**In plain words:** Gives the matrix that multiplies by `a` on the left. You need it to run a product as a matrix by vector product.

### ln

**In plain words:** Gives the natural logarithm of an element, the opposite of `exp`. You need it to find the rotation or boost that leads to an element.

### meanRotation

**In plain words:** Gives the weighted mean of some rotations.

### moufangLeft

**In plain words:** Measures how far three elements are from the left Moufang identity.

### moufangMiddle

**In plain words:** Measures how far three elements are from the middle Moufang identity.

### moufangRight

**In plain words:** Measures how far three elements are from the right Moufang identity.

### mul

**In plain words:** Multiplies two elements of the same algebra. You need it to combine two rotations, two split numbers or any two elements.

### mulLarge

**In plain words:** Multiplies two elements with 2 to 4096 parts in about N log N steps. You need it when the general product is too slow for your dimension.

### mulLargeDirect

**In plain words:** Multiplies two elements with the sum over all pairs of parts. You need it as the plain reference for the fast products.

### mulLargeFast

**In plain words:** Multiplies like [mul_large](#mul_large), but always with the fast method. You need it to compare the two methods.

### mulU

**In plain words:** Multiplies two elements and tells how uncertain the product is. You need it for the error of a product.

### norm

**In plain words:** Tells you the squared size of an element. It is the number that you divide by when you invert an element.

### normLarge

**In plain words:** Gives the norm of an element with 2 to 4096 parts, one number.

### octonionCount

**In plain words:** Counts the integral octonions of one norm.

### octonionDivRemLeft

**In plain words:** Divides one integral octonion by another from the left and gives a quotient and a remainder.

### octonionDivRemRight

**In plain words:** Divides one integral octonion by another and gives a quotient and a remainder.

### octonionMul

**In plain words:** Multiplies two octonions with 48 multiplications. You need it when you want a short fixed formula for the octonion product.

### octonionNearest

**In plain words:** Finds the integral octonion of one order that is nearest to a float point.

### octonionNearestExact

**In plain words:** Finds the integral octonion of one order that is nearest to an exact point.

### octonionNorm

**In plain words:** Gives the norm of an integral octonion as a whole number.

### octonionUnit

**In plain words:** Gives one of the 240 integral octonion units of an order by its number.

### powf

**In plain words:** Raises an element to a real power, such as 0.5 for a square root. You need it for smooth steps between two rotations.

### productAllOrdersInterval

**In plain words:** Gives one sure bound that holds for every bracketing of a product of `n` factors. You need it when you do not know how the product will be grouped.

### quaternionMul

**In plain words:** Multiplies two quaternions with 12 multiplications. You need it when you want a short fixed formula for the quaternion product.

### rightBracketing

**In plain words:** Writes the steps of `x0 (x1 (x2 ...))` for `n` factors. You need it as the first grouping when you walk over all groupings.

### rightMulMatrix

**In plain words:** Gives the matrix that multiplies by `a` on the right.

### rotate

**In plain words:** Turns a vector by a quaternion. You need it to move a point of a 3D model.

### rotateU

**In plain words:** Turns a vector and gives the uncertainty of the result.

### rotationFromMatrix

**In plain words:** Turns a rotation matrix into a quaternion.

### rotationToMatrix

**In plain words:** Turns a quaternion into a 3 by 3 rotation matrix.

### sin

**In plain words:** Gives the sine of an element of any algebra with a quadratic relation.

### sinh

**In plain words:** Gives the hyperbolic sine of an element.

### slerp

**In plain words:** Moves smoothly from one rotation to another. You need it to make a turn in steps.

### splitCos

**In plain words:** Gives the cosine of a split-complex number.

### splitFromPolar

**In plain words:** Builds a split-complex number from a radius and a rapidity. It is the reverse of `split_polar`.

### splitOctonionMul

**In plain words:** Multiplies two split octonions with 48 multiplications.

### splitPolar

**In plain words:** Turns a split-complex number into a radius and a boost size (rapidity). You need it to read how far and how fast something moves.

### splitQuaternionFromMatrix

**In plain words:** Reads a 2 by 2 matrix back as a split quaternion. It is the reverse of `split_quaternion_to_matrix`.

### splitQuaternionKind

**In plain words:** Tells you what kind the vector part of a split quaternion is: 1 for elliptic, 0 for parabolic (also when the vector part is zero) and -1 for hyperbolic.

### splitQuaternionToMatrix

**In plain words:** Writes a split quaternion as a 2 by 2 matrix. You need it to use matrix tools on split quaternions.

### splitSin

**In plain words:** Gives the sine of a split-complex number.

### splitSqrt

**In plain words:** Gives the square root of a split-complex number, also on the null lines.

### toAxisAngle

**In plain words:** Reads the axis and the angle of a rotation.

### toEuler

**In plain words:** Reads three Euler angles of a rotation, and tells you if it is at a gimbal lock.

### toNullBasis

**In plain words:** Rewrites a split-complex number with two independent parts, one for each light-like direction. In these parts a product is a plain product of two numbers.

### toRotationVector

**In plain words:** Reads the rotation vector of a rotation.

### trialityIdentityHolds

**In plain words:** Tests the identity `u (x y) u = (u x)(y u)` for three octonions.

### trialityMatrices

**In plain words:** Gives three matrices of a unit octonion `u`: left product `L`, right product `R` and `B`.

### twoTermZeroDivisorCount

**In plain words:** Counts the zero divisors of the form `e_i + e_j` or `e_i - e_j` that kill another such element. You need it to learn how many there are.

### zeroDivisorFromOctonions

**In plain words:** Builds a sedenion zero divisor from two octonions at right angles. You need it to make zero divisors on purpose.

### zeroDivisorWorkLen

**In plain words:** Tells you how much work space the `_in` zero divisor functions need. You need it to size the `work` list.

Not in this language: algebraic, annihilator, annihilatorfloat, annihilatorfloatin, annihilatorin, associatorexact, basissign, bigratio, conjexact, divleftexact, divrightexact, evaluate, evaluateuworklen, exact, expu, fraction, fractioninverse, hurwitzforeach, interval, inverseexact, inverseinterval, inverseu, iszero, iszerodivisor, iszerodivisorfloat, leftdeterminant, lnu, mulexact, mulinterval, nextbracketing, normexact, norminterval, normu, numberfield, octonionforeach, octoniontable, parseexpression, splitoctonionmul28, splitoctonionmul28counted, stddevs, step, surd, twotermzerodivisorplanes, twotermzerodivisors, uncertainty, writeexpression, zerodivisorplanes, zerodivisorquartic

<!-- plain words: end -->

## Release notes

No release yet.

## Technical notes

The tests are plain PHP programs in `php/tests/`. They replay the results of the C library (`tests/fixtures/values.tsv`), check the error values, check that every function of the headers has a method or a reason, check the loader, and run the example of this page.
The files `php/src/declarations.h` and `php/src/Algebras.php` are made by `tools/gen_php.py` from the headers. Do not edit them.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-algebras/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-algebras/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
