# algebras

@LANGS@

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
