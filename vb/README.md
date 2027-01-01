# algebras

**Languages:** [Rust](https://github.com/ricemath/ricemath-algebras/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-algebras/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-algebras/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-algebras/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-algebras/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-algebras/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-algebras/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-algebras/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#ada) | [Kotlin](https://github.com/ricemath/ricemath-algebras/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-algebras/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-algebras/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-algebras/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-algebras/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-algebras/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-algebras/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-algebras/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-algebras/blob/main/vb/README.md)

This library does arithmetic with quaternions, octonions, sedenions and other numbers that have more than one part.

- A complex number has 2 parts, a quaternion has 4, an octonion has 8 and a sedenion has 16.
- You use such numbers to describe turns in space, motion in space-time and slopes of curves.
- A game maker uses quaternions to turn a 3D model without a flip.
- A physicist uses split-complex numbers to add speeds that are near the speed of light.
- A programmer uses dual numbers to get the exact slope of a formula.
- The library gives you the product, the inverse, the exponential and more for all these numbers.

Visual Basic uses the assembly `RiceMath.Algebras` of the [C# and .NET page](https://github.com/ricemath/ricemath-algebras/blob/main/csharp/README.md).
There is no second wrapper: a Visual Basic program calls the same static methods of the class `Algebras`.
This page is for VB.NET with .NET 10 or newer.
VBA in Office is not covered. For Excel, read the [Excel page](https://github.com/ricemath/ricemath-algebras/blob/main/docs/excel.md).

## Install

Install the assembly, version 0.1.2:

```sh
dotnet add package RiceMath.Algebras --version 0.1.2
```

If the registry does not have this version, build it from the source:

```sh
git clone https://github.com/ricemath/ricemath-algebras
cd ricemath-algebras
cargo build --release -p ricemath-algebras-capi
dotnet build csharp/src/RiceMath.Algebras.csproj
export RICEMATH_ALGEBRAS_LIB="$PWD/target/release/libricemath_algebras_capi.so"
```

Add a project reference to the assembly in your `.vbproj` file:

```xml
<ItemGroup>
  <ProjectReference Include="csharp/src/RiceMath.Algebras.csproj" />
</ItemGroup>
```

Use the real path from your project folder to `csharp/src/RiceMath.Algebras.csproj`.
The environment variable `RICEMATH_ALGEBRAS_LIB` names the C library file.
On macOS the file is `libricemath_algebras_capi.dylib`. On Windows it is `ricemath_algebras_capi.dll`.

## Quick start

An algebra is chosen by its signature, an `SByte()` of up to six values from -1, 0 and 1.
The signature `{CSByte(-1)}` is the complex numbers. An empty array is the real numbers.
An element is a `Double()` with the real part first.
This complete program multiplies two complex numbers and then shows an error.

```vb
Imports RiceMath.Algebras

Module Example
    Sub Main()
        Dim complex As SByte() = {CSByte(-1)}
        Dim product As Double() = Algebras.Mul(complex, {1.0, 2.0}, {3.0, 4.0})
        Console.WriteLine("(1 + 2i)(3 + 4i) = [" & String.Join(", ", product) & "]")
        Try
            Algebras.Inverse(complex, {0.0, 0.0})
        Catch e As AlgebrasException
            Console.WriteLine("kind: " & e.Kind.ToString())
            Console.WriteLine("message: " & e.Message)
        End Try
    End Sub
End Module
```

```text
(1 + 2i)(3 + 4i) = [-5, 10]
kind: NoValue
message: NO_VALUE: the element is 0
```

## Errors

A call that the library rejects throws `AlgebrasException`. Catch it with `Catch e As AlgebrasException`.
The property `Kind` is an `ErrorKind`:

- `InvalidInput`: an input is wrong, for example a wrong length, NaN or infinity.
- `NoValue`: the inputs are valid but the result does not exist, for example the inverse of zero.
- `NullPointer`: an argument of the C library is null.
- `Panic`: the library had an internal error.
- `UnknownError`: an error kind that this version does not know.

The properties `ArgumentPosition`, `Field` and `Reason` say which argument is at fault and why.
The properties `Expected`, `Found`, `Index`, `ExpectedValue` and `FoundValue` give numbers when the library has them.
The process does not stop on an error.

## Results with a standard deviation

Some methods take a covariance matrix for each input and give back a value with its covariance matrix.
These are `MulU`, `DivRightU`, `DivLeftU`, `EvaluateU`, `RotateU`, `ComposeU` and `InverseRotationU`.
Each gives an object with two fields:

- `Value`: the parts of the result.
- `Covariance`: the covariance matrix, row by row, with `Value.Length` squared numbers.

The standard deviation of part `i` is the square root of `Covariance(i * Value.Length + i)`.
The other numbers of the matrix say how the errors of two parts move together.
The result has the same unit as the input. The covariance has the square of that unit.

```vb
Dim u = Algebras.MulU(complex, a, covA, b, covB)
Dim deviation As Double = Math.Sqrt(u.Covariance(0 * u.Value.Length + 0))
```

## Functions

An element is a `Double()` with the real part first. A signature is an `SByte()` of up to six values from -1, 0 and 1.
All methods are `Shared` members of the class `Algebras`. Names are in PascalCase.
Arrays convert to the span types of the C# signatures without extra code.
Methods are safe to call from more than one thread.
Numbers have no physical unit unless the text says so. An angle is in radians.
A dual number `{a, b}` stores a value and a slope.
The arguments are the same as on the [C# and .NET page](https://github.com/ricemath/ricemath-algebras/blob/main/csharp/README.md#functions).

The assembly has `125` methods.

| Method | What it does |
| --- | --- |
| [`AnnihilatorAngles`](#annihilatorangles) | Gives the four angles of the annihilators of two zero divisors of dimension 16. |
| [`AnnihilatorFloatIn`](#annihilatorfloatin) | Gives a basis of the annihilator of the element. |
| [`AnnihilatorIn`](#annihilatorin) | Gives a basis of the annihilator of the element. |
| [`Associator`](#associator) | Tells you how much the grouping of three elements changes their product. |
| [`AssociatorInterval`](#associatorinterval) | Bounds (a b) c - a (b c). |
| [`AutomorphismDefect`](#automorphismdefect) | Gives how far a matrix is from a automorphism of the octonions. |
| [`AutomorphismFromTriple`](#automorphismfromtriple) | Gives the automorphism matrix of a triple of octonions. |
| [`AutomorphismFromTripleFloat`](#automorphismfromtriplefloat) | Gives the automorphism matrix of a triple of octonions that is near a valid triple. |
| [`AutomorphismFromTripleI64`](#automorphismfromtriplei64) | Gives the automorphism matrix of a triple of octonions. |
| [`BalancedBracketing`](#balancedbracketing) | Gives the balanced postfix product. |
| [`BasisProduct`](#basisproduct) | Tells you what you get when you multiply two basic building blocks of an algebra. |
| [`BigRatioNormalize`](#bigrationormalize) | Reduces a decimal fraction of arbitrary size. |
| [`BracketingCount`](#bracketingcount) | Gives the number of bracketings. |
| [`BracketingLength`](#bracketinglength) | Gives the step count of a bracketing. |
| [`CheckExpression`](#checkexpression) | Checks a postfix expression. |
| [`Commutator`](#commutator) | Tells you how much the order of two elements changes their product. |
| [`Conj`](#conj) | Flips the sign of every part of an element except its real part. |
| [`ConjInterval`](#conjinterval) | Bounds the conjugate. |
| [`Cos`](#cos) | The element cosine (radians). |
| [`Cosh`](#cosh) | The element hyperbolic cosine (dimensionless). |
| [`Cross7`](#cross7) | Gives a vector at a right angle to two vectors in seven dimensions. |
| [`DerivationBasis`](#derivationbasis) | Gives the 14 derivation matrices that span the derivation algebra. |
| [`DerivationBasisI64`](#derivationbasisi64) | Gives the 14 derivation matrices that span the derivation algebra. |
| [`DerivationDefect`](#derivationdefect) | Gives how far a matrix is from a derivation of the octonions. |
| [`DerivationMatrix`](#derivationmatrix) | Gives the derivation matrix of an octonion pair. |
| [`DerivationMatrixI64`](#derivationmatrixi64) | Gives the derivation matrix of an octonion pair. |
| [`DivLeft`](#divleft) | Divides `a` by `b` when `b` stands on the left. |
| [`DivRight`](#divright) | Divides `a` by `b` when `b` stands on the right. |
| [`DualAcos`](#dualacos) | The dual arc cosine: the value and its seeded derivative. |
| [`DualAcosh`](#dualacosh) | The dual inverse hyperbolic cosine: the value and its seeded derivative. |
| [`DualAsin`](#dualasin) | The dual arc sine: the value and its seeded derivative. |
| [`DualAsinh`](#dualasinh) | The dual inverse hyperbolic sine: the value and its seeded derivative. |
| [`DualAtan`](#dualatan) | Gives the angle whose tangent is the number, and its slope. |
| [`DualAtanh`](#dualatanh) | The dual inverse hyperbolic tangent: the value and its seeded derivative. |
| [`DualCos`](#dualcos) | Gives the cosine of a number and its slope. |
| [`DualCosh`](#dualcosh) | Gives the hyperbolic cosine of a number and its slope. |
| [`DualExpM1`](#dualexpm1) | The dual `exp(x) - 1`: the value and its seeded derivative. |
| [`DualLn1p`](#dualln1p) | The dual `ln(1 + x)`: the value and its seeded derivative. |
| [`DualPowf`](#dualpowf) | Raises a positive number to a real power and gives its slope. |
| [`DualSin`](#dualsin) | Gives the sine of a number and its slope. |
| [`DualSinh`](#dualsinh) | Gives the hyperbolic sine of a number and its slope. |
| [`DualSqrt`](#dualsqrt) | Gives the square root of a number and its slope. |
| [`DualTan`](#dualtan) | Gives the tangent of a number and its slope. |
| [`DualTanh`](#dualtanh) | Gives the hyperbolic tangent of a number and its slope. |
| [`EvaluateInterval`](#evaluateinterval) | Evaluates a postfix interval expression. |
| [`Exp`](#exp) | Gives `e` raised to an element. |
| [`ExpDerivation`](#expderivation) | Gives the exponential of a derivation matrix. |
| [`FromEuler`](#fromeuler) | Converts Euler angles to a quaternion. |
| [`FromNullBasis`](#fromnullbasis) | Turns the two light-like parts back into the usual two parts. |
| [`FromRotationVector`](#fromrotationvector) | Converts an angle vector in radians to a quaternion. |
| [`HurwitzCount`](#hurwitzcount) | Counts the Hurwitz quaternions of norm n. |
| [`HurwitzDivRemLeft`](#hurwitzdivremleft) | Divides with remainder on the left: a = quotient b + remainder or a = b quotient + remainder as the library defines for the left side, with the remainder of smaller norm than b. |
| [`HurwitzDivRemRight`](#hurwitzdivremright) | Divides with remainder on the right: a = quotient b + remainder or a = b quotient + remainder as the library defines for the right side, with the remainder of smaller norm than b. |
| [`HurwitzForEach`](#hurwitzforeach) | Lists the Hurwitz quaternions of norm n. |
| [`HurwitzMul`](#hurwitzmul) | Multiplies two Hurwitz quaternions. |
| [`HurwitzNearest`](#hurwitznearest) | Gives the Hurwitz quaternion nearest to a point. |
| [`HurwitzNearestExact`](#hurwitznearestexact) | Gives the Hurwitz quaternion nearest to a point with exact rational coordinates, with no rounding. |
| [`HurwitzNorm`](#hurwitznorm) | Gives the norm of a Hurwitz quaternion, as the library defines it for doubled coordinates. |
| [`HurwitzUnit`](#hurwitzunit) | Gives a Hurwitz quaternion of norm 1 by its index. |
| [`IntegralOctonionMul`](#integraloctonionmul) | Multiplies two integral octonions. |
| [`IntervalInverse`](#intervalinverse) | Bounds the inverse; a norm containing zero is rejected. |
| [`Inverse`](#inverse) | Tells you the element that undoes `a`, the same as 1 divided by `a`. |
| [`IsAlternative`](#isalternative) | Tells you if regrouping a product that repeats one element is safe in this algebra. |
| [`IsAssociative`](#isassociative) | Tells you if the grouping of a product never matters in this algebra. |
| [`IsAutomorphism`](#isautomorphism) | Tests whether a matrix is a automorphism of the octonions. |
| [`IsAutomorphismI64`](#isautomorphismi64) | Tests whether a matrix is a automorphism of the octonions. |
| [`IsCommutative`](#iscommutative) | Tells you if the order of a product never matters in this algebra. |
| [`IsComposition`](#iscomposition) | Tells you if the size of a product always equals the product of the sizes in this algebra. |
| [`IsDerivation`](#isderivation) | Tests whether a matrix is a derivation of the octonions. |
| [`IsDerivationI64`](#isderivationi64) | Tests whether a matrix is a derivation of the octonions. |
| [`IsFlexible`](#isflexible) | Tells you if `(a*b)*a` equals `a*(b*a)` in this algebra. |
| [`IsHurwitz`](#ishurwitz) | Tests whether the element is a Hurwitz quaternion. |
| [`IsIntegralOctonion`](#isintegraloctonion) | Tests whether the element is a integral octonion. |
| [`IsZeroDivisorFloatIn`](#iszerodivisorfloatin) | Tests whether the element is a zero divisor, with a float test that may not decide. |
| [`IsZeroDivisorIn`](#iszerodivisorin) | Tests whether the element is a zero divisor. |
| [`IsZeroDivisorPair`](#iszerodivisorpair) | Tests whether an ordered pair of nonzero elements is a zero-divisor pair, exactly. |
| [`LeftBracketing`](#leftbracketing) | Gives the left postfix product. |
| [`LeftMulMatrix`](#leftmulmatrix) | Gives the matrix that multiplies by `a` on the left. |
| [`Ln`](#ln) | Gives the natural logarithm of an element, the opposite of `exp`. |
| [`MeanRotation`](#meanrotation) | Gives the weighted mean rotation. |
| [`MoufangLeft`](#moufangleft) | The left Moufang defect (unitless). |
| [`MoufangMiddle`](#moufangmiddle) | The middle Moufang defect (unitless). |
| [`MoufangRight`](#moufangright) | The right Moufang defect (unitless). |
| [`Mul`](#mul) | Multiplies two elements of the same algebra. |
| [`NextBracketing`](#nextbracketing) | Advances a bracketing in place. |
| [`Norm`](#norm) | Tells you the squared size of an element. |
| [`OctonionCount`](#octonioncount) | Counts the integral octonions of norm n. |
| [`OctonionDivRemLeft`](#octoniondivremleft) | Divides with remainder on the left: a = quotient b + remainder or a = b quotient + remainder as the library defines for the left side, with the remainder of smaller norm than b. |
| [`OctonionDivRemRight`](#octoniondivremright) | Divides with remainder on the right: a = quotient b + remainder or a = b quotient + remainder as the library defines for the right side, with the remainder of smaller norm than b. |
| [`OctonionForEach`](#octonionforeach) | Lists the integral octonions of norm n. |
| [`OctonionNearest`](#octonionnearest) | Gives the integral octonion nearest to a point. |
| [`OctonionNearestExact`](#octonionnearestexact) | Gives the integral octonion nearest to a point with exact rational coordinates, with no rounding. |
| [`OctonionNorm`](#octonionnorm) | Gives the norm of a integral octonion, as the library defines it for doubled coordinates. |
| [`OctonionUnit`](#octonionunit) | Gives a integral octonion of norm 1 by its index. |
| [`Powf`](#powf) | Raises an element to a real power, such as 0.5 for a square root. |
| [`ProductAllOrdersInterval`](#productallordersinterval) | Bounds the product over every bracketing. |
| [`QuaternionMul`](#quaternionmul) | Multiplies two quaternions. |
| [`RatioNew`](#rationew) | Reduces a fraction to lowest terms. |
| [`RightBracketing`](#rightbracketing) | Gives the right postfix product. |
| [`RightMulMatrix`](#rightmulmatrix) | Gives the matrix that multiplies by `a` on the right. |
| [`RotationFromMatrix`](#rotationfrommatrix) | Converts a proper rotation matrix to a quaternion. |
| [`Sin`](#sin) | The element sine (radians). |
| [`Sinh`](#sinh) | The element hyperbolic sine (dimensionless). |
| [`SplitCos`](#splitcos) | The split-complex cosine (radians) of `z`. |
| [`SplitFromPolar`](#splitfrompolar) | Builds a split-complex number from a radius and a rapidity. |
| [`SplitPolar`](#splitpolar) | Turns a split-complex number into a radius and a boost size (rapidity). |
| [`SplitQuaternionFromMatrix`](#splitquaternionfrommatrix) | Reads a 2 by 2 matrix back as a split quaternion. |
| [`SplitQuaternionKind`](#splitquaternionkind) | Tells you what kind the vector part of a split quaternion is: 1 for elliptic, 0 for parabolic (also when the vector part is zero) and -1 for hyperbolic. |
| [`SplitQuaternionToMatrix`](#splitquaterniontomatrix) | Writes a split quaternion as a 2 by 2 matrix. |
| [`SplitSin`](#splitsin) | The split-complex sine (radians) of `z`. |
| [`SplitSqrt`](#splitsqrt) | The split-complex square root (unitless) of `z`. |
| [`ToAxisAngle`](#toaxisangle) | Converts a quaternion to an axis and angle. |
| [`ToEuler`](#toeuler) | Converts a quaternion to Euler angles. |
| [`ToNullBasis`](#tonullbasis) | Rewrites a split-complex number with two independent parts, one for each light-like direction. |
| [`ToRotationVector`](#torotationvector) | Converts a quaternion to an angle vector in radians. |
| [`TrialityIdentityHolds`](#trialityidentityholds) | Tests the triality identity for a triple and two octonions. |
| [`TrialityIdentityHoldsI64`](#trialityidentityholdsi64) | Tests the triality identity for a triple and two octonions. |
| [`TrialityMatrices`](#trialitymatrices) | Gives the three triality matrices of a triple of octonions. |
| [`TrialityMatricesI64`](#trialitymatricesi64) | Gives the three triality matrices of a triple of octonions. |
| [`TwoTermZeroDivisorCount`](#twotermzerodivisorcount) | Counts the two-term zero divisors of the Cayley-Dickson algebra of dimension 2^levels. |
| [`TwoTermZeroDivisorPlanes`](#twotermzerodivisorplanes) | Lists the planes of the two-term zero divisors of the Cayley-Dickson algebra of dimension 2^levels. |
| [`TwoTermZeroDivisors`](#twotermzerodivisors) | Lists the two-term zero-divisor pairs of the algebra. |
| [`Version`](#version) | Tells you the version of the C library that the assembly uses. |
| [`ZeroDivisorFromOctonions`](#zerodivisorfromoctonions) | Builds the zero divisor of dimension 16 from two octonions. |
| [`ZeroDivisorWorkLen`](#zerodivisorworklen) | Gives the size of the work array that the zero-divisor tests need. |

### AnnihilatorAngles

**In plain words:** Gives the four angles of the annihilators of two zero divisors of dimension 16.

**Visual Basic:** `Function AnnihilatorAngles(v As Double(), u As Double()) As Double()`

**Inputs:**
- `v`: the first zero divisor: 16 numbers
- `u`: the second zero divisor: 16 numbers

**Result:** The four angles, in radians.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### AnnihilatorFloatIn

**In plain words:** Gives a basis of the annihilator of the element.

**Visual Basic:** `Function AnnihilatorFloatIn(sig As SByte(), side As String, v As Double()) As Double()()`

**Inputs:**
- `sig`: the gamma values of the algebra: at most 6 values, each -1, 0 or 1
- `side`: the side: "left" or "right"
- `v`: the element: 2^n numbers for n gamma values

**Result:** The basis vectors of the annihilator, one per row.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### AnnihilatorIn

**In plain words:** Gives a basis of the annihilator of the element.

**Visual Basic:** `Function AnnihilatorIn(sig As SByte(), side As String, v As Long()) As Long()()`

**Inputs:**
- `sig`: the gamma values of the algebra: at most 6 values, each -1, 0 or 1
- `side`: the side: "left" or "right"
- `v`: the element: 2^n numbers for n gamma values, whole numbers (doubled coordinates)

**Result:** The basis vectors of the annihilator, one per row.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### Associator

**In plain words:** Tells you how much the grouping of three elements changes their product. The answer is zero when grouping does not matter.

**Visual Basic:** `Function Associator(sig As SByte(), a As Double(), b As Double(), c As Double()) As Double()`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
- `a`: an element, 2^n numbers
- `b`: an element, 2^n numbers
- `c`: an element, 2^n numbers

**Result:** The associator (a b) c - a (b c).

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### AssociatorInterval

**In plain words:** Bounds (a b) c - a (b c).

**Visual Basic:** `Function AssociatorInterval(sig As SByte(), a As Interval(), b As Interval(), c As Interval()) As Interval()`

**Inputs:**
- `sig`: The gamma values: at most six values from -1, 0 and 1.
- `a`: The intervals, elements flattened in input order.
- `b`: The intervals, elements flattened in input order.
- `c`: The intervals, elements flattened in input order.

**Result:** One interval per algebra component.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### AutomorphismDefect

**In plain words:** Gives how far a matrix is from a automorphism of the octonions.

**Visual Basic:** `Function AutomorphismDefect(m As Double()) As Double`

**Inputs:**
- `m`: the matrix of 8 by 8: 64 numbers row by row

**Result:** The defect, 0 for an exact automorphism.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### AutomorphismFromTriple

**In plain words:** Gives the automorphism matrix of a triple of octonions. The float form.

**Visual Basic:** `Function AutomorphismFromTriple(u As Double()) As Double()`

**Inputs:**
- `u`: the triple: 24 real numbers

**Result:** The matrix of 8 by 8, 64 numbers row by row.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### AutomorphismFromTripleFloat

**In plain words:** Gives the automorphism matrix of a triple of octonions that is near a valid triple.

**Visual Basic:** `Function AutomorphismFromTripleFloat(u As Double(), tol As Double) As Double()`

**Inputs:**
- `u`: the triple: 24 numbers
- `tol`: the tolerance, above 0

**Result:** The matrix of 8 by 8, 64 numbers row by row.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### AutomorphismFromTripleI64

**In plain words:** Gives the automorphism matrix of a triple of octonions. The exact (whole numbers) form.

**Visual Basic:** `Function AutomorphismFromTripleI64(u As Long()) As Long()`

**Inputs:**
- `u`: the triple: 24 whole numbers

**Result:** The matrix of 8 by 8, 64 numbers row by row.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### BalancedBracketing

**In plain words:** Gives the balanced postfix product.

**Visual Basic:** `Function BalancedBracketing(n As UIntPtr) As Integer()`

**Inputs:**
- `n`: The positive number of factors.

**Result:** Postfix steps: input indices and -1 for multiplication.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### BasisProduct

**In plain words:** Tells you what you get when you multiply two basic building blocks of an algebra. You need it when you build your own products from the blocks.

**Visual Basic:** `Function BasisProduct(gammas As SByte(), i As UIntPtr, j As UIntPtr) As BasisProduct`

**Inputs:**
- `gammas`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
- `i`: the index of the first basis element
- `j`: the index of the second basis element

**Result:** The sign and the index of the product.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### BigRatioNormalize

**In plain words:** Reduces a decimal fraction of arbitrary size.

**Visual Basic:** `Function BigRatioNormalize(x As String) As String`

**Inputs:**
- `x`: Decimal text p/q or p, with positive denominator; no embedded zero byte.

**Result:** The reduced fraction p/q.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### BracketingCount

**In plain words:** Gives the number of bracketings.

**Visual Basic:** `Function BracketingCount(n As UIntPtr) As ULong`

**Inputs:**
- `n`: The positive number of factors.

**Result:** The count; overflow throws AlgebrasException.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### BracketingLength

**In plain words:** Gives the step count of a bracketing.

**Visual Basic:** `Function BracketingLength(n As UIntPtr) As UIntPtr`

**Inputs:**
- `n`: The positive number of factors.

**Result:** The count; overflow throws AlgebrasException.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### CheckExpression

**In plain words:** Checks a postfix expression.

**Visual Basic:** `Function CheckExpression(steps As Integer(), inputCount As UIntPtr) As UIntPtr`

**Inputs:**
- `steps`: Input indices, -1 Mul, -2 Add, -3 Sub, -4 Neg, -5 Conj, -6 Inv.
- `inputCount`: The number of input elements.

**Result:** The required stack size in elements.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### Commutator

**In plain words:** Tells you how much the order of two elements changes their product. The answer is zero when order does not matter.

**Visual Basic:** `Function Commutator(sig As SByte(), a As Double(), b As Double()) As Double()`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
- `a`: an element, 2^n numbers
- `b`: an element, 2^n numbers

**Result:** The commutator a b - b a.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### Conj

**In plain words:** Flips the sign of every part of an element except its real part. You need it to find the partner that gives the squared size of an element.

**Visual Basic:** `Function Conj(sig As SByte(), a As Double()) As Double()`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
- `a`: an element, 2^n numbers

**Result:** The conjugate of a.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### ConjInterval

**In plain words:** Bounds the conjugate.

**Visual Basic:** `Function ConjInterval(sig As SByte(), a As Interval()) As Interval()`

**Inputs:**
- `sig`: The gamma values: at most six values from -1, 0 and 1.
- `a`: The intervals, elements flattened in input order.

**Result:** One interval per algebra component.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### Cos

**In plain words:** The element cosine (radians).

**Visual Basic:** `Function Cos(sig As SByte(), a As Double()) As Double()`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
- `a`: an element, 2^n numbers

**Result:** The cosine.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### Cosh

**In plain words:** The element hyperbolic cosine (dimensionless).

**Visual Basic:** `Function Cosh(sig As SByte(), a As Double()) As Double()`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
- `a`: an element, 2^n numbers

**Result:** The hyperbolic cosine.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### Cross7

**In plain words:** Gives a vector at a right angle to two vectors in seven dimensions. You need it for the 7D cross product of the octonions.

**Visual Basic:** `Function Cross7(u As Double(), v As Double()) As Double()`

**Inputs:**
- `u`: 7 numbers
- `v`: 7 numbers

**Result:** The cross product, 7 numbers.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### DerivationBasis

**In plain words:** Gives the 14 derivation matrices that span the derivation algebra. The float form.

**Visual Basic:** `Function DerivationBasis() As Double()()`

**Result:** 14 matrices, each 64 numbers row by row.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### DerivationBasisI64

**In plain words:** Gives the 14 derivation matrices that span the derivation algebra. The exact (whole numbers) form.

**Visual Basic:** `Function DerivationBasisI64() As Long()()`

**Result:** 14 matrices, each 64 numbers row by row.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### DerivationDefect

**In plain words:** Gives how far a matrix is from a derivation of the octonions.

**Visual Basic:** `Function DerivationDefect(m As Double()) As Double`

**Inputs:**
- `m`: the matrix of 8 by 8: 64 numbers row by row

**Result:** The defect, 0 for an exact derivation.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### DerivationMatrix

**In plain words:** Gives the derivation matrix of an octonion pair. The float form.

**Visual Basic:** `Function DerivationMatrix(a As Double(), b As Double()) As Double()`

**Inputs:**
- `a`: the first octonion: 8 real numbers
- `b`: the second octonion: 8 real numbers

**Result:** The matrix of 8 by 8, 64 numbers row by row.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### DerivationMatrixI64

**In plain words:** Gives the derivation matrix of an octonion pair. The exact (whole numbers) form.

**Visual Basic:** `Function DerivationMatrixI64(a As Long(), b As Long()) As Long()`

**Inputs:**
- `a`: the first octonion: 8 whole numbers
- `b`: the second octonion: 8 whole numbers

**Result:** The matrix of 8 by 8, 64 numbers row by row.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### DivLeft

**In plain words:** Divides `a` by `b` when `b` stands on the left. You need it to solve `b * x = a`.

**Visual Basic:** `Function DivLeft(sig As SByte(), a As Double(), b As Double()) As Double()`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
- `a`: an element, 2^n numbers
- `b`: an element, 2^n numbers

**Result:** The left quotient b^-1 a.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### DivRight

**In plain words:** Divides `a` by `b` when `b` stands on the right. You need it to solve `x * b = a`.

**Visual Basic:** `Function DivRight(sig As SByte(), a As Double(), b As Double()) As Double()`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
- `a`: an element, 2^n numbers
- `b`: an element, 2^n numbers

**Result:** The right quotient a b^-1.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### DualAcos

**In plain words:** The dual arc cosine: the value and its seeded derivative.

**Visual Basic:** `Function DualAcos(x As Double()) As Double()`

**Inputs:**
- `x`: the value and its seeded derivative, 2 numbers

**Result:** The arc cosine: the value and its derivative.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### DualAcosh

**In plain words:** The dual inverse hyperbolic cosine: the value and its seeded derivative.

**Visual Basic:** `Function DualAcosh(x As Double()) As Double()`

**Inputs:**
- `x`: the value and its seeded derivative, 2 numbers

**Result:** The inverse hyperbolic cosine: the value and its derivative.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### DualAsin

**In plain words:** The dual arc sine: the value and its seeded derivative.

**Visual Basic:** `Function DualAsin(x As Double()) As Double()`

**Inputs:**
- `x`: the value and its seeded derivative, 2 numbers

**Result:** The arc sine: the value and its derivative.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### DualAsinh

**In plain words:** The dual inverse hyperbolic sine: the value and its seeded derivative.

**Visual Basic:** `Function DualAsinh(x As Double()) As Double()`

**Inputs:**
- `x`: the value and its seeded derivative, 2 numbers

**Result:** The inverse hyperbolic sine: the value and its derivative.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### DualAtan

**In plain words:** Gives the angle whose tangent is the number, and its slope.

**Visual Basic:** `Function DualAtan(x As Double()) As Double()`

**Inputs:**
- `x`: the value and its seeded derivative, 2 numbers

**Result:** The arc tangent: the value and its derivative.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### DualAtanh

**In plain words:** The dual inverse hyperbolic tangent: the value and its seeded derivative.

**Visual Basic:** `Function DualAtanh(x As Double()) As Double()`

**Inputs:**
- `x`: the value and its seeded derivative, 2 numbers

**Result:** The inverse hyperbolic tangent: the value and its derivative.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### DualCos

**In plain words:** Gives the cosine of a number and its slope.

**Visual Basic:** `Function DualCos(x As Double()) As Double()`

**Inputs:**
- `x`: the value and its seeded derivative, 2 numbers

**Result:** The cosine: the value and its derivative.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### DualCosh

**In plain words:** Gives the hyperbolic cosine of a number and its slope.

**Visual Basic:** `Function DualCosh(x As Double()) As Double()`

**Inputs:**
- `x`: the value and its seeded derivative, 2 numbers

**Result:** The hyperbolic cosine: the value and its derivative.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### DualExpM1

**In plain words:** The dual `exp(x) - 1`: the value and its seeded derivative.

**Visual Basic:** `Function DualExpM1(x As Double()) As Double()`

**Inputs:**
- `x`: the value and its seeded derivative, 2 numbers

**Result:** Exp(x) - 1: the value and its derivative.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### DualLn1p

**In plain words:** The dual `ln(1 + x)`: the value and its seeded derivative.

**Visual Basic:** `Function DualLn1p(x As Double()) As Double()`

**Inputs:**
- `x`: the value and its seeded derivative, 2 numbers

**Result:** Ln(1 + x): the value and its derivative.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### DualPowf

**In plain words:** Raises a positive number to a real power and gives its slope. Use it when the power is not a whole number.

**Visual Basic:** `Function DualPowf(x As Double(), p As Double) As Double()`

**Inputs:**
- `x`: the value and its seeded derivative, 2 numbers
- `p`: the real power

**Result:** X to the real power p: the value and its derivative.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### DualSin

**In plain words:** Gives the sine of a number and its slope. Use it when you need the sine and its derivative in one call.

**Visual Basic:** `Function DualSin(x As Double()) As Double()`

**Inputs:**
- `x`: the value and its seeded derivative, 2 numbers

**Result:** The sine: the value and its derivative.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### DualSinh

**In plain words:** Gives the hyperbolic sine of a number and its slope.

**Visual Basic:** `Function DualSinh(x As Double()) As Double()`

**Inputs:**
- `x`: the value and its seeded derivative, 2 numbers

**Result:** The hyperbolic sine: the value and its derivative.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### DualSqrt

**In plain words:** Gives the square root of a number and its slope. Use it for a positive value only.

**Visual Basic:** `Function DualSqrt(x As Double()) As Double()`

**Inputs:**
- `x`: the value and its seeded derivative, 2 numbers

**Result:** The square root: the value and its derivative.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### DualTan

**In plain words:** Gives the tangent of a number and its slope.

**Visual Basic:** `Function DualTan(x As Double()) As Double()`

**Inputs:**
- `x`: the value and its seeded derivative, 2 numbers

**Result:** The tangent: the value and its derivative.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### DualTanh

**In plain words:** Gives the hyperbolic tangent of a number and its slope.

**Visual Basic:** `Function DualTanh(x As Double()) As Double()`

**Inputs:**
- `x`: the value and its seeded derivative, 2 numbers

**Result:** The hyperbolic tangent: the value and its derivative.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### EvaluateInterval

**In plain words:** Evaluates a postfix interval expression.

**Visual Basic:** `Function EvaluateInterval(sig As SByte(), steps As Integer(), inputs As Interval(), inputCount As UIntPtr) As Interval()`

**Inputs:**
- `sig`: The gamma values: at most six values from -1, 0 and 1.
- `steps`: The postfix expression.
- `inputs`: The intervals, elements flattened in input order.
- `inputCount`: The number of elements in the flat array.

**Result:** One interval per algebra component.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### Exp

**In plain words:** Gives `e` raised to an element. You need it to turn a small rotation or boost into a full one.

**Visual Basic:** `Function Exp(sig As SByte(), a As Double()) As Double()`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
- `a`: an element, 2^n numbers

**Result:** The exponential.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### ExpDerivation

**In plain words:** Gives the exponential of a derivation matrix.

**Visual Basic:** `Function ExpDerivation(d As Double()) As ExpDerivationResult`

**Inputs:**
- `d`: the derivation matrix of 8 by 8: 64 numbers row by row

**Result:** The matrix and its defect.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### FromEuler

**In plain words:** Converts Euler angles to a quaternion.

**Visual Basic:** `Function FromEuler(angles As Double(), order As Integer) As Double()`

**Inputs:**
- `angles`: Angles in radians.
- `order`: Euler order: 0 xyz, 1 xzy, 2 yxz, 3 yzx, 4 zxy, 5 zyx, 6 xyx, 7 xzx, 8 yxy, 9 yzy, 10 zxz, 11 zyz.

**Result:** The quaternion (w, x, y, z).

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### FromNullBasis

**In plain words:** Turns the two light-like parts back into the usual two parts. It is the reverse of `to_null_basis`.

**Visual Basic:** `Function FromNullBasis(p As Double()) As Double()`

**Inputs:**
- `p`: 2 numbers

**Result:** The split-complex number.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### FromRotationVector

**In plain words:** Converts an angle vector in radians to a quaternion.

**Visual Basic:** `Function FromRotationVector(vector As Double()) As Double()`

**Inputs:**
- `vector`: 3 numbers; matrices are row major and quaternions are (w, x, y, z).

**Result:** 4 numbers.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### HurwitzCount

**In plain words:** Counts the Hurwitz quaternions of norm n.

**Visual Basic:** `Function HurwitzCount(n As ULong) As ULong`

**Inputs:**
- `n`: the norm, a whole number from 0

**Result:** The number of elements.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### HurwitzDivRemLeft

**In plain words:** Divides with remainder on the left: a = quotient b + remainder or a = b quotient + remainder as the library defines for the left side, with the remainder of smaller norm than b.

**Visual Basic:** `Function HurwitzDivRemLeft(a As Long(), b As Long()) As DivRem`

**Inputs:**
- `a`: the dividend: the 4 doubled coordinates of the element (the value 1/2 is the number 1)
- `b`: the divisor, not zero: the 4 doubled coordinates of the element (the value 1/2 is the number 1)

**Result:** The quotient and the remainder.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### HurwitzDivRemRight

**In plain words:** Divides with remainder on the right: a = quotient b + remainder or a = b quotient + remainder as the library defines for the right side, with the remainder of smaller norm than b.

**Visual Basic:** `Function HurwitzDivRemRight(a As Long(), b As Long()) As DivRem`

**Inputs:**
- `a`: the dividend: the 4 doubled coordinates of the element (the value 1/2 is the number 1)
- `b`: the divisor, not zero: the 4 doubled coordinates of the element (the value 1/2 is the number 1)

**Result:** The quotient and the remainder.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### HurwitzForEach

**In plain words:** Lists the Hurwitz quaternions of norm n. The list is held in memory: the library bounds n.

**Visual Basic:** `Function HurwitzForEach(n As ULong) As Long()()`

**Inputs:**
- `n`: the norm, a whole number from 0

**Result:** The elements, each in the same form.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### HurwitzMul

**In plain words:** Multiplies two Hurwitz quaternions.

**Visual Basic:** `Function HurwitzMul(a As Long(), b As Long()) As Long()`

**Inputs:**
- `a`: the first factor: the 4 doubled coordinates of the element (the value 1/2 is the number 1)
- `b`: the second factor: the 4 doubled coordinates of the element (the value 1/2 is the number 1)

**Result:** The product, in the same form.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### HurwitzNearest

**In plain words:** Gives the Hurwitz quaternion nearest to a point.

**Visual Basic:** `Function HurwitzNearest(p As Double()) As Long()`

**Inputs:**
- `p`: the point: 4 real coordinates (not doubled)

**Result:** The nearest element.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### HurwitzNearestExact

**In plain words:** Gives the Hurwitz quaternion nearest to a point with exact rational coordinates, with no rounding.

**Visual Basic:** `Function HurwitzNearestExact(num As Long(), den As Long()) As Long()`

**Inputs:**
- `num`: the 4 numerators
- `den`: the 4 denominators, each above 0

**Result:** The nearest element.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### HurwitzNorm

**In plain words:** Gives the norm of a Hurwitz quaternion, as the library defines it for doubled coordinates.

**Visual Basic:** `Function HurwitzNorm(a As Long()) As Long`

**Inputs:**
- `a`: the 4 doubled coordinates of the element (the value 1/2 is the number 1)

**Result:** The norm.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### HurwitzUnit

**In plain words:** Gives a Hurwitz quaternion of norm 1 by its index.

**Visual Basic:** `Function HurwitzUnit(index As UIntPtr) As Long()`

**Inputs:**
- `index`: the index of the unit, from 0

**Result:** The unit.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### IntegralOctonionMul

**In plain words:** Multiplies two integral octonions.

**Visual Basic:** `Function IntegralOctonionMul(order As UIntPtr, a As Long(), b As Long()) As Long()`

**Inputs:**
- `order`: the order of the integral octonions (a whole number, checked by the library)
- `a`: the first factor: the 8 doubled coordinates of the element (the value 1/2 is the number 1)
- `b`: the second factor: the 8 doubled coordinates of the element (the value 1/2 is the number 1)

**Result:** The product, in the same form.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### IntervalInverse

**In plain words:** Bounds the inverse; a norm containing zero is rejected.

**Visual Basic:** `Function IntervalInverse(sig As SByte(), a As Interval()) As Interval()`

**Inputs:**
- `sig`: The gamma values: at most six values from -1, 0 and 1.
- `a`: The intervals, elements flattened in input order.

**Result:** One interval per algebra component.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### Inverse

**In plain words:** Tells you the element that undoes `a`, the same as 1 divided by `a`. You need it to solve `a * x = 1`.

**Visual Basic:** `Function Inverse(sig As SByte(), a As Double()) As Double()`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
- `a`: an element, 2^n numbers

**Result:** The inverse of a.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### IsAlternative

**In plain words:** Tells you if regrouping a product that repeats one element is safe in this algebra. The octonions pass; the sedenions do not.

**Visual Basic:** `Function IsAlternative(sig As SByte()) As Boolean`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)

**Result:** True when the algebra has the property.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### IsAssociative

**In plain words:** Tells you if the grouping of a product never matters in this algebra. The quaternions pass; the octonions do not.

**Visual Basic:** `Function IsAssociative(sig As SByte()) As Boolean`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)

**Result:** True when the algebra has the property.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### IsAutomorphism

**In plain words:** Tests whether a matrix is a automorphism of the octonions. The float form.

**Visual Basic:** `Function IsAutomorphism(m As Double()) As Boolean`

**Inputs:**
- `m`: the matrix of 8 by 8: 64 real numbers row by row

**Result:** True when it is.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### IsAutomorphismI64

**In plain words:** Tests whether a matrix is a automorphism of the octonions. The exact (whole numbers) form.

**Visual Basic:** `Function IsAutomorphismI64(m As Long()) As Boolean`

**Inputs:**
- `m`: the matrix of 8 by 8: 64 whole numbers row by row

**Result:** True when it is.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### IsCommutative

**In plain words:** Tells you if the order of a product never matters in this algebra. The real and complex numbers pass; the quaternions do not.

**Visual Basic:** `Function IsCommutative(sig As SByte()) As Boolean`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)

**Result:** True when the algebra has the property.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### IsComposition

**In plain words:** Tells you if the size of a product always equals the product of the sizes in this algebra. You need it to know if the algebra keeps sizes under products.

**Visual Basic:** `Function IsComposition(sig As SByte()) As Boolean`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)

**Result:** True when the algebra has the property.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### IsDerivation

**In plain words:** Tests whether a matrix is a derivation of the octonions. The float form.

**Visual Basic:** `Function IsDerivation(m As Double()) As Boolean`

**Inputs:**
- `m`: the matrix of 8 by 8: 64 real numbers row by row

**Result:** True when it is.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### IsDerivationI64

**In plain words:** Tests whether a matrix is a derivation of the octonions. The exact (whole numbers) form.

**Visual Basic:** `Function IsDerivationI64(m As Long()) As Boolean`

**Inputs:**
- `m`: the matrix of 8 by 8: 64 whole numbers row by row

**Result:** True when it is.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### IsFlexible

**In plain words:** Tells you if `(a*b)*a` equals `a*(b*a)` in this algebra.

**Visual Basic:** `Function IsFlexible(sig As SByte()) As Boolean`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)

**Result:** True when the algebra has the property.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### IsHurwitz

**In plain words:** Tests whether the element is a Hurwitz quaternion.

**Visual Basic:** `Function IsHurwitz(x As Long()) As Boolean`

**Inputs:**
- `x`: the 4 doubled coordinates of the element (the value 1/2 is the number 1)

**Result:** True when it is.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### IsIntegralOctonion

**In plain words:** Tests whether the element is a integral octonion.

**Visual Basic:** `Function IsIntegralOctonion(order As UIntPtr, x As Long()) As Boolean`

**Inputs:**
- `order`: the order of the integral octonions (a whole number, checked by the library)
- `x`: the 8 doubled coordinates of the element (the value 1/2 is the number 1)

**Result:** True when it is.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### IsZeroDivisorFloatIn

**In plain words:** Tests whether the element is a zero divisor, with a float test that may not decide.

**Visual Basic:** `Function IsZeroDivisorFloatIn(sig As SByte(), side As String, v As Double()) As Boolean?`

**Inputs:**
- `sig`: the gamma values of the algebra: at most 6 values, each -1, 0 or 1
- `side`: the side: "left" or "right"
- `v`: the element: 2^n numbers for n gamma values

**Result:** True or false, or empty when the float test cannot decide.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### IsZeroDivisorIn

**In plain words:** Tests whether the element is a zero divisor.

**Visual Basic:** `Function IsZeroDivisorIn(sig As SByte(), side As String, v As Long()) As Boolean`

**Inputs:**
- `sig`: the gamma values of the algebra: at most 6 values, each -1, 0 or 1
- `side`: the side: "left" or "right"
- `v`: the element: 2^n numbers for n gamma values, whole numbers (doubled coordinates)

**Result:** True when it is a zero divisor.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### IsZeroDivisorPair

**In plain words:** Tests whether an ordered pair of nonzero elements is a zero-divisor pair, exactly.

**Visual Basic:** `Function IsZeroDivisorPair(sig As SByte(), a As Double(), b As Double()) As Boolean`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
- `a`: the first element
- `b`: the second element

**Result:** True when the product of the pair is zero.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### LeftBracketing

**In plain words:** Gives the left postfix product.

**Visual Basic:** `Function LeftBracketing(n As UIntPtr) As Integer()`

**Inputs:**
- `n`: The positive number of factors.

**Result:** Postfix steps: input indices and -1 for multiplication.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### LeftMulMatrix

**In plain words:** Gives the matrix that multiplies by `a` on the left. You need it to run a product as a matrix by vector product.

**Visual Basic:** `Function LeftMulMatrix(sig As SByte(), a As Double()) As Double()`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
- `a`: an element, 2^n numbers

**Result:** The matrix, row by row, 4^n numbers.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### Ln

**In plain words:** Gives the natural logarithm of an element, the opposite of `exp`. You need it to find the rotation or boost that leads to an element.

**Visual Basic:** `Function Ln(sig As SByte(), a As Double()) As Double()`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
- `a`: an element, 2^n numbers

**Result:** The principal logarithm.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### MeanRotation

**In plain words:** Gives the weighted mean rotation.

**Visual Basic:** `Function MeanRotation(quaternions As Double(), weights As Double()) As Double()`

**Inputs:**
- `quaternions`: Flattened quaternions: four numbers (w, x, y, z) per weight.
- `weights`: One nonnegative weight per quaternion; 1 to 64 entries with a positive sum.

**Result:** The mean quaternion (w, x, y, z).

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### MoufangLeft

**In plain words:** The left Moufang defect (unitless).

**Visual Basic:** `Function MoufangLeft(sig As SByte(), x As Double(), y As Double(), z As Double()) As Double()`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
- `x`: an element, 2^n numbers
- `y`: an element, 2^n numbers
- `z`: an element, 2^n numbers

**Result:** The left Moufang defect.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### MoufangMiddle

**In plain words:** The middle Moufang defect (unitless).

**Visual Basic:** `Function MoufangMiddle(sig As SByte(), x As Double(), y As Double(), z As Double()) As Double()`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
- `x`: an element, 2^n numbers
- `y`: an element, 2^n numbers
- `z`: an element, 2^n numbers

**Result:** The middle Moufang defect.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### MoufangRight

**In plain words:** The right Moufang defect (unitless).

**Visual Basic:** `Function MoufangRight(sig As SByte(), x As Double(), y As Double(), z As Double()) As Double()`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
- `x`: an element, 2^n numbers
- `y`: an element, 2^n numbers
- `z`: an element, 2^n numbers

**Result:** The right Moufang defect.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### Mul

**In plain words:** Multiplies two elements of the same algebra. You need it to combine two rotations, two split numbers or any two elements.

**Visual Basic:** `Function Mul(sig As SByte(), a As Double(), b As Double()) As Double()`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
- `a`: an element, 2^n numbers
- `b`: an element, 2^n numbers

**Result:** The product a b.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### NextBracketing

**In plain words:** Advances a bracketing in place.

**Visual Basic:** `Function NextBracketing(word As Integer()) As Boolean`

**Inputs:**
- `word`: The current postfix product; unchanged after the last bracketing.

**Result:** True if another bracketing was written.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### Norm

**In plain words:** Tells you the squared size of an element. It is the number that you divide by when you invert an element.

**Visual Basic:** `Function Norm(sig As SByte(), a As Double()) As Double`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
- `a`: an element

**Result:** The norm (unitless).

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### OctonionCount

**In plain words:** Counts the integral octonions of norm n.

**Visual Basic:** `Function OctonionCount(n As ULong) As ULong`

**Inputs:**
- `n`: the norm, a whole number from 0

**Result:** The number of elements.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### OctonionDivRemLeft

**In plain words:** Divides with remainder on the left: a = quotient b + remainder or a = b quotient + remainder as the library defines for the left side, with the remainder of smaller norm than b.

**Visual Basic:** `Function OctonionDivRemLeft(order As UIntPtr, a As Long(), b As Long()) As DivRem`

**Inputs:**
- `order`: the order of the integral octonions (a whole number, checked by the library)
- `a`: the dividend: the 8 doubled coordinates of the element (the value 1/2 is the number 1)
- `b`: the divisor, not zero: the 8 doubled coordinates of the element (the value 1/2 is the number 1)

**Result:** The quotient and the remainder.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### OctonionDivRemRight

**In plain words:** Divides with remainder on the right: a = quotient b + remainder or a = b quotient + remainder as the library defines for the right side, with the remainder of smaller norm than b.

**Visual Basic:** `Function OctonionDivRemRight(order As UIntPtr, a As Long(), b As Long()) As DivRem`

**Inputs:**
- `order`: the order of the integral octonions (a whole number, checked by the library)
- `a`: the dividend: the 8 doubled coordinates of the element (the value 1/2 is the number 1)
- `b`: the divisor, not zero: the 8 doubled coordinates of the element (the value 1/2 is the number 1)

**Result:** The quotient and the remainder.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### OctonionForEach

**In plain words:** Lists the integral octonions of norm n. The list is held in memory: the library bounds n.

**Visual Basic:** `Function OctonionForEach(order As UIntPtr, n As ULong) As Long()()`

**Inputs:**
- `order`: the order of the integral octonions (a whole number, checked by the library)
- `n`: the norm, a whole number from 0

**Result:** The elements, each in the same form.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### OctonionNearest

**In plain words:** Gives the integral octonion nearest to a point.

**Visual Basic:** `Function OctonionNearest(order As UIntPtr, p As Double()) As Long()`

**Inputs:**
- `order`: the order of the integral octonions (a whole number, checked by the library)
- `p`: the point: 8 real coordinates (not doubled)

**Result:** The nearest element.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### OctonionNearestExact

**In plain words:** Gives the integral octonion nearest to a point with exact rational coordinates, with no rounding.

**Visual Basic:** `Function OctonionNearestExact(order As UIntPtr, num As Long(), den As Long()) As Long()`

**Inputs:**
- `order`: the order of the integral octonions (a whole number, checked by the library)
- `num`: the 8 numerators
- `den`: the 8 denominators, each above 0

**Result:** The nearest element.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### OctonionNorm

**In plain words:** Gives the norm of a integral octonion, as the library defines it for doubled coordinates.

**Visual Basic:** `Function OctonionNorm(order As UIntPtr, a As Long()) As Long`

**Inputs:**
- `order`: the order of the integral octonions (a whole number, checked by the library)
- `a`: the 8 doubled coordinates of the element (the value 1/2 is the number 1)

**Result:** The norm.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### OctonionUnit

**In plain words:** Gives a integral octonion of norm 1 by its index.

**Visual Basic:** `Function OctonionUnit(order As UIntPtr, index As UIntPtr) As Long()`

**Inputs:**
- `order`: the order of the integral octonions (a whole number, checked by the library)
- `index`: the index of the unit, from 0

**Result:** The unit.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### Powf

**In plain words:** Raises an element to a real power, such as 0.5 for a square root. You need it for smooth steps between two rotations.

**Visual Basic:** `Function Powf(sig As SByte(), a As Double(), p As Double) As Double()`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
- `a`: an element, 2^n numbers
- `p`: the real power

**Result:** A to the real power p.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### ProductAllOrdersInterval

**In plain words:** Bounds the product over every bracketing.

**Visual Basic:** `Function ProductAllOrdersInterval(sig As SByte(), factors As Interval(), factorCount As UIntPtr) As Interval()`

**Inputs:**
- `sig`: The gamma values: at most six values from -1, 0 and 1.
- `factors`: The intervals, elements flattened in input order.
- `factorCount`: The number of elements in the flat array.

**Result:** One interval per algebra component.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### QuaternionMul

**In plain words:** Multiplies two quaternions.

**Visual Basic:** `Function QuaternionMul(a As Double(), b As Double()) As Double()`

**Inputs:**
- `a`: The first quaternion: four numbers.
- `b`: The second quaternion: four numbers.

**Result:** The product (w, x, y, z).

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### RatioNew

**In plain words:** Reduces a fraction to lowest terms.

**Visual Basic:** `Function RatioNew(num As Int128, den As Int128) As Ratio`

**Inputs:**
- `num`: The numerator.
- `den`: The nonzero denominator.

**Result:** The normalized fraction.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### RightBracketing

**In plain words:** Gives the right postfix product.

**Visual Basic:** `Function RightBracketing(n As UIntPtr) As Integer()`

**Inputs:**
- `n`: The positive number of factors.

**Result:** Postfix steps: input indices and -1 for multiplication.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### RightMulMatrix

**In plain words:** Gives the matrix that multiplies by `a` on the right.

**Visual Basic:** `Function RightMulMatrix(sig As SByte(), a As Double()) As Double()`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
- `a`: an element, 2^n numbers

**Result:** The matrix, row by row, 4^n numbers.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### RotationFromMatrix

**In plain words:** Converts a proper rotation matrix to a quaternion.

**Visual Basic:** `Function RotationFromMatrix(matrix As Double()) As Double()`

**Inputs:**
- `matrix`: 9 numbers; matrices are row major and quaternions are (w, x, y, z).

**Result:** 4 numbers.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### Sin

**In plain words:** The element sine (radians).

**Visual Basic:** `Function Sin(sig As SByte(), a As Double()) As Double()`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
- `a`: an element, 2^n numbers

**Result:** The sine.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### Sinh

**In plain words:** The element hyperbolic sine (dimensionless).

**Visual Basic:** `Function Sinh(sig As SByte(), a As Double()) As Double()`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)
- `a`: an element, 2^n numbers

**Result:** The hyperbolic sine.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### SplitCos

**In plain words:** The split-complex cosine (radians) of `z`.

**Visual Basic:** `Function SplitCos(z As Double()) As Double()`

**Inputs:**
- `z`: 2 numbers

**Result:** The cosine.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### SplitFromPolar

**In plain words:** Builds a split-complex number from a radius and a rapidity. It is the reverse of `split_polar`.

**Visual Basic:** `Function SplitFromPolar(rho As Double, phi As Double) As Double()`

**Inputs:**
- `rho`: the radius
- `phi`: the hyperbolic angle

**Result:** The split-complex number, 2 numbers.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### SplitPolar

**In plain words:** Turns a split-complex number into a radius and a boost size (rapidity). You need it to read how far and how fast something moves.

**Visual Basic:** `Function SplitPolar(z As Double()) As Double()`

**Inputs:**
- `z`: 2 numbers

**Result:** The polar form [rho, phi].

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### SplitQuaternionFromMatrix

**In plain words:** Reads a 2 by 2 matrix back as a split quaternion. It is the reverse of `split_quaternion_to_matrix`.

**Visual Basic:** `Function SplitQuaternionFromMatrix(m As Double()) As Double()`

**Inputs:**
- `m`: 4 numbers

**Result:** The split quaternion, 4 numbers.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### SplitQuaternionKind

**In plain words:** Tells you what kind the vector part of a split quaternion is: 1 for elliptic, 0 for parabolic (also when the vector part is zero) and -1 for hyperbolic.

**Visual Basic:** `Function SplitQuaternionKind(q As Double()) As Integer`

**Inputs:**
- `q`: the split quaternion, 4 numbers

**Result:** The kind (unitless).

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### SplitQuaternionToMatrix

**In plain words:** Writes a split quaternion as a 2 by 2 matrix. You need it to use matrix tools on split quaternions.

**Visual Basic:** `Function SplitQuaternionToMatrix(q As Double()) As Double()`

**Inputs:**
- `q`: 4 numbers

**Result:** The 4 matrix entries, row by row.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### SplitSin

**In plain words:** The split-complex sine (radians) of `z`.

**Visual Basic:** `Function SplitSin(z As Double()) As Double()`

**Inputs:**
- `z`: 2 numbers

**Result:** The sine.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### SplitSqrt

**In plain words:** The split-complex square root (unitless) of `z`.

**Visual Basic:** `Function SplitSqrt(z As Double()) As Double()`

**Inputs:**
- `z`: 2 numbers

**Result:** The square root.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### ToAxisAngle

**In plain words:** Converts a quaternion to an axis and angle.

**Visual Basic:** `Function ToAxisAngle(q As Double()) As (double[] Axis, double Angle)`

**Inputs:**
- `q`: Four numbers (w, x, y, z).

**Result:** A unit axis and an angle in radians.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### ToEuler

**In plain words:** Converts a quaternion to Euler angles.

**Visual Basic:** `Function ToEuler(q As Double(), order As Integer) As (double[] Angles, bool Gimbal)`

**Inputs:**
- `q`: Quaternion (w, x, y, z).
- `order`: Euler order: 0 xyz, 1 xzy, 2 yxz, 3 yzx, 4 zxy, 5 zyx, 6 xyx, 7 xzx, 8 yxy, 9 yzy, 10 zxz, 11 zyz.

**Result:** The angles and gimbal lock flag.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### ToNullBasis

**In plain words:** Rewrites a split-complex number with two independent parts, one for each light-like direction. In these parts a product is a plain product of two numbers.

**Visual Basic:** `Function ToNullBasis(z As Double()) As Double()`

**Inputs:**
- `z`: 2 numbers

**Result:** The null-basis coordinates.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### ToRotationVector

**In plain words:** Converts a quaternion to an angle vector in radians.

**Visual Basic:** `Function ToRotationVector(q As Double()) As Double()`

**Inputs:**
- `q`: 4 numbers; matrices are row major and quaternions are (w, x, y, z).

**Result:** 3 numbers.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### TrialityIdentityHolds

**In plain words:** Tests the triality identity for a triple and two octonions. The float form.

**Visual Basic:** `Function TrialityIdentityHolds(u As Double(), x As Double(), y As Double()) As Boolean`

**Inputs:**
- `u`: the triple: 24 real numbers
- `x`: the first octonion: 8 real numbers
- `y`: the second octonion: 8 real numbers

**Result:** True when the identity holds.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### TrialityIdentityHoldsI64

**In plain words:** Tests the triality identity for a triple and two octonions. The exact (whole numbers) form.

**Visual Basic:** `Function TrialityIdentityHoldsI64(u As Long(), x As Long(), y As Long()) As Boolean`

**Inputs:**
- `u`: the triple: 24 whole numbers
- `x`: the first octonion: 8 whole numbers
- `y`: the second octonion: 8 whole numbers

**Result:** True when the identity holds.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### TrialityMatrices

**In plain words:** Gives the three triality matrices of a triple of octonions. The float form.

**Visual Basic:** `Function TrialityMatrices(u As Double()) As Double()()`

**Inputs:**
- `u`: the triple: 24 real numbers

**Result:** 3 matrices, each 64 numbers row by row.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### TrialityMatricesI64

**In plain words:** Gives the three triality matrices of a triple of octonions. The exact (whole numbers) form.

**Visual Basic:** `Function TrialityMatricesI64(u As Long()) As Long()()`

**Inputs:**
- `u`: the triple: 24 whole numbers

**Result:** 3 matrices, each 64 numbers row by row.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### TwoTermZeroDivisorCount

**In plain words:** Counts the two-term zero divisors of the Cayley-Dickson algebra of dimension 2^levels.

**Visual Basic:** `Function TwoTermZeroDivisorCount(levels As UIntPtr) As (nuint Elements, nuint Planes)`

**Inputs:**
- `levels`: the number of doublings, at most 6

**Result:** The number of elements and the number of planes, in this order.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### TwoTermZeroDivisorPlanes

**In plain words:** Lists the planes of the two-term zero divisors of the Cayley-Dickson algebra of dimension 2^levels.

**Visual Basic:** `Function TwoTermZeroDivisorPlanes(levels As UIntPtr) As Byte()()`

**Inputs:**
- `levels`: the number of doublings, at most 6

**Result:** The planes, each a pair of basis indices.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### TwoTermZeroDivisors

**In plain words:** Lists the two-term zero-divisor pairs of the algebra. Each pair is six numbers `[i, j, s, k, l, t]` (dimensionless).

**Visual Basic:** `Function TwoTermZeroDivisors(sig As SByte()) As SByte()()`

**Inputs:**
- `sig`: the gamma values of the algebra: an array of at most 6 values, each -1, 0 or 1 (empty for the real numbers)

**Result:** The pairs, each an array of 6 numbers.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### Version

**In plain words:** Tells you the version of the C library that the assembly uses.

**Visual Basic:** `Function Version() As String`

**Result:** The version text.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### ZeroDivisorFromOctonions

**In plain words:** Builds the zero divisor of dimension 16 from two octonions.

**Visual Basic:** `Function ZeroDivisorFromOctonions(a As Double(), b As Double()) As Double()`

**Inputs:**
- `a`: the first octonion: 8 numbers
- `b`: the second octonion: 8 numbers

**Result:** The zero divisor: 16 numbers.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.

### ZeroDivisorWorkLen

**In plain words:** Gives the size of the work array that the zero-divisor tests need.

**Visual Basic:** `Function ZeroDivisorWorkLen(levels As UIntPtr) As UIntPtr`

**Inputs:**
- `levels`: the number of gamma values, at most 6

**Result:** The number of entries.

**It fails when:** the library rejects an input. The method throws `AlgebrasException`.
## Release notes

No release yet.

## Help

Report a problem on the [issues page](https://github.com/ricemath/ricemath-algebras/issues).
The source of this page is in the [vb folder](https://github.com/ricemath/ricemath-algebras/tree/main/vb).

## Technical notes

The tests are a plain Visual Basic program. They replay results of the C library, check the error values
and check that every method on this page exists in the assembly.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-algebras/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-algebras/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
