# algebras

**Languages:** [Rust](https://github.com/ricemath/ricemath-algebras/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-algebras/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-algebras/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-algebras/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-algebras/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-algebras/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-algebras/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-algebras/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#ada) | [Kotlin](https://github.com/ricemath/ricemath-algebras/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-algebras/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-algebras/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-algebras/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-algebras/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-algebras/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-algebras/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-algebras/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-algebras/blob/main/vb/README.md)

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

Until then, build it from the source. The package is not on NuGet yet. Run these steps:

```sh
git clone https://github.com/ricemath/ricemath-algebras
cd ricemath-algebras
cargo build --release -p ricemath-algebras-capi
dotnet build csharp/src/RiceMath.Algebras.csproj
dotnet add <your project>.csproj reference csharp/src/RiceMath.Algebras.csproj
export RICEMATH_ALGEBRAS_LIB="$PWD/target/release/libricemath_algebras_capi.so"
```

The environment variable `RICEMATH_ALGEBRAS_LIB` names the C library file. On macOS the file is `libricemath_algebras_capi.dylib`. On Windows it is `ricemath_algebras_capi.dll`.

When the package is on NuGet, this command installs it:

```sh
dotnet add package RiceMath.Algebras
```

The workflow `.github/workflows/nuget.yml` builds and tests the package and uploads it as the artifact `nuget-package`. That is a build, not a release: the package is not on NuGet yet.

Then the package carries the C library `ricemath_algebras_capi`, so no library must be installed.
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

## More examples

An integral quaternion or octonion holds doubled coordinates: the value 1/2 is the number 1.
The first example divides two integral octonions of the order 1 with remainder.
The second example tests an element of dimension 32 for a zero divisor and counts the two-term zero divisors of that dimension.

```csharp
using RiceMath.Algebras;

long[] a = [10, 4, 2, 6, 0, 0, 0, 0];
long[] b = [4, 2, 0, 0, 0, 0, 0, 0];
var d = Algebras.OctonionDivRemRight(1, a, b);
Console.WriteLine($"quotient [{string.Join(", ", d.Quotient)}]");
Console.WriteLine($"remainder [{string.Join(", ", d.Remainder)}]");
sbyte[] sig = [-1, -1, -1, -1, -1];
var v = new long[32];
v[1] = 1;
v[10] = 1;
Console.WriteLine($"zero divisor {Algebras.IsZeroDivisorIn(sig, "left", v)}");
Console.WriteLine($"annihilator rows {Algebras.AnnihilatorIn(sig, "left", v).Length}");
var count = Algebras.TwoTermZeroDivisorCount(5);
Console.WriteLine($"two-term zero divisors [{count.Elements}, {count.Planes}]");
```

```text
quotient [5, -1, -1, 3, 0, 0, 0, 0]
remainder [-1, 1, 1, -1, 0, 0, 0, 0]
zero divisor True
annihilator rows 8
two-term zero divisors [588, 294]
```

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

The assembly has `125` methods:

- [`AnnihilatorAngles`](#annihilatorangles)
- [`AnnihilatorFloatIn`](#annihilatorfloatin)
- [`AnnihilatorIn`](#annihilatorin)
- [`Associator`](#associator)
- [`AssociatorInterval`](#associatorinterval)
- [`AutomorphismDefect`](#automorphismdefect)
- [`AutomorphismFromTriple`](#automorphismfromtriple)
- [`AutomorphismFromTripleFloat`](#automorphismfromtriplefloat)
- [`AutomorphismFromTripleI64`](#automorphismfromtriplei64)
- [`BalancedBracketing`](#balancedbracketing)
- [`BasisProduct`](#basisproduct)
- [`BigRatioNormalize`](#bigrationormalize)
- [`BracketingCount`](#bracketingcount)
- [`BracketingLength`](#bracketinglength)
- [`CheckExpression`](#checkexpression)
- [`Commutator`](#commutator)
- [`Conj`](#conj)
- [`ConjInterval`](#conjinterval)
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
- [`EvaluateInterval`](#evaluateinterval)
- [`Exp`](#exp)
- [`ExpDerivation`](#expderivation)
- [`FromEuler`](#fromeuler)
- [`FromNullBasis`](#fromnullbasis)
- [`FromRotationVector`](#fromrotationvector)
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
- [`IntervalInverse`](#intervalinverse)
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
- [`LeftBracketing`](#leftbracketing)
- [`LeftMulMatrix`](#leftmulmatrix)
- [`Ln`](#ln)
- [`MeanRotation`](#meanrotation)
- [`MoufangLeft`](#moufangleft)
- [`MoufangMiddle`](#moufangmiddle)
- [`MoufangRight`](#moufangright)
- [`Mul`](#mul)
- [`NextBracketing`](#nextbracketing)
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
- [`ProductAllOrdersInterval`](#productallordersinterval)
- [`QuaternionMul`](#quaternionmul)
- [`RatioNew`](#rationew)
- [`RightBracketing`](#rightbracketing)
- [`RightMulMatrix`](#rightmulmatrix)
- [`RotationFromMatrix`](#rotationfrommatrix)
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
- [`ToAxisAngle`](#toaxisangle)
- [`ToEuler`](#toeuler)
- [`ToNullBasis`](#tonullbasis)
- [`ToRotationVector`](#torotationvector)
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

**In plain words:** Gives the four angles of the annihilators of two zero divisors of dimension 16.

**C#:** `double[] AnnihilatorAngles(ReadOnlySpan<double> v, ReadOnlySpan<double> u)`

**Inputs:**
- `v`: the first zero divisor: 16 numbers
- `u`: the second zero divisor: 16 numbers

**Result:** The four angles, in radians.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### AnnihilatorFloatIn

**In plain words:** Gives a basis of the annihilator of the element.

**C#:** `double[][] AnnihilatorFloatIn(ReadOnlySpan<sbyte> sig, string side, ReadOnlySpan<double> v)`

**Inputs:**
- `sig`: the gamma values of the algebra: at most 6 values, each -1, 0 or 1
- `side`: the side: "left" or "right"
- `v`: the element: 2^n numbers for n gamma values

**Result:** The basis vectors of the annihilator, one per row.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### AnnihilatorIn

**In plain words:** Gives a basis of the annihilator of the element.

**C#:** `long[][] AnnihilatorIn(ReadOnlySpan<sbyte> sig, string side, ReadOnlySpan<long> v)`

**Inputs:**
- `sig`: the gamma values of the algebra: at most 6 values, each -1, 0 or 1
- `side`: the side: "left" or "right"
- `v`: the element: 2^n numbers for n gamma values, whole numbers (doubled coordinates)

**Result:** The basis vectors of the annihilator, one per row.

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

### AssociatorInterval

**In plain words:** Bounds (a b) c - a (b c).

**C#:** `Interval[] AssociatorInterval(ReadOnlySpan<sbyte> sig, ReadOnlySpan<Interval> a, ReadOnlySpan<Interval> b, ReadOnlySpan<Interval> c)`

**Inputs:**
- `sig`: The gamma values: at most six values from -1, 0 and 1.
- `a`: The intervals, elements flattened in input order.
- `b`: The intervals, elements flattened in input order.
- `c`: The intervals, elements flattened in input order.

**Result:** One interval per algebra component.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### AutomorphismDefect

**In plain words:** Gives how far a matrix is from a automorphism of the octonions.

**C#:** `double AutomorphismDefect(ReadOnlySpan<double> m)`

**Inputs:**
- `m`: the matrix of 8 by 8: 64 numbers row by row

**Result:** The defect, 0 for an exact automorphism.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### AutomorphismFromTriple

**In plain words:** Gives the automorphism matrix of a triple of octonions. The float form.

**C#:** `double[] AutomorphismFromTriple(ReadOnlySpan<double> u)`

**Inputs:**
- `u`: the triple: 24 real numbers

**Result:** The matrix of 8 by 8, 64 numbers row by row.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### AutomorphismFromTripleFloat

**In plain words:** Gives the automorphism matrix of a triple of octonions that is near a valid triple.

**C#:** `double[] AutomorphismFromTripleFloat(ReadOnlySpan<double> u, double tol)`

**Inputs:**
- `u`: the triple: 24 numbers
- `tol`: the tolerance, above 0

**Result:** The matrix of 8 by 8, 64 numbers row by row.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### AutomorphismFromTripleI64

**In plain words:** Gives the automorphism matrix of a triple of octonions. The exact (whole numbers) form.

**C#:** `long[] AutomorphismFromTripleI64(ReadOnlySpan<long> u)`

**Inputs:**
- `u`: the triple: 24 whole numbers

**Result:** The matrix of 8 by 8, 64 numbers row by row.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### BalancedBracketing

**In plain words:** Gives the balanced postfix product.

**C#:** `int[] BalancedBracketing(nuint n)`

**Inputs:**
- `n`: The positive number of factors.

**Result:** Postfix steps: input indices and -1 for multiplication.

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

### BigRatioNormalize

**In plain words:** Reduces a decimal fraction of arbitrary size.

**C#:** `string BigRatioNormalize(string x)`

**Inputs:**
- `x`: Decimal text p/q or p, with positive denominator; no embedded zero byte.

**Result:** The reduced fraction p/q.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### BracketingCount

**In plain words:** Gives the number of bracketings.

**C#:** `ulong BracketingCount(nuint n)`

**Inputs:**
- `n`: The positive number of factors.

**Result:** The count; overflow throws AlgebrasException.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### BracketingLength

**In plain words:** Gives the step count of a bracketing.

**C#:** `nuint BracketingLength(nuint n)`

**Inputs:**
- `n`: The positive number of factors.

**Result:** The count; overflow throws AlgebrasException.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### CheckExpression

**In plain words:** Checks a postfix expression.

**C#:** `nuint CheckExpression(ReadOnlySpan<int> steps, nuint inputCount)`

**Inputs:**
- `steps`: Input indices, -1 Mul, -2 Add, -3 Sub, -4 Neg, -5 Conj, -6 Inv.
- `inputCount`: The number of input elements.

**Result:** The required stack size in elements.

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

### ConjInterval

**In plain words:** Bounds the conjugate.

**C#:** `Interval[] ConjInterval(ReadOnlySpan<sbyte> sig, ReadOnlySpan<Interval> a)`

**Inputs:**
- `sig`: The gamma values: at most six values from -1, 0 and 1.
- `a`: The intervals, elements flattened in input order.

**Result:** One interval per algebra component.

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

**In plain words:** Gives the 14 derivation matrices that span the derivation algebra. The float form.

**C#:** `double[][] DerivationBasis()`

**Result:** 14 matrices, each 64 numbers row by row.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### DerivationBasisI64

**In plain words:** Gives the 14 derivation matrices that span the derivation algebra. The exact (whole numbers) form.

**C#:** `long[][] DerivationBasisI64()`

**Result:** 14 matrices, each 64 numbers row by row.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### DerivationDefect

**In plain words:** Gives how far a matrix is from a derivation of the octonions.

**C#:** `double DerivationDefect(ReadOnlySpan<double> m)`

**Inputs:**
- `m`: the matrix of 8 by 8: 64 numbers row by row

**Result:** The defect, 0 for an exact derivation.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### DerivationMatrix

**In plain words:** Gives the derivation matrix of an octonion pair. The float form.

**C#:** `double[] DerivationMatrix(ReadOnlySpan<double> a, ReadOnlySpan<double> b)`

**Inputs:**
- `a`: the first octonion: 8 real numbers
- `b`: the second octonion: 8 real numbers

**Result:** The matrix of 8 by 8, 64 numbers row by row.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### DerivationMatrixI64

**In plain words:** Gives the derivation matrix of an octonion pair. The exact (whole numbers) form.

**C#:** `long[] DerivationMatrixI64(ReadOnlySpan<long> a, ReadOnlySpan<long> b)`

**Inputs:**
- `a`: the first octonion: 8 whole numbers
- `b`: the second octonion: 8 whole numbers

**Result:** The matrix of 8 by 8, 64 numbers row by row.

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

### EvaluateInterval

**In plain words:** Evaluates a postfix interval expression.

**C#:** `Interval[] EvaluateInterval(ReadOnlySpan<sbyte> sig, ReadOnlySpan<int> steps, ReadOnlySpan<Interval> inputs, nuint inputCount)`

**Inputs:**
- `sig`: The gamma values: at most six values from -1, 0 and 1.
- `steps`: The postfix expression.
- `inputs`: The intervals, elements flattened in input order.
- `inputCount`: The number of elements in the flat array.

**Result:** One interval per algebra component.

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

**In plain words:** Gives the exponential of a derivation matrix.

**C#:** `ExpDerivationResult ExpDerivation(ReadOnlySpan<double> d)`

**Inputs:**
- `d`: the derivation matrix of 8 by 8: 64 numbers row by row

**Result:** The matrix and its defect.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### FromEuler

**In plain words:** Converts Euler angles to a quaternion.

**C#:** `double[] FromEuler(ReadOnlySpan<double> angles, int order)`

**Inputs:**
- `angles`: Angles in radians.
- `order`: Euler order: 0 xyz, 1 xzy, 2 yxz, 3 yzx, 4 zxy, 5 zyx, 6 xyx, 7 xzx, 8 yxy, 9 yzy, 10 zxz, 11 zyz.

**Result:** The quaternion (w, x, y, z).

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### FromNullBasis

**In plain words:** Turns the two light-like parts back into the usual two parts. It is the reverse of `to_null_basis`.

**C#:** `double[] FromNullBasis(ReadOnlySpan<double> p)`

**Inputs:**
- `p`: 2 numbers

**Result:** The split-complex number.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### FromRotationVector

**In plain words:** Converts an angle vector in radians to a quaternion.

**C#:** `double[] FromRotationVector(ReadOnlySpan<double> vector)`

**Inputs:**
- `vector`: 3 numbers; matrices are row major and quaternions are (w, x, y, z).

**Result:** 4 numbers.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### HurwitzCount

**In plain words:** Counts the Hurwitz quaternions of norm n.

**C#:** `ulong HurwitzCount(ulong n)`

**Inputs:**
- `n`: the norm, a whole number from 0

**Result:** The number of elements.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### HurwitzDivRemLeft

**In plain words:** Divides with remainder on the left: a = quotient b + remainder or a = b quotient + remainder as the library defines for the left side, with the remainder of smaller norm than b.

**C#:** `DivRem HurwitzDivRemLeft(ReadOnlySpan<long> a, ReadOnlySpan<long> b)`

**Inputs:**
- `a`: the dividend: the 4 doubled coordinates of the element (the value 1/2 is the number 1)
- `b`: the divisor, not zero: the 4 doubled coordinates of the element (the value 1/2 is the number 1)

**Result:** The quotient and the remainder.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### HurwitzDivRemRight

**In plain words:** Divides with remainder on the right: a = quotient b + remainder or a = b quotient + remainder as the library defines for the right side, with the remainder of smaller norm than b.

**C#:** `DivRem HurwitzDivRemRight(ReadOnlySpan<long> a, ReadOnlySpan<long> b)`

**Inputs:**
- `a`: the dividend: the 4 doubled coordinates of the element (the value 1/2 is the number 1)
- `b`: the divisor, not zero: the 4 doubled coordinates of the element (the value 1/2 is the number 1)

**Result:** The quotient and the remainder.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### HurwitzForEach

**In plain words:** Lists the Hurwitz quaternions of norm n. The list is held in memory: the library bounds n.

**C#:** `long[][] HurwitzForEach(ulong n)`

**Inputs:**
- `n`: the norm, a whole number from 0

**Result:** The elements, each in the same form.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### HurwitzMul

**In plain words:** Multiplies two Hurwitz quaternions.

**C#:** `long[] HurwitzMul(ReadOnlySpan<long> a, ReadOnlySpan<long> b)`

**Inputs:**
- `a`: the first factor: the 4 doubled coordinates of the element (the value 1/2 is the number 1)
- `b`: the second factor: the 4 doubled coordinates of the element (the value 1/2 is the number 1)

**Result:** The product, in the same form.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### HurwitzNearest

**In plain words:** Gives the Hurwitz quaternion nearest to a point.

**C#:** `long[] HurwitzNearest(ReadOnlySpan<double> p)`

**Inputs:**
- `p`: the point: 4 real coordinates (not doubled)

**Result:** The nearest element.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### HurwitzNearestExact

**In plain words:** Gives the Hurwitz quaternion nearest to a point with exact rational coordinates, with no rounding.

**C#:** `long[] HurwitzNearestExact(ReadOnlySpan<long> num, ReadOnlySpan<long> den)`

**Inputs:**
- `num`: the 4 numerators
- `den`: the 4 denominators, each above 0

**Result:** The nearest element.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### HurwitzNorm

**In plain words:** Gives the norm of a Hurwitz quaternion, as the library defines it for doubled coordinates.

**C#:** `long HurwitzNorm(ReadOnlySpan<long> a)`

**Inputs:**
- `a`: the 4 doubled coordinates of the element (the value 1/2 is the number 1)

**Result:** The norm.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### HurwitzUnit

**In plain words:** Gives a Hurwitz quaternion of norm 1 by its index.

**C#:** `long[] HurwitzUnit(nuint index)`

**Inputs:**
- `index`: the index of the unit, from 0

**Result:** The unit.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### IntegralOctonionMul

**In plain words:** Multiplies two integral octonions.

**C#:** `long[] IntegralOctonionMul(nuint order, ReadOnlySpan<long> a, ReadOnlySpan<long> b)`

**Inputs:**
- `order`: the order of the integral octonions (a whole number, checked by the library)
- `a`: the first factor: the 8 doubled coordinates of the element (the value 1/2 is the number 1)
- `b`: the second factor: the 8 doubled coordinates of the element (the value 1/2 is the number 1)

**Result:** The product, in the same form.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### IntervalInverse

**In plain words:** Bounds the inverse; a norm containing zero is rejected.

**C#:** `Interval[] IntervalInverse(ReadOnlySpan<sbyte> sig, ReadOnlySpan<Interval> a)`

**Inputs:**
- `sig`: The gamma values: at most six values from -1, 0 and 1.
- `a`: The intervals, elements flattened in input order.

**Result:** One interval per algebra component.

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

**In plain words:** Tests whether a matrix is a automorphism of the octonions. The float form.

**C#:** `bool IsAutomorphism(ReadOnlySpan<double> m)`

**Inputs:**
- `m`: the matrix of 8 by 8: 64 real numbers row by row

**Result:** True when it is.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### IsAutomorphismI64

**In plain words:** Tests whether a matrix is a automorphism of the octonions. The exact (whole numbers) form.

**C#:** `bool IsAutomorphismI64(ReadOnlySpan<long> m)`

**Inputs:**
- `m`: the matrix of 8 by 8: 64 whole numbers row by row

**Result:** True when it is.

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

**In plain words:** Tests whether a matrix is a derivation of the octonions. The float form.

**C#:** `bool IsDerivation(ReadOnlySpan<double> m)`

**Inputs:**
- `m`: the matrix of 8 by 8: 64 real numbers row by row

**Result:** True when it is.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### IsDerivationI64

**In plain words:** Tests whether a matrix is a derivation of the octonions. The exact (whole numbers) form.

**C#:** `bool IsDerivationI64(ReadOnlySpan<long> m)`

**Inputs:**
- `m`: the matrix of 8 by 8: 64 whole numbers row by row

**Result:** True when it is.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### IsFlexible

**In plain words:** Tells you if `(a*b)*a` equals `a*(b*a)` in this algebra.

**C#:** `bool IsFlexible(ReadOnlySpan<sbyte> sig)`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)

**Result:** True when the algebra has the property.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### IsHurwitz

**In plain words:** Tests whether the element is a Hurwitz quaternion.

**C#:** `bool IsHurwitz(ReadOnlySpan<long> x)`

**Inputs:**
- `x`: the 4 doubled coordinates of the element (the value 1/2 is the number 1)

**Result:** True when it is.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### IsIntegralOctonion

**In plain words:** Tests whether the element is a integral octonion.

**C#:** `bool IsIntegralOctonion(nuint order, ReadOnlySpan<long> x)`

**Inputs:**
- `order`: the order of the integral octonions (a whole number, checked by the library)
- `x`: the 8 doubled coordinates of the element (the value 1/2 is the number 1)

**Result:** True when it is.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### IsZeroDivisorFloatIn

**In plain words:** Tests whether the element is a zero divisor, with a float test that may not decide.

**C#:** `bool? IsZeroDivisorFloatIn(ReadOnlySpan<sbyte> sig, string side, ReadOnlySpan<double> v)`

**Inputs:**
- `sig`: the gamma values of the algebra: at most 6 values, each -1, 0 or 1
- `side`: the side: "left" or "right"
- `v`: the element: 2^n numbers for n gamma values

**Result:** True or false, or empty when the float test cannot decide.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### IsZeroDivisorIn

**In plain words:** Tests whether the element is a zero divisor.

**C#:** `bool IsZeroDivisorIn(ReadOnlySpan<sbyte> sig, string side, ReadOnlySpan<long> v)`

**Inputs:**
- `sig`: the gamma values of the algebra: at most 6 values, each -1, 0 or 1
- `side`: the side: "left" or "right"
- `v`: the element: 2^n numbers for n gamma values, whole numbers (doubled coordinates)

**Result:** True when it is a zero divisor.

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

### LeftBracketing

**In plain words:** Gives the left postfix product.

**C#:** `int[] LeftBracketing(nuint n)`

**Inputs:**
- `n`: The positive number of factors.

**Result:** Postfix steps: input indices and -1 for multiplication.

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

### MeanRotation

**In plain words:** Gives the weighted mean rotation.

**C#:** `double[] MeanRotation(ReadOnlySpan<double> quaternions, ReadOnlySpan<double> weights)`

**Inputs:**
- `quaternions`: Flattened quaternions: four numbers (w, x, y, z) per weight.
- `weights`: One nonnegative weight per quaternion; 1 to 64 entries with a positive sum.

**Result:** The mean quaternion (w, x, y, z).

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

### NextBracketing

**In plain words:** Advances a bracketing in place.

**C#:** `bool NextBracketing(Span<int> word)`

**Inputs:**
- `word`: The current postfix product; unchanged after the last bracketing.

**Result:** True if another bracketing was written.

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

**In plain words:** Counts the integral octonions of norm n.

**C#:** `ulong OctonionCount(ulong n)`

**Inputs:**
- `n`: the norm, a whole number from 0

**Result:** The number of elements.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### OctonionDivRemLeft

**In plain words:** Divides with remainder on the left: a = quotient b + remainder or a = b quotient + remainder as the library defines for the left side, with the remainder of smaller norm than b.

**C#:** `DivRem OctonionDivRemLeft(nuint order, ReadOnlySpan<long> a, ReadOnlySpan<long> b)`

**Inputs:**
- `order`: the order of the integral octonions (a whole number, checked by the library)
- `a`: the dividend: the 8 doubled coordinates of the element (the value 1/2 is the number 1)
- `b`: the divisor, not zero: the 8 doubled coordinates of the element (the value 1/2 is the number 1)

**Result:** The quotient and the remainder.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### OctonionDivRemRight

**In plain words:** Divides with remainder on the right: a = quotient b + remainder or a = b quotient + remainder as the library defines for the right side, with the remainder of smaller norm than b.

**C#:** `DivRem OctonionDivRemRight(nuint order, ReadOnlySpan<long> a, ReadOnlySpan<long> b)`

**Inputs:**
- `order`: the order of the integral octonions (a whole number, checked by the library)
- `a`: the dividend: the 8 doubled coordinates of the element (the value 1/2 is the number 1)
- `b`: the divisor, not zero: the 8 doubled coordinates of the element (the value 1/2 is the number 1)

**Result:** The quotient and the remainder.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### OctonionForEach

**In plain words:** Lists the integral octonions of norm n. The list is held in memory: the library bounds n.

**C#:** `long[][] OctonionForEach(nuint order, ulong n)`

**Inputs:**
- `order`: the order of the integral octonions (a whole number, checked by the library)
- `n`: the norm, a whole number from 0

**Result:** The elements, each in the same form.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### OctonionNearest

**In plain words:** Gives the integral octonion nearest to a point.

**C#:** `long[] OctonionNearest(nuint order, ReadOnlySpan<double> p)`

**Inputs:**
- `order`: the order of the integral octonions (a whole number, checked by the library)
- `p`: the point: 8 real coordinates (not doubled)

**Result:** The nearest element.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### OctonionNearestExact

**In plain words:** Gives the integral octonion nearest to a point with exact rational coordinates, with no rounding.

**C#:** `long[] OctonionNearestExact(nuint order, ReadOnlySpan<long> num, ReadOnlySpan<long> den)`

**Inputs:**
- `order`: the order of the integral octonions (a whole number, checked by the library)
- `num`: the 8 numerators
- `den`: the 8 denominators, each above 0

**Result:** The nearest element.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### OctonionNorm

**In plain words:** Gives the norm of a integral octonion, as the library defines it for doubled coordinates.

**C#:** `long OctonionNorm(nuint order, ReadOnlySpan<long> a)`

**Inputs:**
- `order`: the order of the integral octonions (a whole number, checked by the library)
- `a`: the 8 doubled coordinates of the element (the value 1/2 is the number 1)

**Result:** The norm.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### OctonionUnit

**In plain words:** Gives a integral octonion of norm 1 by its index.

**C#:** `long[] OctonionUnit(nuint order, nuint index)`

**Inputs:**
- `order`: the order of the integral octonions (a whole number, checked by the library)
- `index`: the index of the unit, from 0

**Result:** The unit.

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

### ProductAllOrdersInterval

**In plain words:** Bounds the product over every bracketing.

**C#:** `Interval[] ProductAllOrdersInterval(ReadOnlySpan<sbyte> sig, ReadOnlySpan<Interval> factors, nuint factorCount)`

**Inputs:**
- `sig`: The gamma values: at most six values from -1, 0 and 1.
- `factors`: The intervals, elements flattened in input order.
- `factorCount`: The number of elements in the flat array.

**Result:** One interval per algebra component.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### QuaternionMul

**In plain words:** Multiplies two quaternions.

**C#:** `double[] QuaternionMul(ReadOnlySpan<double> a, ReadOnlySpan<double> b)`

**Inputs:**
- `a`: The first quaternion: four numbers.
- `b`: The second quaternion: four numbers.

**Result:** The product (w, x, y, z).

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### RatioNew

**In plain words:** Reduces a fraction to lowest terms.

**C#:** `Ratio RatioNew(Int128 num, Int128 den)`

**Inputs:**
- `num`: The numerator.
- `den`: The nonzero denominator.

**Result:** The normalized fraction.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### RightBracketing

**In plain words:** Gives the right postfix product.

**C#:** `int[] RightBracketing(nuint n)`

**Inputs:**
- `n`: The positive number of factors.

**Result:** Postfix steps: input indices and -1 for multiplication.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### RightMulMatrix

**In plain words:** Gives the matrix that multiplies by `a` on the right.

**C#:** `double[] RightMulMatrix(ReadOnlySpan<sbyte> sig, ReadOnlySpan<double> a)`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
- `a`: an element, 2^n numbers

**Result:** The matrix, row by row, 4^n numbers.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### RotationFromMatrix

**In plain words:** Converts a proper rotation matrix to a quaternion.

**C#:** `double[] RotationFromMatrix(ReadOnlySpan<double> matrix)`

**Inputs:**
- `matrix`: 9 numbers; matrices are row major and quaternions are (w, x, y, z).

**Result:** 4 numbers.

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

### ToAxisAngle

**In plain words:** Converts a quaternion to an axis and angle.

**C#:** `(double[] Axis, double Angle) ToAxisAngle(ReadOnlySpan<double> q)`

**Inputs:**
- `q`: Four numbers (w, x, y, z).

**Result:** A unit axis and an angle in radians.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### ToEuler

**In plain words:** Converts a quaternion to Euler angles.

**C#:** `(double[] Angles, bool Gimbal) ToEuler(ReadOnlySpan<double> q, int order)`

**Inputs:**
- `q`: Quaternion (w, x, y, z).
- `order`: Euler order: 0 xyz, 1 xzy, 2 yxz, 3 yzx, 4 zxy, 5 zyx, 6 xyx, 7 xzx, 8 yxy, 9 yzy, 10 zxz, 11 zyz.

**Result:** The angles and gimbal lock flag.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### ToNullBasis

**In plain words:** Rewrites a split-complex number with two independent parts, one for each light-like direction. In these parts a product is a plain product of two numbers.

**C#:** `double[] ToNullBasis(ReadOnlySpan<double> z)`

**Inputs:**
- `z`: 2 numbers

**Result:** The null-basis coordinates.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### ToRotationVector

**In plain words:** Converts a quaternion to an angle vector in radians.

**C#:** `double[] ToRotationVector(ReadOnlySpan<double> q)`

**Inputs:**
- `q`: 4 numbers; matrices are row major and quaternions are (w, x, y, z).

**Result:** 3 numbers.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### TrialityIdentityHolds

**In plain words:** Tests the triality identity for a triple and two octonions. The float form.

**C#:** `bool TrialityIdentityHolds(ReadOnlySpan<double> u, ReadOnlySpan<double> x, ReadOnlySpan<double> y)`

**Inputs:**
- `u`: the triple: 24 real numbers
- `x`: the first octonion: 8 real numbers
- `y`: the second octonion: 8 real numbers

**Result:** True when the identity holds.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### TrialityIdentityHoldsI64

**In plain words:** Tests the triality identity for a triple and two octonions. The exact (whole numbers) form.

**C#:** `bool TrialityIdentityHoldsI64(ReadOnlySpan<long> u, ReadOnlySpan<long> x, ReadOnlySpan<long> y)`

**Inputs:**
- `u`: the triple: 24 whole numbers
- `x`: the first octonion: 8 whole numbers
- `y`: the second octonion: 8 whole numbers

**Result:** True when the identity holds.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### TrialityMatrices

**In plain words:** Gives the three triality matrices of a triple of octonions. The float form.

**C#:** `double[][] TrialityMatrices(ReadOnlySpan<double> u)`

**Inputs:**
- `u`: the triple: 24 real numbers

**Result:** 3 matrices, each 64 numbers row by row.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### TrialityMatricesI64

**In plain words:** Gives the three triality matrices of a triple of octonions. The exact (whole numbers) form.

**C#:** `long[][] TrialityMatricesI64(ReadOnlySpan<long> u)`

**Inputs:**
- `u`: the triple: 24 whole numbers

**Result:** 3 matrices, each 64 numbers row by row.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### TwoTermZeroDivisorCount

**In plain words:** Counts the two-term zero divisors of the Cayley-Dickson algebra of dimension 2^levels.

**C#:** `(nuint Elements, nuint Planes) TwoTermZeroDivisorCount(nuint levels)`

**Inputs:**
- `levels`: the number of doublings, at most 6

**Result:** The number of elements and the number of planes, in this order.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### TwoTermZeroDivisorPlanes

**In plain words:** Lists the planes of the two-term zero divisors of the Cayley-Dickson algebra of dimension 2^levels.

**C#:** `byte[][] TwoTermZeroDivisorPlanes(nuint levels)`

**Inputs:**
- `levels`: the number of doublings, at most 6

**Result:** The planes, each a pair of basis indices.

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

**In plain words:** Builds the zero divisor of dimension 16 from two octonions.

**C#:** `double[] ZeroDivisorFromOctonions(ReadOnlySpan<double> a, ReadOnlySpan<double> b)`

**Inputs:**
- `a`: the first octonion: 8 numbers
- `b`: the second octonion: 8 numbers

**Result:** The zero divisor: 16 numbers.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### ZeroDivisorWorkLen

**In plain words:** Gives the size of the work array that the zero-divisor tests need.

**C#:** `nuint ZeroDivisorWorkLen(nuint levels)`

**Inputs:**
- `levels`: the number of gamma values, at most 6

**Result:** The number of entries.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

## Rotations, intervals, exact values and tables

These methods call the functions of `ricemath_algebras_exact.h`. A length that is not right gives an `AlgebrasException` of the kind `INVALID_INPUT` with the name of the argument.

- `Rotate(q, v)`, `RotationToMatrix(q)`, `FromAxisAngle(axis, angle)`, `AngleBetween(a, b)` and `Slerp(a, b, t)` work with a quaternion `[w, x, y, z]`.
- `RotateU`, `ComposeU`, `InverseRotationU` and `MulU` are the forms with an uncertainty (`rm_algebras_rotate_u`, `rm_algebras_compose_u`, `rm_algebras_inverse_rotation_u` and `rm_algebras_mul_u`). Each gives the value and the covariance as an `UncertainResult`.
- `SplitOctonionMul(a, b)` is the fast product of two split octonions.
- `IntervalMul(sig, a, b)` and `IntervalNorm(sig, a)` take an element as an array of `Interval` values and give the bounds.
- `BigRatioQuotient(x, y)` divides two big fractions that are written as text; a zero divisor gives `NO_VALUE`. `RatioInverse(num, den)` gives the exact inverse of a fraction (`BigInteger`, 127 bits at most); zero gives `NO_VALUE`.
- `TableProduct(table, i, j)` gives the sign and the index of the product of two basis elements of the octonions (`rm_algebras_octonion_table_product`).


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
