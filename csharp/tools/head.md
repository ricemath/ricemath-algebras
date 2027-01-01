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

The assembly has `{COUNT}` methods:

{INDEX}

### Functions without a C# method

These functions of the C library have no C# method:

- `rm_algebras_error_kind` and `rm_algebras_error_kind_name` read the status code of the C library.
  The binding turns each status code into an `ErrorKind`, so a status code never reaches the caller.

The C library has only the `double` form of each function, so the assembly has no `float` overload.
The C library has no callback, so the assembly has no delegate parameter.

