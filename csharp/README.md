# algebras

**Languages:** [Rust](https://github.com/ricemath/ricemath-algebras/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-algebras/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-algebras/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-algebras/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-algebras/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-algebras/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-algebras/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-algebras/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-algebras/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-algebras/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-algebras/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-algebras/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-algebras/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-algebras/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#vb)

This library does arithmetic with quaternions, octonions, sedenions and other numbers that have more than one part.

- A complex number has 2 parts, a quaternion has 4, an octonion has 8 and a sedenion has 16.
- You use such numbers to describe turns in space, motion in space-time and slopes of curves.
- A game maker uses quaternions to turn a 3D model without a flip.
- A physicist uses split-complex numbers to add speeds that are near the speed of light.
- A programmer uses dual numbers to get the exact slope of a formula.
- The library gives you the product, the inverse, the exponential and more for all these numbers.

The assembly `RiceMath.Algebras` gives C# and .NET programs the same functions as the C library.
It targets `net10.0`, calls the C library with source-generated `LibraryImport` and needs no other package.
F# and Visual Basic programs use the same assembly.

## Install

```sh
dotnet add package RiceMath.Algebras
```

The package carries the C library `ricemath_algebras_capi`, so no library must be installed.
It has the library in `runtimes/<platform>/native/` for these platforms:
`linux-x64`, `linux-arm64`, `osx-x64`, `osx-arm64` and `win-x64`.
The platform `win-arm64` is not built yet, so the package has no library for it.
On that platform, build the C library from the source and set `RICEMATH_ALGEBRAS_LIB`.

The loader looks in this order:

1. The file named by the environment variable `RICEMATH_ALGEBRAS_LIB`.
2. The library that comes with the package, in `runtimes/<platform>/native/` next to your program.
3. The system search path.

When none of them works, the error message names `RICEMATH_ALGEBRAS_LIB` and the expected file name
(`libricemath_algebras_capi.so` on Linux, `libricemath_algebras_capi.dylib` on macOS and
`ricemath_algebras_capi.dll` on Windows).

To build the assembly from a checkout:

```sh
git clone https://github.com/ricemath/ricemath-algebras
cargo build --release --manifest-path ricemath-algebras/capi/Cargo.toml
dotnet build ricemath-algebras/csharp/src
export RICEMATH_ALGEBRAS_LIB="$PWD/ricemath-algebras/target/release/libricemath_algebras_capi.so"
```

## Quick start

An algebra is chosen by its signature, a `ReadOnlySpan<sbyte>` of up to six values from -1, 0 and 1.
The signature `[-1]` is the complex numbers. An empty signature is the real numbers.
This complete program multiplies two complex numbers and then shows an error.

```csharp
using RiceMath.Algebras;

sbyte[] complex = [-1];
double[] product = Algebras.Mul(complex, [1, 2], [3, 4]);
Console.WriteLine($"(1 + 2i)(3 + 4i) = [{string.Join(", ", product)}]");
try
{
    Algebras.Inverse(complex, [0, 0]);
}
catch (AlgebrasException e)
{
    Console.WriteLine($"kind: {e.Kind}");
    Console.WriteLine($"message: {e.Message}");
}
```

```text
(1 + 2i)(3 + 4i) = [-5, 10]
kind: NoValue
message: NO_VALUE: the element is 0
```

### F#

```fsharp
open RiceMath.Algebras

let product = Algebras.Mul([| -1y |], [| 1.0; 2.0 |], [| 3.0; 4.0 |])
printfn "%A" product
```

### Visual Basic

```vb
Imports RiceMath.Algebras

Module Example
    Sub Main()
        Dim product = Algebras.Mul({CSByte(-1)}, {1.0, 2.0}, {3.0, 4.0})
        Console.WriteLine(String.Join(", ", product))
    End Sub
End Module
```

Both programs print the product `-5` and `10`.

## Errors

A call that the library rejects throws `AlgebrasException`. The property `Kind` is an `ErrorKind`:

- `InvalidInput`: an input is wrong, for example a wrong length, NaN or infinity.
- `NoValue`: the inputs are valid but the result does not exist, for example the inverse of zero.
- `NullPointer`: an argument of the C library is null.
- `Panic`: the library had an internal error.
- `UnknownError`: an error kind that this version does not know.

The properties `ArgumentPosition`, `Field` and `Reason` say which argument is at fault and why.
The properties `Expected`, `Found`, `Index`, `ExpectedValue` and `FoundValue` give numbers when the library has them.
A status code of the C library is never given as a number.
The process does not stop on an error.

## Functions

An element is a `double[]` with the real part first. A method takes it as a `ReadOnlySpan<double>`.
A signature is a `ReadOnlySpan<sbyte>` of up to six values from -1, 0 and 1.
All methods are `static` methods of the class `Algebras`. Names are in PascalCase.
Methods are safe to call from more than one thread.
Numbers have no physical unit unless the text says so. An angle is in radians.
A dual number `[a, b]` stores a value and a slope.

The assembly has `103` methods:

- [`AnnihilatorAngles`](#annihilatorangles)
- [`AnnihilatorFloatIn`](#annihilatorfloatin)
- [`AnnihilatorIn`](#annihilatorin)
- [`Associator`](#associator)
- [`AutomorphismDefect`](#automorphismdefect)
- [`AutomorphismFromTriple`](#automorphismfromtriple)
- [`AutomorphismFromTripleFloat`](#automorphismfromtriplefloat)
- [`AutomorphismFromTripleI64`](#automorphismfromtriplei64)
- [`BasisProduct`](#basisproduct)
- [`Commutator`](#commutator)
- [`Conj`](#conj)
- [`Cos`](#cos)
- [`Cosh`](#cosh)
- [`Cross7`](#cross7)
- [`DerivationBasis`](#derivationbasis)
- [`DerivationBasisI64`](#derivationbasisi64)
- [`DerivationDefect`](#derivationdefect)
- [`DerivationMatrix`](#derivationmatrix)
- [`DerivationMatrixI64`](#derivationmatrixi64)
- [`DivLeft`](#divleft)
- [`DivRight`](#divright)
- [`DualAcos`](#dualacos)
- [`DualAcosh`](#dualacosh)
- [`DualAsin`](#dualasin)
- [`DualAsinh`](#dualasinh)
- [`DualAtan`](#dualatan)
- [`DualAtanh`](#dualatanh)
- [`DualCos`](#dualcos)
- [`DualCosh`](#dualcosh)
- [`DualExpM1`](#dualexpm1)
- [`DualLn1p`](#dualln1p)
- [`DualPowf`](#dualpowf)
- [`DualSin`](#dualsin)
- [`DualSinh`](#dualsinh)
- [`DualSqrt`](#dualsqrt)
- [`DualTan`](#dualtan)
- [`DualTanh`](#dualtanh)
- [`Exp`](#exp)
- [`ExpDerivation`](#expderivation)
- [`FromNullBasis`](#fromnullbasis)
- [`HurwitzCount`](#hurwitzcount)
- [`HurwitzDivRemLeft`](#hurwitzdivremleft)
- [`HurwitzDivRemRight`](#hurwitzdivremright)
- [`HurwitzForEach`](#hurwitzforeach)
- [`HurwitzMul`](#hurwitzmul)
- [`HurwitzNearest`](#hurwitznearest)
- [`HurwitzNearestExact`](#hurwitznearestexact)
- [`HurwitzNorm`](#hurwitznorm)
- [`HurwitzUnit`](#hurwitzunit)
- [`IntegralOctonionMul`](#integraloctonionmul)
- [`Inverse`](#inverse)
- [`IsAlternative`](#isalternative)
- [`IsAssociative`](#isassociative)
- [`IsAutomorphism`](#isautomorphism)
- [`IsAutomorphismI64`](#isautomorphismi64)
- [`IsCommutative`](#iscommutative)
- [`IsComposition`](#iscomposition)
- [`IsDerivation`](#isderivation)
- [`IsDerivationI64`](#isderivationi64)
- [`IsFlexible`](#isflexible)
- [`IsHurwitz`](#ishurwitz)
- [`IsIntegralOctonion`](#isintegraloctonion)
- [`IsZeroDivisorFloatIn`](#iszerodivisorfloatin)
- [`IsZeroDivisorIn`](#iszerodivisorin)
- [`IsZeroDivisorPair`](#iszerodivisorpair)
- [`LeftMulMatrix`](#leftmulmatrix)
- [`Ln`](#ln)
- [`MoufangLeft`](#moufangleft)
- [`MoufangMiddle`](#moufangmiddle)
- [`MoufangRight`](#moufangright)
- [`Mul`](#mul)
- [`Norm`](#norm)
- [`OctonionCount`](#octonioncount)
- [`OctonionDivRemLeft`](#octoniondivremleft)
- [`OctonionDivRemRight`](#octoniondivremright)
- [`OctonionForEach`](#octonionforeach)
- [`OctonionNearest`](#octonionnearest)
- [`OctonionNearestExact`](#octonionnearestexact)
- [`OctonionNorm`](#octonionnorm)
- [`OctonionUnit`](#octonionunit)
- [`Powf`](#powf)
- [`RightMulMatrix`](#rightmulmatrix)
- [`Sin`](#sin)
- [`Sinh`](#sinh)
- [`SplitCos`](#splitcos)
- [`SplitFromPolar`](#splitfrompolar)
- [`SplitPolar`](#splitpolar)
- [`SplitQuaternionFromMatrix`](#splitquaternionfrommatrix)
- [`SplitQuaternionKind`](#splitquaternionkind)
- [`SplitQuaternionToMatrix`](#splitquaterniontomatrix)
- [`SplitSin`](#splitsin)
- [`SplitSqrt`](#splitsqrt)
- [`ToNullBasis`](#tonullbasis)
- [`TrialityIdentityHolds`](#trialityidentityholds)
- [`TrialityIdentityHoldsI64`](#trialityidentityholdsi64)
- [`TrialityMatrices`](#trialitymatrices)
- [`TrialityMatricesI64`](#trialitymatricesi64)
- [`TwoTermZeroDivisorCount`](#twotermzerodivisorcount)
- [`TwoTermZeroDivisorPlanes`](#twotermzerodivisorplanes)
- [`TwoTermZeroDivisors`](#twotermzerodivisors)
- [`Version`](#version)
- [`ZeroDivisorFromOctonions`](#zerodivisorfromoctonions)
- [`ZeroDivisorWorkLen`](#zerodivisorworklen)

### Functions without a C# method

These functions of the C library have no C# method:

- `rm_algebras_error_kind` and `rm_algebras_error_kind_name` read the status code of the C library.
  The binding turns each status code into an `ErrorKind`, so a status code never reaches the caller.

The C library has only the `double` form of each function, so the assembly has no `float` overload.
The C library has no callback, so the assembly has no delegate parameter.

### AnnihilatorAngles

**In plain words:** Gives the four angles between the annihilators of two zero divisors of dimension 16.

**C#:** `double[] AnnihilatorAngles(ReadOnlySpan<double> v, ReadOnlySpan<double> u)`

**Inputs:**
- `v`: a zero divisor of dimension 16: 16 numbers
- `u`: a zero divisor of dimension 16: 16 numbers

**Result:** Four angles, in radians.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### AnnihilatorFloatIn

**In plain words:** Gives the basis of the annihilator of a float v.

**C#:** `double[][] AnnihilatorFloatIn(ReadOnlySpan<sbyte> sig, Side side, ReadOnlySpan<double> v)`

**Inputs:**
- `sig`: the gamma values: at most 6 entries, each -1, 0 or 1
- `side`: left or right
- `v`: an element of 2^n numbers

**Result:** The basis of the annihilator, one vector in each row.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### AnnihilatorIn

**In plain words:** Gives the basis of the annihilator of v.

**C#:** `long[][] AnnihilatorIn(ReadOnlySpan<sbyte> sig, Side side, ReadOnlySpan<long> v)`

**Inputs:**
- `sig`: the gamma values: at most 6 entries, each -1, 0 or 1
- `side`: left or right
- `v`: an element of 2^n whole numbers

**Result:** The basis of the annihilator, one vector in each row.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### Associator

**In plain words:** Tells you how much the grouping of three elements changes their product. The answer is zero when grouping does not matter.

**C#:** `double[] Associator(ReadOnlySpan<sbyte> sig, ReadOnlySpan<double> a, ReadOnlySpan<double> b, ReadOnlySpan<double> c)`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
- `a`: an element, 2^n numbers
- `b`: an element, 2^n numbers
- `c`: an element, 2^n numbers

**Result:** The associator (a b) c - a (b c).

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### AutomorphismDefect

**In plain words:** Gives the size of the failure of the automorphism rule.

**C#:** `double AutomorphismDefect(ReadOnlySpan<double> m)`

**Inputs:**
- `m`: a matrix of 8 by 8, row by row: 64 numbers

**Result:** The defect (no unit).

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### AutomorphismFromTriple

**In plain words:** Gives the automorphism of a triple.

**C#:** `double[] AutomorphismFromTriple(ReadOnlySpan<double> u)`

**Inputs:**
- `u`: 8 numbers

**Result:** The automorphism matrix, 64 numbers.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### AutomorphismFromTripleFloat

**In plain words:** Gives the automorphism of a float triple.

**C#:** `double[] AutomorphismFromTripleFloat(ReadOnlySpan<double> u, double tol)`

**Inputs:**
- `u`: 8 numbers
- `tol`: the tolerance

**Result:** The automorphism matrix, 64 numbers.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### AutomorphismFromTripleI64

**In plain words:** Gives the automorphism of a triple.

**C#:** `long[] AutomorphismFromTripleI64(ReadOnlySpan<long> u)`

**Inputs:**
- `u`: 8 numbers

**Result:** The automorphism matrix, 64 numbers.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### BasisProduct

**In plain words:** Tells you what you get when you multiply two basic building blocks of an algebra. You need it when you build your own products from the blocks.

**C#:** `BasisProduct BasisProduct(ReadOnlySpan<sbyte> gammas, nuint i, nuint j)`

**Inputs:**
- `gammas`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
- `i`: the index of the first basis element
- `j`: the index of the second basis element

**Result:** The sign and the index of the product.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### Commutator

**In plain words:** Tells you how much the order of two elements changes their product. The answer is zero when order does not matter.

**C#:** `double[] Commutator(ReadOnlySpan<sbyte> sig, ReadOnlySpan<double> a, ReadOnlySpan<double> b)`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
- `a`: an element, 2^n numbers
- `b`: an element, 2^n numbers

**Result:** The commutator a b - b a.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### Conj

**In plain words:** Flips the sign of every part of an element except its real part. You need it to find the partner that gives the squared size of an element.

**C#:** `double[] Conj(ReadOnlySpan<sbyte> sig, ReadOnlySpan<double> a)`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
- `a`: an element, 2^n numbers

**Result:** The conjugate of a.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### Cos

**In plain words:** The element cosine (radians).

**C#:** `double[] Cos(ReadOnlySpan<sbyte> sig, ReadOnlySpan<double> a)`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
- `a`: an element, 2^n numbers

**Result:** The cosine.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### Cosh

**In plain words:** The element hyperbolic cosine (dimensionless).

**C#:** `double[] Cosh(ReadOnlySpan<sbyte> sig, ReadOnlySpan<double> a)`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
- `a`: an element, 2^n numbers

**Result:** The hyperbolic cosine.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### Cross7

**In plain words:** Gives a vector at a right angle to two vectors in seven dimensions. You need it for the 7D cross product of the octonions.

**C#:** `double[] Cross7(ReadOnlySpan<double> u, ReadOnlySpan<double> v)`

**Inputs:**
- `u`: 7 numbers
- `v`: 7 numbers

**Result:** The cross product, 7 numbers.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### DerivationBasis

**In plain words:** Gives a basis of the derivations of the octonions.

**C#:** `double[] DerivationBasis()`

**Result:** The 14 derivation matrices, 64 numbers each.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### DerivationBasisI64

**In plain words:** Gives a basis of the derivations of the octonions.

**C#:** `long[] DerivationBasisI64()`

**Result:** The 14 derivation matrices, 64 numbers each.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### DerivationDefect

**In plain words:** Gives the size of the failure of the derivation rule.

**C#:** `double DerivationDefect(ReadOnlySpan<double> m)`

**Inputs:**
- `m`: a matrix of 8 by 8, row by row: 64 numbers

**Result:** The defect (no unit).

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### DerivationMatrix

**In plain words:** Gives the derivation of the octonions that is made by a and b.

**C#:** `double[] DerivationMatrix(ReadOnlySpan<double> a, ReadOnlySpan<double> b)`

**Inputs:**
- `a`: 8 numbers
- `b`: 8 numbers

**Result:** The derivation matrix, 64 numbers, row by row.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### DerivationMatrixI64

**In plain words:** Gives the derivation of the octonions that is made by a and b.

**C#:** `long[] DerivationMatrixI64(ReadOnlySpan<long> a, ReadOnlySpan<long> b)`

**Inputs:**
- `a`: 8 numbers
- `b`: 8 numbers

**Result:** The derivation matrix, 64 numbers, row by row.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### DivLeft

**In plain words:** Divides `a` by `b` when `b` stands on the left. You need it to solve `b * x = a`.

**C#:** `double[] DivLeft(ReadOnlySpan<sbyte> sig, ReadOnlySpan<double> a, ReadOnlySpan<double> b)`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
- `a`: an element, 2^n numbers
- `b`: an element, 2^n numbers

**Result:** The left quotient b^-1 a.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### DivRight

**In plain words:** Divides `a` by `b` when `b` stands on the right. You need it to solve `x * b = a`.

**C#:** `double[] DivRight(ReadOnlySpan<sbyte> sig, ReadOnlySpan<double> a, ReadOnlySpan<double> b)`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
- `a`: an element, 2^n numbers
- `b`: an element, 2^n numbers

**Result:** The right quotient a b^-1.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### DualAcos

**In plain words:** The dual arc cosine: the value and its seeded derivative.

**C#:** `double[] DualAcos(ReadOnlySpan<double> x)`

**Inputs:**
- `x`: the value and its seeded derivative, 2 numbers

**Result:** The arc cosine: the value and its derivative.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### DualAcosh

**In plain words:** The dual inverse hyperbolic cosine: the value and its seeded derivative.

**C#:** `double[] DualAcosh(ReadOnlySpan<double> x)`

**Inputs:**
- `x`: the value and its seeded derivative, 2 numbers

**Result:** The inverse hyperbolic cosine: the value and its derivative.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### DualAsin

**In plain words:** The dual arc sine: the value and its seeded derivative.

**C#:** `double[] DualAsin(ReadOnlySpan<double> x)`

**Inputs:**
- `x`: the value and its seeded derivative, 2 numbers

**Result:** The arc sine: the value and its derivative.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### DualAsinh

**In plain words:** The dual inverse hyperbolic sine: the value and its seeded derivative.

**C#:** `double[] DualAsinh(ReadOnlySpan<double> x)`

**Inputs:**
- `x`: the value and its seeded derivative, 2 numbers

**Result:** The inverse hyperbolic sine: the value and its derivative.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### DualAtan

**In plain words:** Gives the angle whose tangent is the number, and its slope.

**C#:** `double[] DualAtan(ReadOnlySpan<double> x)`

**Inputs:**
- `x`: the value and its seeded derivative, 2 numbers

**Result:** The arc tangent: the value and its derivative.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### DualAtanh

**In plain words:** The dual inverse hyperbolic tangent: the value and its seeded derivative.

**C#:** `double[] DualAtanh(ReadOnlySpan<double> x)`

**Inputs:**
- `x`: the value and its seeded derivative, 2 numbers

**Result:** The inverse hyperbolic tangent: the value and its derivative.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### DualCos

**In plain words:** Gives the cosine of a number and its slope.

**C#:** `double[] DualCos(ReadOnlySpan<double> x)`

**Inputs:**
- `x`: the value and its seeded derivative, 2 numbers

**Result:** The cosine: the value and its derivative.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### DualCosh

**In plain words:** Gives the hyperbolic cosine of a number and its slope.

**C#:** `double[] DualCosh(ReadOnlySpan<double> x)`

**Inputs:**
- `x`: the value and its seeded derivative, 2 numbers

**Result:** The hyperbolic cosine: the value and its derivative.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### DualExpM1

**In plain words:** The dual `exp(x) - 1`: the value and its seeded derivative.

**C#:** `double[] DualExpM1(ReadOnlySpan<double> x)`

**Inputs:**
- `x`: the value and its seeded derivative, 2 numbers

**Result:** Exp(x) - 1: the value and its derivative.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### DualLn1p

**In plain words:** The dual `ln(1 + x)`: the value and its seeded derivative.

**C#:** `double[] DualLn1p(ReadOnlySpan<double> x)`

**Inputs:**
- `x`: the value and its seeded derivative, 2 numbers

**Result:** Ln(1 + x): the value and its derivative.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### DualPowf

**In plain words:** Raises a positive number to a real power and gives its slope. Use it when the power is not a whole number.

**C#:** `double[] DualPowf(ReadOnlySpan<double> x, double p)`

**Inputs:**
- `x`: the value and its seeded derivative, 2 numbers
- `p`: the real power

**Result:** X to the real power p: the value and its derivative.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### DualSin

**In plain words:** Gives the sine of a number and its slope. Use it when you need the sine and its derivative in one call.

**C#:** `double[] DualSin(ReadOnlySpan<double> x)`

**Inputs:**
- `x`: the value and its seeded derivative, 2 numbers

**Result:** The sine: the value and its derivative.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### DualSinh

**In plain words:** Gives the hyperbolic sine of a number and its slope.

**C#:** `double[] DualSinh(ReadOnlySpan<double> x)`

**Inputs:**
- `x`: the value and its seeded derivative, 2 numbers

**Result:** The hyperbolic sine: the value and its derivative.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### DualSqrt

**In plain words:** Gives the square root of a number and its slope. Use it for a positive value only.

**C#:** `double[] DualSqrt(ReadOnlySpan<double> x)`

**Inputs:**
- `x`: the value and its seeded derivative, 2 numbers

**Result:** The square root: the value and its derivative.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### DualTan

**In plain words:** Gives the tangent of a number and its slope.

**C#:** `double[] DualTan(ReadOnlySpan<double> x)`

**Inputs:**
- `x`: the value and its seeded derivative, 2 numbers

**Result:** The tangent: the value and its derivative.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### DualTanh

**In plain words:** Gives the hyperbolic tangent of a number and its slope.

**C#:** `double[] DualTanh(ReadOnlySpan<double> x)`

**Inputs:**
- `x`: the value and its seeded derivative, 2 numbers

**Result:** The hyperbolic tangent: the value and its derivative.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### Exp

**In plain words:** Gives `e` raised to an element. You need it to turn a small rotation or boost into a full one.

**C#:** `double[] Exp(ReadOnlySpan<sbyte> sig, ReadOnlySpan<double> a)`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
- `a`: an element, 2^n numbers

**Result:** The exponential.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### ExpDerivation

**In plain words:** Gives the exponential of a derivation.

**C#:** `ExpDerivation ExpDerivation(ReadOnlySpan<double> derivation)`

**Inputs:**
- `d`: a derivation matrix, 64 numbers

**Result:** The exponential matrix and its defect.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### FromNullBasis

**In plain words:** Turns the two light-like parts back into the usual two parts. It is the reverse of `to_null_basis`.

**C#:** `double[] FromNullBasis(ReadOnlySpan<double> p)`

**Inputs:**
- `p`: 2 numbers

**Result:** The split-complex number.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### HurwitzCount

**In plain words:** Counts the Hurwitz quaternions of norm n or less.

**C#:** `ulong HurwitzCount(ulong n)`

**Inputs:**
- `n`: the largest norm

**Result:** How many Hurwitz quaternions have norm n or less.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### HurwitzDivRemLeft

**In plain words:** Divides with remainder on the left: a = b q + r.

**C#:** `DivRem HurwitzDivRemLeft(ReadOnlySpan<long> a, ReadOnlySpan<long> b)`

**Inputs:**
- `a`: a Hurwitz quaternion as 4 numbers: doubled coordinates (the value 1/2 is the number 1)
- `b`: a Hurwitz quaternion as 4 numbers: doubled coordinates (the value 1/2 is the number 1)

**Result:** The quotient and the remainder; the remainder has a smaller norm than b.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### HurwitzDivRemRight

**In plain words:** Divides with remainder on the right: a = q b + r.

**C#:** `DivRem HurwitzDivRemRight(ReadOnlySpan<long> a, ReadOnlySpan<long> b)`

**Inputs:**
- `a`: a Hurwitz quaternion as 4 numbers: doubled coordinates (the value 1/2 is the number 1)
- `b`: a Hurwitz quaternion as 4 numbers: doubled coordinates (the value 1/2 is the number 1)

**Result:** The quotient and the remainder; the remainder has a smaller norm than b.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### HurwitzForEach

**In plain words:** Lists the Hurwitz quaternions of norm n or less. At most 5 000 000 are listed.

**C#:** `long[][] HurwitzForEach(ulong n)`

**Inputs:**
- `n`: the largest norm

**Result:** All the Hurwitz quaternions of norm n or less, each 4 numbers.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### HurwitzMul

**In plain words:** Multiplies two Hurwitz quaternions.

**C#:** `long[] HurwitzMul(ReadOnlySpan<long> a, ReadOnlySpan<long> b)`

**Inputs:**
- `a`: a Hurwitz quaternion as 4 numbers: doubled coordinates (the value 1/2 is the number 1)
- `b`: a Hurwitz quaternion as 4 numbers: doubled coordinates (the value 1/2 is the number 1)

**Result:** The product, 4 numbers (doubled coordinates).

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### HurwitzNearest

**In plain words:** Gives the Hurwitz quaternion that is nearest to p.

**C#:** `long[] HurwitzNearest(ReadOnlySpan<double> p)`

**Inputs:**
- `p`: a point of 4 numbers (true coordinates)

**Result:** The nearest Hurwitz quaternion, 4 numbers (doubled coordinates).

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### HurwitzNearestExact

**In plain words:** Gives the Hurwitz quaternion that is nearest to num/den.

**C#:** `long[] HurwitzNearestExact(ReadOnlySpan<long> num, ReadOnlySpan<long> den)`

**Inputs:**
- `num`: the numerators, 4 numbers
- `den`: the denominators, 4 numbers

**Result:** The nearest Hurwitz quaternion, 4 numbers (doubled coordinates).

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### HurwitzNorm

**In plain words:** Gives the norm of a Hurwitz quaternion.

**C#:** `long HurwitzNorm(ReadOnlySpan<long> a)`

**Inputs:**
- `a`: a Hurwitz quaternion as 4 numbers: doubled coordinates (the value 1/2 is the number 1)

**Result:** The norm, a whole number (no unit).

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### HurwitzUnit

**In plain words:** Gives a unit of the Hurwitz quaternions by index.

**C#:** `long[] HurwitzUnit(nuint index)`

**Inputs:**
- `index`: the index of the unit, 0 or more

**Result:** The unit, 4 numbers.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### IntegralOctonionMul

**In plain words:** Multiplies two integral octonions.

**C#:** `long[] IntegralOctonionMul(nuint order, ReadOnlySpan<long> a, ReadOnlySpan<long> b)`

**Inputs:**
- `order`: the order of the integral octonions
- `a`: a integral octonion as 8 numbers: doubled coordinates (the value 1/2 is the number 1)
- `b`: a integral octonion as 8 numbers: doubled coordinates (the value 1/2 is the number 1)

**Result:** The product, 8 numbers (doubled coordinates).

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### Inverse

**In plain words:** Tells you the element that undoes `a`, the same as 1 divided by `a`. You need it to solve `a * x = 1`.

**C#:** `double[] Inverse(ReadOnlySpan<sbyte> sig, ReadOnlySpan<double> a)`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
- `a`: an element, 2^n numbers

**Result:** The inverse of a.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### IsAlternative

**In plain words:** Tells you if regrouping a product that repeats one element is safe in this algebra. The octonions pass; the sedenions do not.

**C#:** `bool IsAlternative(ReadOnlySpan<sbyte> sig)`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)

**Result:** True when the algebra has the property.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### IsAssociative

**In plain words:** Tells you if the grouping of a product never matters in this algebra. The quaternions pass; the octonions do not.

**C#:** `bool IsAssociative(ReadOnlySpan<sbyte> sig)`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)

**Result:** True when the algebra has the property.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### IsAutomorphism

**In plain words:** Tests whether a matrix is an automorphism of the octonions.

**C#:** `bool IsAutomorphism(ReadOnlySpan<double> m)`

**Inputs:**
- `m`: a matrix of 8 by 8, row by row: 64 numbers

**Result:** True when m is an automorphism.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### IsAutomorphismI64

**In plain words:** Tests whether a matrix is an automorphism of the octonions.

**C#:** `bool IsAutomorphismI64(ReadOnlySpan<long> m)`

**Inputs:**
- `m`: a matrix of 8 by 8, row by row: 64 numbers

**Result:** True when m is an automorphism.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### IsCommutative

**In plain words:** Tells you if the order of a product never matters in this algebra. The real and complex numbers pass; the quaternions do not.

**C#:** `bool IsCommutative(ReadOnlySpan<sbyte> sig)`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)

**Result:** True when the algebra has the property.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### IsComposition

**In plain words:** Tells you if the size of a product always equals the product of the sizes in this algebra. You need it to know if the algebra keeps sizes under products.

**C#:** `bool IsComposition(ReadOnlySpan<sbyte> sig)`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)

**Result:** True when the algebra has the property.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### IsDerivation

**In plain words:** Tests whether a matrix is a derivation of the octonions.

**C#:** `bool IsDerivation(ReadOnlySpan<double> m)`

**Inputs:**
- `m`: a matrix of 8 by 8, row by row: 64 numbers

**Result:** True when m is a derivation.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### IsDerivationI64

**In plain words:** Tests whether a matrix is a derivation of the octonions.

**C#:** `bool IsDerivationI64(ReadOnlySpan<long> m)`

**Inputs:**
- `m`: a matrix of 8 by 8, row by row: 64 numbers

**Result:** True when m is a derivation.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### IsFlexible

**In plain words:** Tells you if `(a*b)*a` equals `a*(b*a)` in this algebra.

**C#:** `bool IsFlexible(ReadOnlySpan<sbyte> sig)`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)

**Result:** True when the algebra has the property.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### IsHurwitz

**In plain words:** Tests whether x is a Hurwitz quaternion.

**C#:** `bool IsHurwitz(ReadOnlySpan<long> x)`

**Inputs:**
- `x`: a Hurwitz quaternion as 4 numbers: doubled coordinates (the value 1/2 is the number 1)

**Result:** True when x is one.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### IsIntegralOctonion

**In plain words:** Tests whether x is a integral octonion.

**C#:** `bool IsIntegralOctonion(nuint order, ReadOnlySpan<long> x)`

**Inputs:**
- `order`: the order of the integral octonions
- `x`: a integral octonion as 8 numbers: doubled coordinates (the value 1/2 is the number 1)

**Result:** True when x is one.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### IsZeroDivisorFloatIn

**In plain words:** Tests a float element for a zero divisor.

**C#:** `bool? IsZeroDivisorFloatIn(ReadOnlySpan<sbyte> sig, Side side, ReadOnlySpan<double> v)`

**Inputs:**
- `sig`: the gamma values: at most 6 entries, each -1, 0 or 1
- `side`: left or right
- `v`: an element of 2^n numbers

**Result:** True or false, or null when the float test cannot decide.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### IsZeroDivisorIn

**In plain words:** Tests whether v is a zero divisor on the given side.

**C#:** `bool IsZeroDivisorIn(ReadOnlySpan<sbyte> sig, Side side, ReadOnlySpan<long> v)`

**Inputs:**
- `sig`: the gamma values: at most 6 entries, each -1, 0 or 1
- `side`: left or right
- `v`: an element of 2^n whole numbers

**Result:** True when v is a zero divisor.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### IsZeroDivisorPair

**In plain words:** Tests whether an ordered pair of nonzero elements is a zero-divisor pair, exactly.

**C#:** `bool IsZeroDivisorPair(ReadOnlySpan<sbyte> sig, ReadOnlySpan<double> a, ReadOnlySpan<double> b)`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
- `a`: the first element
- `b`: the second element

**Result:** True when the product of the pair is zero.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### LeftMulMatrix

**In plain words:** Gives the matrix that multiplies by `a` on the left. You need it to run a product as a matrix by vector product.

**C#:** `double[] LeftMulMatrix(ReadOnlySpan<sbyte> sig, ReadOnlySpan<double> a)`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
- `a`: an element, 2^n numbers

**Result:** The matrix, row by row, 4^n numbers.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### Ln

**In plain words:** Gives the natural logarithm of an element, the opposite of `exp`. You need it to find the rotation or boost that leads to an element.

**C#:** `double[] Ln(ReadOnlySpan<sbyte> sig, ReadOnlySpan<double> a)`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
- `a`: an element, 2^n numbers

**Result:** The principal logarithm.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### MoufangLeft

**In plain words:** The left Moufang defect (unitless).

**C#:** `double[] MoufangLeft(ReadOnlySpan<sbyte> sig, ReadOnlySpan<double> x, ReadOnlySpan<double> y, ReadOnlySpan<double> z)`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
- `x`: an element, 2^n numbers
- `y`: an element, 2^n numbers
- `z`: an element, 2^n numbers

**Result:** The left Moufang defect.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### MoufangMiddle

**In plain words:** The middle Moufang defect (unitless).

**C#:** `double[] MoufangMiddle(ReadOnlySpan<sbyte> sig, ReadOnlySpan<double> x, ReadOnlySpan<double> y, ReadOnlySpan<double> z)`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
- `x`: an element, 2^n numbers
- `y`: an element, 2^n numbers
- `z`: an element, 2^n numbers

**Result:** The middle Moufang defect.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### MoufangRight

**In plain words:** The right Moufang defect (unitless).

**C#:** `double[] MoufangRight(ReadOnlySpan<sbyte> sig, ReadOnlySpan<double> x, ReadOnlySpan<double> y, ReadOnlySpan<double> z)`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
- `x`: an element, 2^n numbers
- `y`: an element, 2^n numbers
- `z`: an element, 2^n numbers

**Result:** The right Moufang defect.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### Mul

**In plain words:** Multiplies two elements of the same algebra. You need it to combine two rotations, two split numbers or any two elements.

**C#:** `double[] Mul(ReadOnlySpan<sbyte> sig, ReadOnlySpan<double> a, ReadOnlySpan<double> b)`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
- `a`: an element, 2^n numbers
- `b`: an element, 2^n numbers

**Result:** The product a b.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### Norm

**In plain words:** Tells you the squared size of an element. It is the number that you divide by when you invert an element.

**C#:** `double Norm(ReadOnlySpan<sbyte> sig, ReadOnlySpan<double> a)`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
- `a`: an element

**Result:** The norm (unitless).

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### OctonionCount

**In plain words:** Counts the integral octonions of norm n or less.

**C#:** `ulong OctonionCount(ulong n)`

**Inputs:**
- `n`: the largest norm

**Result:** How many integral octonions have norm n or less.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### OctonionDivRemLeft

**In plain words:** Divides with remainder on the left: a = b q + r.

**C#:** `DivRem OctonionDivRemLeft(nuint order, ReadOnlySpan<long> a, ReadOnlySpan<long> b)`

**Inputs:**
- `order`: the order of the integral octonions
- `a`: a integral octonion as 8 numbers: doubled coordinates (the value 1/2 is the number 1)
- `b`: a integral octonion as 8 numbers: doubled coordinates (the value 1/2 is the number 1)

**Result:** The quotient and the remainder; the remainder has a smaller norm than b.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### OctonionDivRemRight

**In plain words:** Divides with remainder on the right: a = q b + r.

**C#:** `DivRem OctonionDivRemRight(nuint order, ReadOnlySpan<long> a, ReadOnlySpan<long> b)`

**Inputs:**
- `order`: the order of the integral octonions
- `a`: a integral octonion as 8 numbers: doubled coordinates (the value 1/2 is the number 1)
- `b`: a integral octonion as 8 numbers: doubled coordinates (the value 1/2 is the number 1)

**Result:** The quotient and the remainder; the remainder has a smaller norm than b.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### OctonionForEach

**In plain words:** Lists the integral octonions of norm n or less. At most 5 000 000 are listed.

**C#:** `long[][] OctonionForEach(nuint order, ulong n)`

**Inputs:**
- `order`: the order of the integral octonions
- `n`: the largest norm

**Result:** All the integral octonions of norm n or less, each 8 numbers.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### OctonionNearest

**In plain words:** Gives the integral octonion that is nearest to p.

**C#:** `long[] OctonionNearest(nuint order, ReadOnlySpan<double> p)`

**Inputs:**
- `order`: the order of the integral octonions
- `p`: a point of 8 numbers (true coordinates)

**Result:** The nearest integral octonion, 8 numbers (doubled coordinates).

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### OctonionNearestExact

**In plain words:** Gives the integral octonion that is nearest to num/den.

**C#:** `long[] OctonionNearestExact(nuint order, ReadOnlySpan<long> num, ReadOnlySpan<long> den)`

**Inputs:**
- `order`: the order of the integral octonions
- `num`: the numerators, 8 numbers
- `den`: the denominators, 8 numbers

**Result:** The nearest integral octonion, 8 numbers (doubled coordinates).

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### OctonionNorm

**In plain words:** Gives the norm of a integral octonion.

**C#:** `long OctonionNorm(nuint order, ReadOnlySpan<long> a)`

**Inputs:**
- `order`: the order of the integral octonions
- `a`: a integral octonion as 8 numbers: doubled coordinates (the value 1/2 is the number 1)

**Result:** The norm, a whole number (no unit).

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### OctonionUnit

**In plain words:** Gives a unit of the integral octonions by index.

**C#:** `long[] OctonionUnit(nuint order, nuint index)`

**Inputs:**
- `order`: the order of the integral octonions
- `index`: the index of the unit, 0 or more

**Result:** The unit, 8 numbers.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### Powf

**In plain words:** Raises an element to a real power, such as 0.5 for a square root. You need it for smooth steps between two rotations.

**C#:** `double[] Powf(ReadOnlySpan<sbyte> sig, ReadOnlySpan<double> a, double p)`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
- `a`: an element, 2^n numbers
- `p`: the real power

**Result:** A to the real power p.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### RightMulMatrix

**In plain words:** Gives the matrix that multiplies by `a` on the right.

**C#:** `double[] RightMulMatrix(ReadOnlySpan<sbyte> sig, ReadOnlySpan<double> a)`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
- `a`: an element, 2^n numbers

**Result:** The matrix, row by row, 4^n numbers.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### Sin

**In plain words:** The element sine (radians).

**C#:** `double[] Sin(ReadOnlySpan<sbyte> sig, ReadOnlySpan<double> a)`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
- `a`: an element, 2^n numbers

**Result:** The sine.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### Sinh

**In plain words:** The element hyperbolic sine (dimensionless).

**C#:** `double[] Sinh(ReadOnlySpan<sbyte> sig, ReadOnlySpan<double> a)`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
- `a`: an element, 2^n numbers

**Result:** The hyperbolic sine.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### SplitCos

**In plain words:** The split-complex cosine (radians) of `z`.

**C#:** `double[] SplitCos(ReadOnlySpan<double> z)`

**Inputs:**
- `z`: 2 numbers

**Result:** The cosine.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### SplitFromPolar

**In plain words:** Builds a split-complex number from a radius and a rapidity. It is the reverse of `split_polar`.

**C#:** `double[] SplitFromPolar(double rho, double phi)`

**Inputs:**
- `rho`: the radius
- `phi`: the hyperbolic angle

**Result:** The split-complex number, 2 numbers.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### SplitPolar

**In plain words:** Turns a split-complex number into a radius and a boost size (rapidity). You need it to read how far and how fast something moves.

**C#:** `double[] SplitPolar(ReadOnlySpan<double> z)`

**Inputs:**
- `z`: 2 numbers

**Result:** The polar form [rho, phi].

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### SplitQuaternionFromMatrix

**In plain words:** Reads a 2 by 2 matrix back as a split quaternion. It is the reverse of `split_quaternion_to_matrix`.

**C#:** `double[] SplitQuaternionFromMatrix(ReadOnlySpan<double> m)`

**Inputs:**
- `m`: 4 numbers

**Result:** The split quaternion, 4 numbers.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### SplitQuaternionKind

**In plain words:** Tells you what kind the vector part of a split quaternion is: 1 for elliptic, 0 for parabolic (also when the vector part is zero) and -1 for hyperbolic.

**C#:** `int SplitQuaternionKind(ReadOnlySpan<double> q)`

**Inputs:**
- `q`: the split quaternion, 4 numbers

**Result:** The kind (unitless).

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### SplitQuaternionToMatrix

**In plain words:** Writes a split quaternion as a 2 by 2 matrix. You need it to use matrix tools on split quaternions.

**C#:** `double[] SplitQuaternionToMatrix(ReadOnlySpan<double> q)`

**Inputs:**
- `q`: 4 numbers

**Result:** The 4 matrix entries, row by row.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### SplitSin

**In plain words:** The split-complex sine (radians) of `z`.

**C#:** `double[] SplitSin(ReadOnlySpan<double> z)`

**Inputs:**
- `z`: 2 numbers

**Result:** The sine.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### SplitSqrt

**In plain words:** The split-complex square root (unitless) of `z`.

**C#:** `double[] SplitSqrt(ReadOnlySpan<double> z)`

**Inputs:**
- `z`: 2 numbers

**Result:** The square root.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### ToNullBasis

**In plain words:** Rewrites a split-complex number with two independent parts, one for each light-like direction. In these parts a product is a plain product of two numbers.

**C#:** `double[] ToNullBasis(ReadOnlySpan<double> z)`

**Inputs:**
- `z`: 2 numbers

**Result:** The null-basis coordinates.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### TrialityIdentityHolds

**In plain words:** Tests the triality identity for u, x and y.

**C#:** `bool TrialityIdentityHolds(ReadOnlySpan<double> u, ReadOnlySpan<double> x, ReadOnlySpan<double> y)`

**Inputs:**
- `u`: 8 numbers
- `x`: 8 numbers
- `y`: 8 numbers

**Result:** True when the identity holds.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### TrialityIdentityHoldsI64

**In plain words:** Tests the triality identity for u, x and y.

**C#:** `bool TrialityIdentityHoldsI64(ReadOnlySpan<long> u, ReadOnlySpan<long> x, ReadOnlySpan<long> y)`

**Inputs:**
- `u`: 8 numbers
- `x`: 8 numbers
- `y`: 8 numbers

**Result:** True when the identity holds.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### TrialityMatrices

**In plain words:** Gives the three matrices of the triality of u.

**C#:** `double[] TrialityMatrices(ReadOnlySpan<double> u)`

**Inputs:**
- `u`: 8 numbers

**Result:** The three triality matrices, 64 numbers each.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### TrialityMatricesI64

**In plain words:** Gives the three matrices of the triality of u.

**C#:** `long[] TrialityMatricesI64(ReadOnlySpan<long> u)`

**Inputs:**
- `u`: 8 numbers

**Result:** The three triality matrices, 64 numbers each.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### TwoTermZeroDivisorCount

**In plain words:** Counts the two-term zero divisors of the dimension 2^levels.

**C#:** `(ulong Elements, ulong Planes) TwoTermZeroDivisorCount(nuint levels)`

**Inputs:**
- `levels`: the number of gamma values

**Result:** The number of elements and the number of planes.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### TwoTermZeroDivisorPlanes

**In plain words:** Lists the planes of the two-term zero divisors of the dimension 2^levels.

**C#:** `byte[][] TwoTermZeroDivisorPlanes(nuint levels)`

**Inputs:**
- `levels`: the number of gamma values

**Result:** The planes, each a pair of indices.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### TwoTermZeroDivisors

**In plain words:** Lists the two-term zero-divisor pairs of the algebra. Each pair is six numbers `[i, j, s, k, l, t]` (dimensionless).

**C#:** `sbyte[][] TwoTermZeroDivisors(ReadOnlySpan<sbyte> sig)`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)

**Result:** The pairs, each an array of 6 numbers.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### Version

**In plain words:** Tells you the version of the C library that the assembly uses.

**C#:** `string Version()`

**Result:** The version text.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### ZeroDivisorFromOctonions

**In plain words:** Builds a zero divisor of dimension 16 from two orthonormal imaginary octonions.

**C#:** `double[] ZeroDivisorFromOctonions(ReadOnlySpan<double> a, ReadOnlySpan<double> b)`

**Inputs:**
- `a`: 7 numbers, a unit vector
- `b`: 7 numbers, a unit vector orthogonal to a

**Result:** The zero divisor of dimension 16, 16 numbers.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### ZeroDivisorWorkLen

**In plain words:** Gives the length of the work array of the zero divisor functions.

**C#:** `ulong ZeroDivisorWorkLen(nuint levels)`

**Inputs:**
- `levels`: the number of gamma values

**Result:** The length of the work array.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

## Integral octonions, zero divisors and octonion symmetries

An integral element is a `long[]` with DOUBLED coordinates (the value 1/2 is the number 1): 4 numbers for a Hurwitz quaternion, 8 for an integral octonion. `order` is the order of the integral octonions. A matrix of 8 by 8 is 64 numbers, row by row (`long` for the `I64` methods, `double` for the others). `Side` is `Side.Left` or `Side.Right`. Angles are in radians; other values have no unit. The record `DivRem` holds a quotient and a remainder; `ExpDerivation` holds a matrix and its defect. The methods of this part are listed above with the others.

### Example: division with remainder of integral octonions

```csharp
long[] a = [6, 2, 0, 0, 0, 0, 0, 0];
long[] b = [4, 2, 0, 0, 0, 0, 0, 0];
DivRem d = Algebras.OctonionDivRemRight(1, a, b);   // a = q b + r, the norm of r is below the norm of b
long[] q = d.Quotient;
long[] r = d.Remainder;
```

### Example: the zero divisors of dimension 32

```csharp
sbyte[] sig = [-1, -1, -1, -1, -1];
var v = new long[32];
v[1] = 1;
v[10] = 1;                                                          // e1 + e10
bool zd = Algebras.IsZeroDivisorIn(sig, Side.Left, v);              // true
long[][] annihilator = Algebras.AnnihilatorIn(sig, Side.Left, v);   // one basis vector in each row
var counts = Algebras.TwoTermZeroDivisorCount(5);                   // (588, 294): elements and planes
```


## Release notes

### Unreleased

- The C# binding calls the C library with source-generated `LibraryImport`.
- It has a method for each function of the C library, one exception class and the loader described above.

See the [full release notes](https://github.com/ricemath/ricemath-algebras/blob/main/CHANGELOG.md).
The binding version follows the version of the C library.

## Help

Report a problem on the [issues page](https://github.com/ricemath/ricemath-algebras/issues).
The source of this binding is in the [csharp folder](https://github.com/ricemath/ricemath-algebras/tree/main/csharp).

## Technical notes

The tests are a console program. They replay results of the C library, check the error values,
check that every function of the header has a method or a reason above, and call the methods from 4 threads.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-algebras/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-algebras/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
