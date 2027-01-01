# Ada library ricemath_algebras
**Languages:** [Rust](https://github.com/ricemath/ricemath-algebras/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-algebras/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-algebras/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-algebras/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-algebras/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-algebras/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-algebras/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-algebras/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-algebras/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-algebras/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-algebras/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-algebras/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-algebras/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-algebras/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-algebras/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-algebras/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-algebras/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-algebras/blob/main/vb/README.md)
This native Ada 2022 library works with complex numbers, quaternions, octonions, split numbers and dual numbers. It computes products, inverses, elementary functions and slopes. A signature selects up to six doublings, or 64 coefficients.
## Install
The Ada crate is `ricemath_algebras`, version 0.1.2. Install it with:
```sh
alr with ricemath_algebras
```
If the registry does not have this version, build it from the source. Clone `https://github.com/ricemath/ricemath-algebras`, then run in your application folder:
```sh
alr with ricemath_algebras --use=<path of the copy>/ada
```
Or import the project file `ada/ricemath_algebras.gpr` with `with "ricemath_algebras";` in your GPR project and build with `gprbuild`. AUnit is needed only for the tests.
To build and test the copy, run from the repository root:
```sh
gprbuild -j2 -p -P ada/ricemath_algebras.gpr -XRICEMATH_ADA_BUILD="$PWD/target/ada"
gprbuild -j2 -p -P ada/tests/ricemath_algebras_tests.gpr -XRICEMATH_ADA_BUILD="$PWD/target/ada"
target/ada/tests/run_tests
```
In your application project, import `ada/ricemath_algebras.gpr` by its path. Set `RICEMATH_ADA_BUILD` to an absolute build folder outside `ada/`. Use an Ada 2022 compiler and GPRbuild. This library has no C wrapper or run-time package dependency.
## Types, units and limits
Instantiate each numeric package at library level so that its error texts remain alive. Use `Float` or `Long_Float`. Below, `Cd`, `D`, `L`, `U`, `M`, `SC` and `SQ` mean instances of `Ricemath_Algebras.Cd`, `Division`, `Exp_Log`, `Dual`, `Matrix`, `Split_Complex` and `Split_Quaternion`. `RT` means an instance of `Ricemath_Algebras.Rotation`. `P` means `Ricemath_Algebras.Properties`; `F` means `Ricemath_Algebras.Long_Float_Types`. Use `Ricemath_Algebras.Signatures` and `Ricemath_Algebras.Errors` for the shared types.
`Real` is the chosen float type. Each package has its own array types. `Element` is indexed by any `Natural` range. Its length is `Dim (Sig)`, with the real part first. Output arrays need at least that length; matrix outputs need `Dim (Sig)**2` slots. Extra output slots stay unchanged. `Pair` has indices 1 .. 2; `Quad` has indices 1 .. 4. `Int_Pair` and `Int_Quad` use checked `Long_Long_Integer` coefficients. `Result` has `Item` and `Err`; `Kind_Result` has `Class` and `Err`. Read results only on success.
A `Signature` has `Gammas : Gamma_Array` (six entries, each -1 .. 1) and `Levels : Level_Count` (0 .. 6). Only the first `Levels` entries are used. Named constants are `Real`, `Complex`, `Quaternion`, `Octonion`, `Sedenion`, `Split_Complex`, `Dual`, `Split_Quaternion` and `Split_Octonion`. Coefficients have unit 1. Circular angles use radians; rapidities have unit 1.
`Error.Kind` is `No_Error`, `Invalid_Input` or `No_Value`. Inputs are checked in argument order. Wrong lengths, short output arrays and nonfinite inputs give `Invalid_Input`. Overflow or a missing mathematical answer gives `No_Value`. Never use an output after an error. An Ada subtype constraint can raise `Constraint_Error` before a call.
## Checked example
Use the library-level instances in `ada/examples/example_types.ads`. Save this program as `algebras_example.adb`. The AUnit project includes `ada/examples/`. To build it as a main program, run `gprbuild -j2 -p -P ada/tests/ricemath_algebras_tests.gpr -XRICEMATH_ADA_BUILD="$PWD/target/ada" algebras_example.adb`, then `target/ada/tests/algebras_example`. The AUnit test checks the source and each output line below.
```ada
with Ada.Text_IO;                  use Ada.Text_IO;
with Ricemath_Algebras.Errors;     use Ricemath_Algebras.Errors;
with Ricemath_Algebras.Signatures; use Ricemath_Algebras.Signatures;
with Example_Types;                use Example_Types;
with Ricemath_Algebras.Properties;

procedure Algebras_Example with SPARK_Mode => Off is
   --  The example uses float arithmetic and text output.
   O : D.Element (0 .. 3) := [others => 0.0];
   V : L.Element (0 .. 1) := [others => 0.0];
   E : Error;
   N : Long_Float;
   R : constant U.Result := U.Dual_Sqrt ([4.0, 1.0]);
begin
   D.C.Mul (Quaternion, [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], O, E);
   pragma Assert (E.Kind = No_Error);
   Put_Line ("i j has k coefficient" & Integer'Image (Integer (O (3))));
   D.C.Norm (Quaternion, O, N, E);
   pragma Assert (E.Kind = No_Error);
   Put_Line ("norm" & Integer'Image (Integer (N)));
   L.Exp (Complex, [0.0, 0.0], V, E);
   pragma Assert (E.Kind = No_Error);
   Put_Line ("exp(0)" & Integer'Image (Integer (V (0))));
   pragma Assert (R.Err.Kind = No_Error);
   Put_Line
     ("sqrt derivative x 4" & Integer'Image (Integer (R.Item (2) * 4.0)));
   Put_Line
     ("quaternions associative: "
      & Boolean'Image
          (Ricemath_Algebras.Properties.Is_Associative (Quaternion)));
   D.Inverse (Quaternion, [0.0, 0.0, 0.0, 0.0], O, E);
   Put_Line (Display (E));
end Algebras_Example;
```
Output:
```text
i j has k coefficient 1
norm 1
exp(0) 1
sqrt derivative x 4 1
quaternions associative: TRUE
no value: the element is 0
```
## Functions
Calls show parameter types and result types. Examples are Ada statements. Declare each result with the type in the call. Element outputs use the instance's `Element (0 .. 3)` initialized to zero, unless stated otherwise. Use `E : Error`, `N : Real`, `Sign : Integer`, `Index : Natural`, `Flag : Boolean`, `Pairs : M.Pair_List (0 .. 1)` and `Count : Natural` where named. Error constructors take library-level aliased text references. `Value` has the declared return type.
### Check
**In plain words:** Checks the length and finite coefficients of an element. **Call:** `Cd.Check (Sig : Signature; Name : Text; A : Element) return Error`. **Units:** 1. **Limits:** Finite coefficients; dimension 1 .. 64. **Errors:** Invalid_Input names Name for a wrong length or nonfinite coefficient. **Example:** `E := Cd.Check (Quaternion, Name, [1.0, 0.0, 0.0, 0.0]);`
### Basis_Product
**In plain words:** Tells you what you get when you multiply two basic building blocks of an algebra. You need it when you build your own products from the blocks. **Call:** `Cd.Basis_Product (Sig : Signature; I, J : Integer; S : out Integer; K : out Natural; Err : out Error)`. **Units:** 1. **Limits:** I,J in 0 .. Dim (Sig)-1; S is -1, 0 or 1; K is the basis index. **Errors:** Invalid_Input for an index outside the basis. **Example:** `Cd.Basis_Product (Quaternion, 1, 2, Sign, Index, E);`
### Sign
**In plain words:** Returns the sign of a basis product. **Call:** `Cd.Sign (Sig : Signature; I, J : Natural) return Integer`. **Units:** 1. **Limits:** Indices below Dim (Sig). **Errors:** None within the index limit. **Example:** `Value := Cd.Sign (Quaternion, 1, 2);`
### Weight
**In plain words:** Returns the norm weight of a basis coefficient. **Call:** `Cd.Weight (Sig : Signature; I : Natural) return Integer`. **Units:** 1. **Limits:** Indices below Dim (Sig). **Errors:** None within the index limit. **Example:** `Value := Cd.Weight (Quaternion, 1);`
### Mul
**In plain words:** Multiplies two elements of the same algebra. You need it to combine two rotations, two split numbers or any two elements. **Call:** `Cd.Mul (Sig : Signature; A, B : Element; Item : in out Element; Err : out Error)`. **Units:** 1. **Limits:** Finite coefficients; dimension 1 .. 64. **Errors:** Invalid_Input for wrong lengths, short output or nonfinite input; No_Value for nonfinite arithmetic. **Example:** `Cd.Mul (Quaternion, [1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], O, E);`
### Conj
**In plain words:** Flips the sign of every part of an element except its real part. You need it to find the partner that gives the squared size of an element. **Call:** `Cd.Conj (Sig : Signature; A : Element; Item : in out Element; Err : out Error)`. **Units:** 1. **Limits:** Finite coefficients; dimension 1 .. 64. **Errors:** Invalid_Input for wrong lengths, short output or nonfinite input; No_Value for nonfinite arithmetic. **Example:** `Cd.Conj (Quaternion, [1.0, 0.0, 0.0, 0.0], O, E);`
### Norm
**In plain words:** Tells you the squared size of an element. It is the number that you divide by when you invert an element. **Call:** `Cd.Norm (Sig : Signature; A : Element; Result : out Real; Err : out Error)`. **Units:** 1. **Limits:** Finite coefficients; dimension 1 .. 64. **Errors:** Invalid_Input for wrong lengths, short output or nonfinite input; No_Value for nonfinite arithmetic. **Example:** `Cd.Norm (Quaternion, [1.0, 0.0, 0.0, 0.0], N, E);`
### Inverse
**In plain words:** Tells you the element that undoes `a`, the same as 1 divided by `a`. You need it to solve `a * x = 1`. **Call:** `D.Inverse (Sig : Signature; A : Element; O : in out Element; E : out Error)`. **Units:** 1. **Limits:** Finite coefficients; dimension 1 .. 64. **Errors:** Invalid_Input for wrong lengths, short output or nonfinite input; No_Value for nonfinite arithmetic. No_Value for a zero element or zero norm in the divisor. **Example:** `D.Inverse (Quaternion, [1.0, 0.0, 0.0, 0.0], O, E);`
### Div_Right
**In plain words:** Divides `a` by `b` when `b` stands on the right. You need it to solve `x * b = a`. **Call:** `D.Div_Right (Sig : Signature; A, B : Element; O : in out Element; E : out Error)`. **Units:** 1. **Limits:** Finite coefficients; dimension 1 .. 64. **Errors:** Invalid_Input for wrong lengths, short output or nonfinite input; No_Value for nonfinite arithmetic. No_Value for a zero element or zero norm in the divisor. **Example:** `D.Div_Right (Quaternion, [1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], O, E);`
### Div_Left
**In plain words:** Divides `a` by `b` when `b` stands on the left. You need it to solve `b * x = a`. **Call:** `D.Div_Left (Sig : Signature; A, B : Element; O : in out Element; E : out Error)`. **Units:** 1. **Limits:** Finite coefficients; dimension 1 .. 64. **Errors:** Invalid_Input for wrong lengths, short output or nonfinite input; No_Value for nonfinite arithmetic. No_Value for a zero element or zero norm in the divisor. **Example:** `D.Div_Left (Quaternion, [1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], O, E);`
### Commutator
**In plain words:** Tells you how much the order of two elements changes their product. The answer is zero when order does not matter. **Call:** `D.Commutator (Sig : Signature; A, B : Element; O : in out Element; E : out Error)`. **Units:** 1. **Limits:** Finite coefficients; dimension 1 .. 64. **Errors:** Invalid_Input for wrong lengths, short output or nonfinite input; No_Value for nonfinite arithmetic. **Example:** `D.Commutator (Quaternion, [1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], O, E);`
### Associator
**In plain words:** Tells you how much the grouping of three elements changes their product. The answer is zero when grouping does not matter. **Call:** `D.Associator (Sig : Signature; A, B, C : Element; O : in out Element; E : out Error)`. **Units:** 1. **Limits:** Finite coefficients; dimension 1 .. 64. **Errors:** Invalid_Input for wrong lengths, short output or nonfinite input; No_Value for nonfinite arithmetic. **Example:** `D.Associator (Quaternion, [1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], O, E);`
### Moufang_Left
**In plain words:** Measures how far three elements are from the left Moufang law. The result is zero in an octonion algebra. You need it to test an algebra that is not associative. **Call:** `D.Moufang_Left (Sig : Signature; X, Y, Z : Element; O : in out Element; E : out Error)`. **Units:** 1. **Limits:** Finite coefficients; dimension 1 .. 64. **Errors:** Invalid_Input for wrong lengths, short output or nonfinite input; No_Value for nonfinite arithmetic. **Example:** `D.Moufang_Left (Quaternion, [1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], O, E);`
### Moufang_Right
**In plain words:** Measures how far three elements are from the right Moufang law. The result is zero in an octonion algebra. **Call:** `D.Moufang_Right (Sig : Signature; X, Y, Z : Element; O : in out Element; E : out Error)`. **Units:** 1. **Limits:** Finite coefficients; dimension 1 .. 64. **Errors:** Invalid_Input for wrong lengths, short output or nonfinite input; No_Value for nonfinite arithmetic. **Example:** `D.Moufang_Right (Quaternion, [1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], O, E);`
### Moufang_Middle
**In plain words:** Measures how far three elements are from the middle Moufang law. The result is zero in an octonion algebra. **Call:** `D.Moufang_Middle (Sig : Signature; X, Y, Z : Element; O : in out Element; E : out Error)`. **Units:** 1. **Limits:** Finite coefficients; dimension 1 .. 64. **Errors:** Invalid_Input for wrong lengths, short output or nonfinite input; No_Value for nonfinite arithmetic. **Example:** `D.Moufang_Middle (Quaternion, [1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], O, E);`
### Exp
**In plain words:** Gives `e` raised to an element. You need it to turn a small rotation or boost into a full one. **Call:** `L.Exp (Sg : Signature; A : Element; O : in out Element; E : out Error)`. **Units:** 1. **Limits:** Finite coefficients; dimension 1 .. 64. **Errors:** Invalid_Input for wrong lengths, short output or nonfinite input; No_Value for nonfinite arithmetic. **Example:** `L.Exp (Quaternion, [1.0, 0.0, 0.0, 0.0], O, E);`
### Ln
**In plain words:** Gives the natural logarithm of an element, the opposite of `exp`. You need it to find the rotation or boost that leads to an element. **Call:** `L.Ln (Sg : Signature; A : Element; O : in out Element; E : out Error)`. **Units:** 1. **Limits:** Finite coefficients; dimension 1 .. 64. **Errors:** Invalid_Input for wrong lengths, short output or nonfinite input; No_Value for nonfinite arithmetic. No_Value for zero, negative reals or outside the positive cone. Powf uses the Ln domain even when P = 0. **Example:** `L.Ln (Quaternion, [1.0, 0.0, 0.0, 0.0], O, E);`
### Powf
**In plain words:** Raises an element to a real power, such as 0.5 for a square root. You need it for smooth steps between two rotations. **Call:** `L.Powf (Sg : Signature; A : Element; P : Real; O : in out Element; E : out Error)`. **Units:** 1. **Limits:** Finite coefficients; dimension 1 .. 64. **Errors:** Invalid_Input for wrong lengths, short output or nonfinite input; No_Value for nonfinite arithmetic. No_Value for zero, negative reals or outside the positive cone. Powf uses the Ln domain even when P = 0. **Example:** `L.Powf (Quaternion, [1.0, 0.0, 0.0, 0.0], 2.0, O, E);`
### Sin
**In plain words:** Gives the sine of an element of any algebra. You need it when the argument is not a plain number. **Call:** `L.Sin (Sg : Signature; A : Element; O : in out Element; E : out Error)`. **Units:** Input angle rad; output 1. **Limits:** Finite coefficients; dimension 1 .. 64. **Errors:** Invalid_Input for wrong lengths, short output or nonfinite input; No_Value for nonfinite arithmetic. **Example:** `L.Sin (Quaternion, [1.0, 0.0, 0.0, 0.0], O, E);`
### Cos
**In plain words:** Gives the cosine of an element of any algebra. You need it when the argument is not a plain number. **Call:** `L.Cos (Sg : Signature; A : Element; O : in out Element; E : out Error)`. **Units:** Input angle rad; output 1. **Limits:** Finite coefficients; dimension 1 .. 64. **Errors:** Invalid_Input for wrong lengths, short output or nonfinite input; No_Value for nonfinite arithmetic. **Example:** `L.Cos (Quaternion, [1.0, 0.0, 0.0, 0.0], O, E);`
### Sinh
**In plain words:** Gives the hyperbolic sine of an element of any algebra. You need it when the argument is not a plain number. **Call:** `L.Sinh (Sg : Signature; A : Element; O : in out Element; E : out Error)`. **Units:** 1. **Limits:** Finite coefficients; dimension 1 .. 64. **Errors:** Invalid_Input for wrong lengths, short output or nonfinite input; No_Value for nonfinite arithmetic. **Example:** `L.Sinh (Quaternion, [1.0, 0.0, 0.0, 0.0], O, E);`
### Cosh
**In plain words:** Gives the hyperbolic cosine of an element of any algebra. You need it when the argument is not a plain number. **Call:** `L.Cosh (Sg : Signature; A : Element; O : in out Element; E : out Error)`. **Units:** 1. **Limits:** Finite coefficients; dimension 1 .. 64. **Errors:** Invalid_Input for wrong lengths, short output or nonfinite input; No_Value for nonfinite arithmetic. **Example:** `L.Cosh (Quaternion, [1.0, 0.0, 0.0, 0.0], O, E);`
### Dual_Sin
**In plain words:** Gives the sine of a number and its slope. Use it when you need the sine and its derivative in one call. **Call:** `U.Dual_Sin (X : Pair) return Result`. **Units:** Input angle rad; value 1; derivative times b. **Limits:** X = [a,b]; Item = [f(a), b*f'(a)]. **Errors:** Invalid_Input for nonfinite X or P; No_Value outside the domain or on overflow. **Example:** `R := U.Dual_Sin ([0.5, 1.0]);`
### Dual_Cos
**In plain words:** Gives the cosine of a number and its slope. **Call:** `U.Dual_Cos (X : Pair) return Result`. **Units:** Input angle rad; value 1; derivative times b. **Limits:** X = [a,b]; Item = [f(a), b*f'(a)]. **Errors:** Invalid_Input for nonfinite X or P; No_Value outside the domain or on overflow. **Example:** `R := U.Dual_Cos ([0.5, 1.0]);`
### Dual_Tan
**In plain words:** Gives the tangent of a number and its slope. **Call:** `U.Dual_Tan (X : Pair) return Result`. **Units:** Input angle rad; value 1; derivative times b. **Limits:** X = [a,b]; Item = [f(a), b*f'(a)]. Avoid tangent poles. **Errors:** Invalid_Input for nonfinite X or P; No_Value outside the domain or on overflow. **Example:** `R := U.Dual_Tan ([0.5, 1.0]);`
### Dual_Sinh
**In plain words:** Gives the hyperbolic sine of a number and its slope. **Call:** `U.Dual_Sinh (X : Pair) return Result`. **Units:** 1. **Limits:** X = [a,b]; Item = [f(a), b*f'(a)]. **Errors:** Invalid_Input for nonfinite X or P; No_Value outside the domain or on overflow. **Example:** `R := U.Dual_Sinh ([0.5, 1.0]);`
### Dual_Cosh
**In plain words:** Gives the hyperbolic cosine of a number and its slope. **Call:** `U.Dual_Cosh (X : Pair) return Result`. **Units:** 1. **Limits:** X = [a,b]; Item = [f(a), b*f'(a)]. **Errors:** Invalid_Input for nonfinite X or P; No_Value outside the domain or on overflow. **Example:** `R := U.Dual_Cosh ([0.5, 1.0]);`
### Dual_Tanh
**In plain words:** Gives the hyperbolic tangent of a number and its slope. **Call:** `U.Dual_Tanh (X : Pair) return Result`. **Units:** 1. **Limits:** X = [a,b]; Item = [f(a), b*f'(a)]. **Errors:** Invalid_Input for nonfinite X or P; No_Value outside the domain or on overflow. **Example:** `R := U.Dual_Tanh ([0.5, 1.0]);`
### Dual_Atan
**In plain words:** Gives the angle whose tangent is the number, and its slope. **Call:** `U.Dual_Atan (X : Pair) return Result`. **Units:** Input 1; circular result rad. **Limits:** X = [a,b]; Item = [f(a), b*f'(a)]. **Errors:** Invalid_Input for nonfinite X or P; No_Value outside the domain or on overflow. **Example:** `R := U.Dual_Atan ([0.5, 1.0]);`
### Dual_Sqrt
**In plain words:** Gives the square root of a number and its slope. Use it for a positive value only. **Call:** `U.Dual_Sqrt (X : Pair) return Result`. **Units:** 1. **Limits:** X = [a,b]; Item = [f(a), b*f'(a)]. Requires a > 0. **Errors:** Invalid_Input for nonfinite X or P; No_Value outside the domain or on overflow. **Example:** `R := U.Dual_Sqrt ([0.5, 1.0]);`
### Dual_Powf
**In plain words:** Raises a positive number to a real power and gives its slope. Use it when the power is not a whole number. **Call:** `U.Dual_Powf (X : Pair; P : Real) return Result`. **Units:** 1. **Limits:** X = [a,b]; Item = [f(a), b*f'(a)]. Requires a > 0. **Errors:** Invalid_Input for nonfinite X or P; No_Value outside the domain or on overflow. **Example:** `R := U.Dual_Powf ([0.5, 1.0], 2.0);`
### Dual_Asin
**In plain words:** Gives the inverse sine of a dual number and its exact slope. You need it to get the slope of a function that uses this function. **Call:** `U.Dual_Asin (X : Pair) return Result`. **Units:** Input 1; circular result rad. **Limits:** X = [a,b]; Item = [f(a), b*f'(a)]. Requires abs(a) < 1. **Errors:** Invalid_Input for nonfinite X or P; No_Value outside the domain or on overflow. **Example:** `R := U.Dual_Asin ([0.5, 1.0]);`
### Dual_Acos
**In plain words:** Gives the inverse cosine of a dual number and its exact slope. You need it to get the slope of a function that uses this function. **Call:** `U.Dual_Acos (X : Pair) return Result`. **Units:** Input 1; circular result rad. **Limits:** X = [a,b]; Item = [f(a), b*f'(a)]. Requires abs(a) < 1. **Errors:** Invalid_Input for nonfinite X or P; No_Value outside the domain or on overflow. **Example:** `R := U.Dual_Acos ([0.5, 1.0]);`
### Dual_Asinh
**In plain words:** Gives the inverse hyperbolic sine of a dual number and its exact slope. You need it to get the slope of a function that uses this function. **Call:** `U.Dual_Asinh (X : Pair) return Result`. **Units:** 1. **Limits:** X = [a,b]; Item = [f(a), b*f'(a)]. **Errors:** Invalid_Input for nonfinite X or P; No_Value outside the domain or on overflow. **Example:** `R := U.Dual_Asinh ([0.5, 1.0]);`
### Dual_Acosh
**In plain words:** Gives the inverse hyperbolic cosine of a dual number and its exact slope. You need it to get the slope of a function that uses this function. **Call:** `U.Dual_Acosh (X : Pair) return Result`. **Units:** 1. **Limits:** X = [a,b]; Item = [f(a), b*f'(a)]. Requires a > 1. **Errors:** Invalid_Input for nonfinite X or P; No_Value outside the domain or on overflow. **Example:** `R := U.Dual_Acosh ([2.0, 1.0]);`
### Dual_Atanh
**In plain words:** Gives the inverse hyperbolic tangent of a dual number and its exact slope. You need it to get the slope of a function that uses this function. **Call:** `U.Dual_Atanh (X : Pair) return Result`. **Units:** 1. **Limits:** X = [a,b]; Item = [f(a), b*f'(a)]. Requires abs(a) < 1. **Errors:** Invalid_Input for nonfinite X or P; No_Value outside the domain or on overflow. **Example:** `R := U.Dual_Atanh ([0.5, 1.0]);`
### Dual_Exp_M1
**In plain words:** Gives the exponential minus one of a dual number and its exact slope. You need it to get the slope of a function that uses this function. **Call:** `U.Dual_Exp_M1 (X : Pair) return Result`. **Units:** 1. **Limits:** X = [a,b]; Item = [f(a), b*f'(a)]. **Errors:** Invalid_Input for nonfinite X or P; No_Value outside the domain or on overflow. **Example:** `R := U.Dual_Exp_M1 ([0.5, 1.0]);`
### Dual_Ln_1p
**In plain words:** Gives the logarithm of one plus the input of a dual number and its exact slope. You need it to get the slope of a function that uses this function. **Call:** `U.Dual_Ln_1p (X : Pair) return Result`. **Units:** 1. **Limits:** X = [a,b]; Item = [f(a), b*f'(a)]. Requires a > -1. **Errors:** Invalid_Input for nonfinite X or P; No_Value outside the domain or on overflow. **Example:** `R := U.Dual_Ln_1p ([0.5, 1.0]);`
### Left_Mul_Matrix
**In plain words:** Gives the matrix that multiplies by `a` on the left. You need it to run a product as a matrix by vector product. **Call:** `M.Left_Mul_Matrix (Sg : Signature; A : Element; O : in out Element; E : out Error)`. **Units:** 1. **Limits:** Finite coefficients; dimension 1 .. 64. O needs 16 slots for this example. **Errors:** Invalid_Input for wrong lengths, short output or nonfinite input; No_Value for nonfinite arithmetic. **Example:** `M.Left_Mul_Matrix (Quaternion, [1.0, 0.0, 0.0, 0.0], O, E);`
### Right_Mul_Matrix
**In plain words:** Gives the matrix that multiplies by `a` on the right. **Call:** `M.Right_Mul_Matrix (Sg : Signature; A : Element; O : in out Element; E : out Error)`. **Units:** 1. **Limits:** Finite coefficients; dimension 1 .. 64. O needs 16 slots for this example. **Errors:** Invalid_Input for wrong lengths, short output or nonfinite input; No_Value for nonfinite arithmetic. **Example:** `M.Right_Mul_Matrix (Quaternion, [1.0, 0.0, 0.0, 0.0], O, E);`
### Cross7
**In plain words:** Gives a vector at a right angle to two vectors in seven dimensions. You need it for the 7D cross product of the octonions. **Call:** `M.Cross7 (U, V : Element; O : in out Element; E : out Error)`. **Units:** 1. **Limits:** U,V have length 7; O needs 7 slots. **Errors:** Invalid_Input for wrong lengths, short output or nonfinite input; No_Value for nonfinite arithmetic. **Example:** `M.Cross7 ([1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0], O, E);`
### Is_Zero_Divisor_Pair
**In plain words:** Tells you whether two non-zero elements multiply to zero. **Call:** `M.Is_Zero_Divisor_Pair (Sg : Signature; A, B : Element; Result : out Boolean; E : out Error)`. **Units:** 1. **Limits:** Both elements must be nonzero and their product exactly zero to return True. **Errors:** Invalid_Input for wrong lengths, short output or nonfinite input; No_Value for nonfinite arithmetic. **Example:** `M.Is_Zero_Divisor_Pair (Split_Complex, [1.0, 1.0], [1.0, -1.0], Flag, E);`
### Two_Term_Zero_Divisors
**In plain words:** Lists the pairs of two-term elements whose product is zero. A zero divisor is a non-zero element that makes zero when you multiply it by another non-zero element. **Call:** `M.Two_Term_Zero_Divisors (Sg : Signature; O : in out Pair_List; Count : out Natural)`. **Units:** 1. **Limits:** Writes available prefix and total Count. Pair = (i,j,s,k,l,t); signs +1 or -1. **Errors:** None. **Example:** `M.Two_Term_Zero_Divisors (Sedenion, Pairs, Count);`
### Is_Commutative
**In plain words:** Tells you if the order of a product never matters in this algebra. The real and complex numbers pass; the quaternions do not. **Call:** `P.Is_Commutative (Sg : Signature) return Boolean`. **Units:** 1. **Limits:** Any valid Signature; exact basis checks. **Errors:** None. **Example:** `Flag := P.Is_Commutative (Quaternion);`
### Is_Associative
**In plain words:** Tells you if the grouping of a product never matters in this algebra. The quaternions pass; the octonions do not. **Call:** `P.Is_Associative (Sg : Signature) return Boolean`. **Units:** 1. **Limits:** Any valid Signature; exact basis checks. **Errors:** None. **Example:** `Flag := P.Is_Associative (Quaternion);`
### Is_Alternative
**In plain words:** Tells you if regrouping a product that repeats one element is safe in this algebra. The octonions pass; the sedenions do not. **Call:** `P.Is_Alternative (Sg : Signature) return Boolean`. **Units:** 1. **Limits:** Any valid Signature; exact basis checks. **Errors:** None. **Example:** `Flag := P.Is_Alternative (Quaternion);`
### Is_Flexible
**In plain words:** Tells you if `(a*b)*a` equals `a*(b*a)` in this algebra. **Call:** `P.Is_Flexible (Sg : Signature) return Boolean`. **Units:** 1. **Limits:** Any valid Signature; exact basis checks. **Errors:** None. **Example:** `Flag := P.Is_Flexible (Quaternion);`
### Is_Composition
**In plain words:** Tells you if the size of a product always equals the product of the sizes in this algebra. You need it to know if the algebra keeps sizes under products. **Call:** `P.Is_Composition (Sg : Signature) return Boolean`. **Units:** 1. **Limits:** Any valid Signature; exact basis checks. **Errors:** None. **Example:** `Flag := P.Is_Composition (Quaternion);`
### Split_Polar
**In plain words:** Turns a split-complex number into a radius and a boost size (rapidity). You need it to read how far and how fast something moves. **Call:** `SC.Split_Polar (Z : Pair) return Result`. **Units:** 1. **Limits:** Pair has two finite coefficients. z0 > abs(z1); Item = [radius, rapidity]. **Errors:** Invalid_Input for nonfinite input; No_Value outside the domain or on overflow. **Example:** `R := SC.Split_Polar ([2.0, 1.0]);`
### Split_From_Polar
**In plain words:** Builds a split-complex number from a radius and a rapidity. It is the reverse of `split_polar`. **Call:** `SC.Split_From_Polar (Rho, Phi : Real) return Result`. **Units:** 1. **Limits:** Rho >= 0; finite Phi; Item = [Rho*cosh(Phi), Rho*sinh(Phi)]. **Errors:** Invalid_Input for nonfinite input; No_Value outside the domain or on overflow. Negative Rho gives Invalid_Input. **Example:** `R := SC.Split_From_Polar (2.0, 0.5);`
### To_Null_Basis
**In plain words:** Rewrites a split-complex number with two independent parts, one for each light-like direction. In these parts a product is a plain product of two numbers. **Call:** `SC.To_Null_Basis (Z : Pair) return Result`. **Units:** 1. **Limits:** Pair has two finite coefficients. Item = [z0+z1,z0-z1]; also accepts Int_Pair and returns Int_Result. **Errors:** Invalid_Input for nonfinite input; No_Value outside the domain or on overflow. **Example:** `R := SC.To_Null_Basis ([2.0, 1.0]);`
### From_Null_Basis
**In plain words:** Turns the two light-like parts back into the usual two parts. It is the reverse of `to_null_basis`. **Call:** `SC.From_Null_Basis (P : Pair) return Result`. **Units:** 1. **Limits:** Pair has two finite coefficients. Item = [(p0+p1)/2,(p0-p1)/2]. **Errors:** Invalid_Input for nonfinite input; No_Value outside the domain or on overflow. **Example:** `R := SC.From_Null_Basis ([3.0, 1.0]);`
### Split_Sqrt
**In plain words:** Gives the square root of a split-complex number. You need it to halve a boost. **Call:** `SC.Split_Sqrt (Z : Pair) return Result`. **Units:** 1. **Limits:** Pair has two finite coefficients. z0 >= abs(z1). **Errors:** Invalid_Input for nonfinite input; No_Value outside the domain or on overflow. **Example:** `R := SC.Split_Sqrt ([2.0, 1.0]);`
### Split_Sin
**In plain words:** Gives the sine of a split-complex number. **Call:** `SC.Split_Sin (Z : Pair) return Result`. **Units:** Input angle rad; output 1. **Limits:** Pair has two finite coefficients. **Errors:** Invalid_Input for nonfinite input; No_Value outside the domain or on overflow. **Example:** `R := SC.Split_Sin ([2.0, 1.0]);`
### Split_Cos
**In plain words:** Gives the cosine of a split-complex number. **Call:** `SC.Split_Cos (Z : Pair) return Result`. **Units:** Input angle rad; output 1. **Limits:** Pair has two finite coefficients. **Errors:** Invalid_Input for nonfinite input; No_Value outside the domain or on overflow. **Example:** `R := SC.Split_Cos ([2.0, 1.0]);`
### split_quaternion_to_matrix
**In plain words:** Writes a split quaternion as a 2 by 2 matrix. You need it to use matrix tools on split quaternions. **Call:** `SQ.To_Matrix (Q : Quad) return Result`. **Units:** 1. **Limits:** Quad has four finite coefficients; matrices are row-major. Also accepts Int_Quad; integer overflow gives No_Value. **Errors:** Invalid_Input for nonfinite input; No_Value on arithmetic overflow. **Example:** `R := SQ.To_Matrix ([1.0, 2.0, 3.0, 4.0]);`
### split_quaternion_from_matrix
**In plain words:** Reads a 2 by 2 matrix back as a split quaternion. It is the reverse of `split_quaternion_to_matrix`. **Call:** `SQ.From_Matrix (M : Quad) return Result`. **Units:** 1. **Limits:** Quad has four finite coefficients; matrices are row-major. **Errors:** Invalid_Input for nonfinite input; No_Value on arithmetic overflow. **Example:** `R := SQ.From_Matrix ([1.0, 2.0, 3.0, 4.0]);`
### split_quaternion_kind
**In plain words:** Tells you what kind the vector part of a split quaternion is: 1 for elliptic, 0 for parabolic (also when the vector part is zero) and -1 for hyperbolic. **Call:** `SQ.Kind (Q : Quad) return Kind_Result; SQ.Kind (Q : Int_Quad) return Kind_Result`. **Units:** 1. **Limits:** Quad has four finite coefficients; matrices are row-major. Also accepts Int_Quad; integer overflow gives No_Value. Class is 1 elliptic, 0 parabolic, -1 hyperbolic; zero vector is parabolic. **Errors:** Invalid_Input for nonfinite input; No_Value on arithmetic overflow. **Example:** `R := SQ.Kind ([1.0, 2.0, 3.0, 4.0]);`
### Rotation_To_Matrix
**In plain words:** Writes the rotation of a quaternion as a 3 by 3 matrix. Same as Rust `rotation_to_matrix`. **Call:** `RT.Rotation_To_Matrix (Q : Quat) return Mat_Result`. **Units:** 1. **Limits:** Quat has four finite coefficients [w, x, y, z]; the function scales it to length 1; it must not be all zero. The matrix is row-major and active. **Errors:** Invalid_Input q for a zero or nonfinite quaternion; No_Value on arithmetic overflow. **Example:** `R := RT.Rotation_To_Matrix ([1.0, 0.0, 0.0, 0.0]);`
### Rotate
**In plain words:** Turns a 3-D vector with the rotation of a quaternion. Same as Rust `rotate`. **Call:** `RT.Rotate (Q : Quat; V : Vec3) return Vec_Result`. **Units:** Unit of V. **Limits:** Quat has four finite coefficients [w, x, y, z]; the function scales it to length 1; it must not be all zero. Vec3 has three finite coefficients. **Errors:** Invalid_Input q or v for a zero or nonfinite input; No_Value on arithmetic overflow. **Example:** `R := RT.Rotate ([1.0, 0.0, 0.0, 0.0], [1.0, 2.0, 3.0]);`
### From_Axis_Angle
**In plain words:** Makes the quaternion of a turn about an axis. Same as Rust `from_axis_angle`. **Call:** `RT.From_Axis_Angle (Axis : Vec3; Angle : Real) return Quat_Result`. **Units:** Angle in rad; result 1. **Limits:** Axis has three finite coefficients, not all zero; Angle is finite. **Errors:** Invalid_Input axis or angle; No_Value on arithmetic overflow. **Example:** `R := RT.From_Axis_Angle ([0.0, 0.0, 1.0], 0.5);`
### Angle_Between
**In plain words:** Gives the smallest angle between two rotations. Same as Rust `angle_between`. **Call:** `RT.Angle_Between (A, B : Quat) return Angle_Result`. **Units:** Result in rad, 0 to pi. **Limits:** Quat has four finite coefficients [w, x, y, z]; the function scales it to length 1; it must not be all zero. **Errors:** Invalid_Input a or b for a zero or nonfinite quaternion; No_Value on arithmetic overflow. **Example:** `R := RT.Angle_Between ([1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0]);`
### Slerp
**In plain words:** Gives a rotation on the short arc between two rotations. Same as Rust `slerp`. **Call:** `RT.Slerp (A, B : Quat; T : Real) return Quat_Result`. **Units:** 1. **Limits:** Quat has four finite coefficients [w, x, y, z]; the function scales it to length 1; it must not be all zero. T is in 0 .. 1. **Errors:** Invalid_Input a, b or t (t also outside 0 .. 1); No_Value on arithmetic overflow. **Example:** `R := RT.Slerp ([1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], 0.5);`
### Compose_U
**In plain words:** Composes two rotations and adds the covariance of both. Same as Rust `compose_u`. **Call:** `RT.Compose_U (A : Quat; CA : Mat3; B : Quat; CB : Mat3) return Quat_Cov_Result`. **Units:** quaternion 1; covariance rad^2. **Limits:** Each quaternion has four finite coefficients, not all zero. Each covariance has nine finite numbers, row by row, symmetric and positive semidefinite within 128 `Real'Model_Epsilon` after scaling by the largest entry. **Errors:** Invalid_Input a, ca, b or cb; No_Value on arithmetic overflow. **Example:** `R := RT.Compose_U ([1.0, 0.0, 0.0, 0.0], [others => 0.0], [1.0, 0.0, 0.0, 0.0], [others => 0.0]);`
### Inverse_Rotation_U
**In plain words:** Inverts a rotation and moves its covariance. Same as Rust `inverse_rotation_u`. **Call:** `RT.Inverse_Rotation_U (Q : Quat; CQ : Mat3) return Quat_Cov_Result`. **Units:** quaternion 1; covariance rad^2. **Limits:** As for `Compose_U`. **Errors:** Invalid_Input q or covariance_q; No_Value on arithmetic overflow. **Example:** `R := RT.Inverse_Rotation_U ([1.0, 0.0, 0.0, 0.0], [others => 0.0]);`
### Table_Product
**In plain words:** Gives the product of two octonion basis units in the table Doubling or Cycling. Same as Rust `OctonionTable::product` and C `octonion_table_product`. **Call:** `Octonion_Table.Table_Product (Table : Table_Kind; I, J : Natural) return Product_Result`. **Units:** 1. **Limits:** I and J are 0 .. 7. **Errors:** Invalid_Input i or j above 7. **Example:** `R := Octonion_Table.Table_Product (Cycling, 1, 2);`
### Dim
**In plain words:** Returns the number of coefficients. **Call:** `Signatures.Dim (S : Signature) return Positive`. **Units:** 1. **Limits:** Levels 0 .. 6. **Errors:** None. **Example:** `N := Signatures.Dim (Quaternion);`
### Invalid
**In plain words:** Builds an invalid input error. **Call:** `Errors.Invalid (Name : Text; Reason : Text) return Error`. **Units:** 1. **Limits:** Text references must be nonnull and remain alive. **Errors:** None within the stated limit. **Example:** `E := Errors.Invalid (Name, Reason);`
### No_Value_Error
**In plain words:** Builds a no value error. **Call:** `Errors.No_Value_Error (Reason : Text) return Error`. **Units:** 1. **Limits:** Text references must be nonnull and remain alive. **Errors:** None within the stated limit. **Example:** `E := Errors.No_Value_Error (Reason);`
### Overflow
**In plain words:** Builds the standard arithmetic overflow error. **Call:** `Errors.Overflow  return Error`. **Units:** 1. **Limits:** Text references must be nonnull and remain alive. **Errors:** None within the stated limit. **Example:** `E := Errors.Overflow;`
### Display
**In plain words:** Returns the error text, or an empty string on success. **Call:** `Errors.Display (E : Error) return String`. **Units:** 1. **Limits:** Text references must be nonnull and remain alive. **Errors:** None within the stated limit. **Example:** `Text := Errors.Display (E);`
### To_C64
**In plain words:** Converts a coefficient to Long_Float. **Call:** `F.To_C64 (X : Real) return Long_Float`. **Units:** 1. **Limits:** Use values of the declared types. **Errors:** None within the stated limits. **Example:** `Value := F.To_C64 (1.5);`
### Abs_Value
**In plain words:** Returns the absolute value. **Call:** `F.Abs_Value (X : Real) return Real`. **Units:** 1. **Limits:** Use values of the declared types. **Errors:** None within the stated limits. **Example:** `Value := F.Abs_Value (1.5);`
### Is_Finite
**In plain words:** Tests whether a coefficient is finite. **Call:** `F.Is_Finite (X : Real) return Boolean`. **Units:** 1. **Limits:** Use values of the declared types. **Errors:** None within the stated limits. **Example:** `Flag := F.Is_Finite (1.5);`
### Scale2
**In plain words:** Scales a coefficient by a power of two. **Call:** `F.Scale2 (X : Real; E : Integer) return Real`. **Units:** 1. **Limits:** Overflow gives infinity; underflow rounds to zero. Check Is_Finite before reuse. **Errors:** None within the stated limits. **Example:** `Value := F.Scale2 (1.5, 3);`
### Exponent
**In plain words:** Returns the binary exponent. **Call:** `F.Exponent (X : Real) return Integer`. **Units:** 1. **Limits:** Zero and NaN give Integer'First; infinity gives Integer'Last. **Errors:** None within the stated limits. **Example:** `Value := F.Exponent (1.5);`
### From_C64
**In plain words:** Rounds a Long_Float constant to the instance type. **Call:** `F.From_C64 (C : Long_Float) return Real`. **Units:** 1. **Limits:** Conversion must fit Real. **Errors:** An out-of-range conversion can raise Constraint_Error. **Example:** `Value := F.From_C64 (0.5);`

### New_Ratio
**In plain words:** Builds the reduced fraction numerator/denominator. **Call:** `New_Ratio (Numerator, Denominator : Big_Integer; Value : out Ratio; Error : out Errors.Error)`. **Units:** 1; a fraction has no unit. **Limits:** Reduced numerator and denominator within the i128 range. **Errors:** Invalid_Input for a zero denominator; No_Value when the result is outside the i128 range. **Example:** `New_Ratio (Big (1), Big (2), V, E);`
### Numerator
**In plain words:** Gives the numerator of a reduced fraction. **Call:** `Numerator (R : Ratio) return Big_Integer`. **Units:** 1; a fraction has no unit. **Limits:** Reduced numerator and denominator within the i128 range. **Errors:** None. **Example:** `N := Numerator (V);`
### Denominator
**In plain words:** Gives the positive denominator of a reduced fraction. **Call:** `Denominator (R : Ratio) return Big_Integer`. **Units:** 1; a fraction has no unit. **Limits:** Reduced numerator and denominator within the i128 range. **Errors:** None. **Example:** `D := Denominator (V);`
### Checked_Add
**In plain words:** Exactly adds two fractions. **Call:** `Checked_Add (A, B : Ratio; Value : out Ratio; Error : out Errors.Error)`. **Units:** 1; a fraction has no unit. **Limits:** Reduced numerator and denominator within the i128 range. **Errors:** No_Value when the result is outside the i128 range. **Example:** `Checked_Add (A, B, V, E);`
### Checked_Sub
**In plain words:** Exactly subtracts two fractions. **Call:** `Checked_Sub (A, B : Ratio; Value : out Ratio; Error : out Errors.Error)`. **Units:** 1; a fraction has no unit. **Limits:** Reduced numerator and denominator within the i128 range. **Errors:** No_Value when the result is outside the i128 range. **Example:** `Checked_Sub (A, B, V, E);`
### Checked_Mul
**In plain words:** Exactly multiplies two fractions. **Call:** `Checked_Mul (A, B : Ratio; Value : out Ratio; Error : out Errors.Error)`. **Units:** 1; a fraction has no unit. **Limits:** Reduced numerator and denominator within the i128 range. **Errors:** No_Value when the result is outside the i128 range. **Example:** `Checked_Mul (A, B, V, E);`
### Checked_Div
**In plain words:** Exactly divides two fractions. **Call:** `Checked_Div (A, B : Ratio; Value : out Ratio; Error : out Errors.Error)`. **Units:** 1; a fraction has no unit. **Limits:** Reduced numerator and denominator within the i128 range. **Errors:** No_Value when the result is outside the i128 range. No_Value for a zero divisor. **Example:** `Checked_Div (A, B, V, E);`
### Interval_Mul
**In plain words:** Multiplies two elements whose coefficients are closed intervals. Each result interval holds the product of every choice of values inside the input intervals. **Call:** `Interval_Mul (Sig : Signature; A, B : Bounds_Array; Item : in out Bounds_Array; Err : out Error)`, in the generic package `Ricemath_Algebras.Interval`. **Units:** the unit of a coefficient times the unit of b coefficient. **Limits:** `A` and `B` have `Dim (Sig)` intervals with finite ends and `Lo <= Hi`. Each inexact operation rounds outward by one step of `Real'Model_Epsilon`. **Errors:** Invalid_Input names a, b or out for a wrong length, an end that is not finite or an inverted interval. No_Value on overflow. **Example:** `Interval_Mul (Quaternion, A, B, Item, E);`
### Interval_Norm
**In plain words:** Gives an interval that holds the norm of every element inside the input intervals. **Call:** `Interval_Norm (Sig : Signature; A : Bounds_Array; Item : out Bounds; Err : out Error)`. **Units:** square of the unit of a coefficient. **Limits:** as `Interval_Mul`. **Errors:** Invalid_Input for a wrong length, an end that is not finite or an inverted interval. No_Value on overflow. **Example:** `Interval_Norm (Complex, A, N, E);`
### Check_Expression
**In plain words:** Checks an expression in postfix order and gives the stack size that it needs. **Call:** `Check_Expression (Steps : Step_Array; Input_Count : Natural; Stack_Size : out Natural; Err : out Error)`, in the unit `Ricemath_Algebras.Expression`. **Units:** `Stack_Size` is a number of elements. **Limits:** `Steps` holds the whole expression; `Stack_Size` is at most the number of steps. **Errors:** `Invalid_Input` names `steps` for a bad step, an input number at or above `Input_Count`, or a final stack that does not hold exactly one element. **Example:** `Check_Expression (Steps, 2, Size, Err);` for the steps input 0, input 1, mul gives `Size` = 2.
### Bracketing_Length
**In plain words:** Gives the number of postfix steps needed for a product of N factors. **Call:** `Expression.Bracketing_Length (N : Natural; Count : out Natural; Err : out Error)`. **Units:** 1 (a step count). **Limits:** N is positive and `2 * N` must fit in Natural. **Errors:** Invalid_Input names n when N is zero. **Example:** `Bracketing_Length (5, Count, E);` gives Count = 9 when E.Kind is No_Error.

### Left_Bracketing
**In plain words:** Writes the steps of the product of `N` factors with the brackets to the left, ((ab)c)d. **Call:** `Left_Bracketing (N : Natural; Item : out Step_Array; Count : out Natural; Err : out Error)`. **Units:** 1. **Limits:** `Item` must hold 2N-1 steps. **Errors:** `Invalid_Input` names `n` for `N` below 1, or `out` when `Item` is too short. `Count` is 2N-1. **Example:** `Left_Bracketing (3, Item, Count, Err);` gives `Count` = 5.

### Right_Bracketing
**In plain words:** Writes the steps of the product of `N` factors with the brackets to the right, a(b(cd)). **Call:** `Right_Bracketing (N : Natural; Item : out Step_Array; Count : out Natural; Err : out Error)`. **Units:** 1. **Limits:** `Item` must hold 2N-1 steps. **Errors:** `Invalid_Input` names `n` for `N` below 1, or `out` when `Item` is too short. `Count` is 2N-1. **Example:** `Right_Bracketing (3, Item, Count, Err);` gives `Count` = 5.

### Balanced_Bracketing
**In plain words:** Writes the steps of the product of `N` factors with the brackets split in halves. **Call:** `Balanced_Bracketing (N : Natural; Item : out Step_Array; Count : out Natural; Err : out Error)`. **Units:** 1. **Limits:** `Item` must hold 2N-1 steps. **Errors:** `Invalid_Input` names `n` for `N` below 1, or `out` when `Item` is too short. `Count` is 2N-1. **Example:** `Balanced_Bracketing (3, Item, Count, Err);` gives `Count` = 5.
### Bracketing_Count
**In plain words:** Gives the number of ways to put brackets on `N` factors (the Catalan number C(N-1)). **Call:** `Bracketing_Count (N : Natural; Count : out Unsigned_64; Ok : out Boolean)`. **Limits:** the count must fit in 64 bits (`N` up to 36). **Errors:** none; `Ok` is `False` for `N` = 0 or when the count does not fit in 64 bits. **Units:** 1. **Example:** `Bracketing_Count (4, Count, Ok);` gives `Count` = 5.
### Next_Bracketing
**In plain words:** Changes a bracketing to the next one in the documented order. **Call:** `Next_Bracketing (Word : in out Step_Array; Changed : out Boolean; Err : out Error)`. **Limits:** `Changed` is `False` and `Word` stays the same for the last bracketing (the left one). **Errors:** `Invalid_Input` names `word` for a step that is not `Input` or `Mul`, or for a word that is not a bracketing. **Units:** 1. **Example:** `Next_Bracketing (Word, Changed, Err);` changes `Word` to the next bracketing.
### Interval_Conj
**In plain words:** Gives the conjugate of an element with interval coefficients: the first interval stays and the others change sign. **Call:** `Interval_Conj (Sig : Signature; A : Bounds_Array; Item : in out Bounds_Array; Err : out Error)`. **Units:** unit of a coefficient. **Limits:** `A` and `Item` have the length of the signature; each end is a finite number. **Errors:** `Invalid_Input` names `a` or `out`. **Example:** `Interval_Conj (Sig, A, Item, Err);`
### Interval_Associator
**In plain words:** Gives intervals that hold (a b) c - a (b c) for every choice of values inside the inputs. **Call:** `Interval_Associator (Sig : Signature; A, B, C : Bounds_Array; Item : in out Bounds_Array; Err : out Error)`. **Units:** unit of a times unit of b times unit of c. **Limits:** the three inputs and `Item` have the length of the signature. **Errors:** `Invalid_Input` for a wrong length, an end that is not finite or Lo above Hi; `No_Value` on overflow. **Example:** `Interval_Associator (Sig, A, B, C, Item, Err);`
### Interval_Inverse
**In plain words:** Gives intervals that hold the inverse of every element within the input bounds. **Call:** `Interval.Interval_Inverse (Sig : Signature; A : Bounds_Array; Item : in out Bounds_Array; Err : out Error)`. **Units:** The reciprocal of the input unit. **Limits:** A has Dim (Sig) finite, ordered intervals; Item has at least that many entries. The norm interval must exclude zero. **Errors:** Invalid_Input for invalid bounds or lengths. No_Value when the norm interval contains zero or arithmetic overflows. **Example:** `Interval_Inverse (Complex, [(1.0, 1.0), (0.0, 0.0)], Item, E);` encloses the inverse of the complex unit in Item when E.Kind is No_Error.

### Interval_Evaluate
**In plain words:** Evaluates a postfix expression on interval elements. **Call:** `Interval_Evaluate (Sig : Signature; Steps : Step_Array; Input_Count : Natural; Inputs : Bounds_Array; Item : in out Bounds_Array; Err : out Error)`. `Inputs` holds `Input_Count` elements one after the other. **Limits:** `Inputs` holds `Input_Count` times the length of the signature. **Errors:** `Invalid_Input` for a bad expression, a wrong length or a bad interval; `No_Value` on overflow or for the inverse of an element whose norm interval holds 0. **Units:** unit of a coefficient. **Example:** `Interval_Evaluate (Sig, Steps, 2, Inputs, Item, Err);`
### Interval_Product_All_Orders
**In plain words:** Gives intervals that hold the product of the factors in every bracketing. **Call:** `Interval_Product_All_Orders (Sig : Signature; Count : Natural; Factors : Bounds_Array; Item : in out Bounds_Array; Err : out Error)`. `Factors` holds `Count` elements one after the other. **Limits:** `Factors` holds `Count` times the length of the signature. **Errors:** `Invalid_Input` for `Count` = 0, a wrong length or a bad interval; `No_Value` on overflow. **Units:** unit of a coefficient times itself `Count` times. **Example:** `Interval_Product_All_Orders (Sig, 3, Factors, Item, Err);`
### Big_Ratio_Normalize
**In plain words:** Reduces a fraction of any size to lowest terms. **Call:** `Big_Ratio_Normalize (X : String; Item : out Ada.Strings.Unbounded.Unbounded_String; Error : out Errors.Error)`, in `Ricemath_Algebras.Exact`. **Units:** 1. **Limits:** X is decimal text `p/q` or `p`, with q above 0. The result is text `p/q` in lowest terms; an integer has denominator 1. **Errors:** Invalid_Input names x for invalid decimal text or a denominator that is not positive. **Example:** `Big_Ratio_Normalize ("-6/4", Item, E);` gives `"-3/2"` in Item when E.Kind is No_Error.

### Big_Ratio_Quotient
**In plain words:** Divides two fractions of any size exactly. **Call:** `Big_Ratio_Quotient (X, Y : String; Item : out Unbounded_String; Error : out Errors.Error)`, in `Ricemath_Algebras.Exact`. **Units:** 1. **Limits:** X and Y are decimal text `p/q` or `p`, with q above 0. The result is text `p/q` in lowest terms. **Errors:** Invalid_Input names x or y. No_Value when Y is zero. **Example:** `Big_Ratio_Quotient ("1", "3/9", Item, E);`
## Large-dimension products
The package `Large` is a generic over the float type (instances for Float and Long_Float). It ports the Rust module `large`. The tests in `ada/tests/large_tests.adb` read the common reference file of `tests/` in place. The `Gamma_List` type holds up to 12 gammas; the `Signature` type of the other units holds 6 at most. Ada does not offer the `i64` forms of these functions: the unit is generic over floats only, and the exact integer type of Ada has no halving that reports an odd value. Floats are exact for the whole-number test data.
### Work_Len
**In plain words:** Gives the number of scratch values that Mul and Mul_Fast need for N parts. It gives 0 when N is not a power of 2 from 2 to 4096. **Call:** `Large.Work_Len (N : Natural) return Natural`. **Units:** Dimensionless coefficients. **Limits:** N from 2 to 4096. **Errors:** None. **Example:** `Size := Large.Work_Len (16);  --  96`
### Mul (large)
**In plain words:** Multiplies two elements of N parts in about N log N steps. For N of 4 or less it sums all pairs. **Call:** `Large.Mul (Gammas : Gamma_List; A, B : Element; Item : in out Element; Work : in out Element; Err : out Error)`. **Units:** Dimensionless coefficients. **Limits:** Gammas holds 1 to 12 values, each -1 or +1 (N = 2**k parts, N from 2 to 4096); a and b have exactly N finite parts. Work holds at least Work_Len (N) values. **Errors:** Invalid_Input names `gammas`, `a`, `b`, `out` or `work` for a bad argument; No_Value on overflow. **Example:** `Large.Mul ([-1, -1], A, B, Item, Work, E);`
### Mul_Fast
**In plain words:** Multiplies like Large.Mul but always by the fast method. **Call:** `Large.Mul_Fast (Gammas : Gamma_List; A, B : Element; Item : in out Element; Work : in out Element; Err : out Error)`. **Units:** Dimensionless coefficients. **Limits:** Gammas holds 1 to 12 values, each -1 or +1 (N = 2**k parts, N from 2 to 4096); a and b have exactly N finite parts. **Errors:** Invalid_Input names `gammas`, `a`, `b`, `out` or `work` for a bad argument; No_Value on overflow. **Example:** `Large.Mul_Fast ([-1, -1], A, B, Item, Work, E);`
### Mul_Direct
**In plain words:** Multiplies by the sum over all N * N pairs. It needs no scratch values. **Call:** `Large.Mul_Direct (Gammas : Gamma_List; A, B : Element; Item : in out Element; Err : out Error)`. **Units:** Dimensionless coefficients. **Limits:** Gammas holds 1 to 12 values, each -1 or +1 (N = 2**k parts, N from 2 to 4096); a and b have exactly N finite parts. **Errors:** Invalid_Input names `gammas`, `a`, `b` or `out`; No_Value on overflow. **Example:** `Large.Mul_Direct ([-1, -1], A, B, Item, E);`
### Conj (large)
**In plain words:** Gives the conjugate: the first part stays and the others change sign. **Call:** `Large.Conj (Gammas : Gamma_List; A : Element; Item : in out Element; Err : out Error)`. **Units:** Dimensionless coefficients. **Limits:** N parts as above. **Errors:** Invalid_Input names `gammas`, `a` or `out`. **Example:** `Large.Conj ([-1], A, Item, E);`
### Norm (large)
**In plain words:** Gives the norm of an element, a a*, as one number. **Call:** `Large.Norm (Gammas : Gamma_List; A : Element; Result : out Real; Err : out Error)`. **Units:** Dimensionless coefficients. **Limits:** N parts as above. **Errors:** Invalid_Input names `gammas` or `a`; No_Value on overflow. **Example:** `Large.Norm ([-1], A, Value, E);  --  68 for [-2.0, -8.0]`
### Fast_Multiplication_Count
**In plain words:** Counts the multiplications that Mul_Fast does. For 4 levels of -1 the count is 178. **Call:** `Large.Fast_Multiplication_Count (Gammas : Gamma_List; Result : out Count; Err : out Error)`. **Units:** Dimensionless coefficients. **Limits:** 1 to 12 gammas. **Errors:** Invalid_Input names `gammas`. **Example:** `Large.Fast_Multiplication_Count ([-1, -1, -1, -1], Cnt, E);`
### Multiplication_Count
**In plain words:** Counts the multiplications that Large.Mul does: N * N for N of 4 or less, else the fast count. **Call:** `Large.Multiplication_Count (Gammas : Gamma_List; Result : out Count; Err : out Error)`. **Units:** Dimensionless coefficients. **Limits:** 1 to 12 gammas. **Errors:** Invalid_Input names `gammas`. **Example:** `Large.Multiplication_Count ([-1, -1], Cnt, E);  --  16`
## Integral numbers, zero divisors and octonion symmetries
The packages `Ricemath_Algebras.Integral`, `Ricemath_Algebras.Zero_Divisors` and `Ricemath_Algebras.Octonion_Symmetry` are ports in Ada; they do not call the C library. They use `Long_Long_Integer` (64 bits): an overflow is a `No_Value` error. `Octonion_Symmetry` is generic; use the instances `Octonion_Symmetry_Int.Symmetry` (exact integers) and `Octonion_Symmetry_Float.Symmetry` (`Long_Float`). An integral coordinate is doubled: the value 1/2 is stored as 1. `Ints` below means `Integral.Int_Array`.
### Is_Hurwitz
**In plain words:** Tells you whether four doubled coordinates give a Hurwitz quaternion (all even or all odd). **Call:** `Is_Hurwitz (X : Hurwitz) return Boolean`. **Units:** Doubled coordinates (half of the unit). **Limits:** Four values. **Errors:** None. **Example:** `Is_Hurwitz ([1, 1, 1, 1])`
### Is_Integral_Octonion
**In plain words:** Tells you whether eight doubled coordinates give an integral octonion of one of the seven orders. **Call:** `Is_Integral_Octonion (Order : Integer; X : Octonion; Result : out Boolean; Err : out Error)`. **Units:** Doubled coordinates. **Limits:** Order 1 .. 7. **Errors:** Invalid_Input for an order outside 1 .. 7. **Example:** `Is_Integral_Octonion (1, [2, 0, 0, 0, 0, 0, 0, 0], B, E)`
### Valid
**In plain words:** Tells whether a scalar of the symmetry instances is a usable number. **Call:** `Valid (A : Long_Float) return Boolean` in the float instance, `Valid (A : Int) return Boolean` in the integer instance. **Units:** None. **Limits:** None. **Errors:** None; it returns False for a NaN or an infinity, and for an Int that is not valid. **Example:** `Valid (1.0)` is True.
### From_Natural
**In plain words:** Turns a natural number into a scalar of the symmetry instances. **Call:** `From_Natural (K : Natural) return Long_Float` in the float instance, `From_Natural (K : Natural) return Int` in the integer instance. **Units:** None. **Limits:** K must fit the scalar type. **Errors:** None. **Example:** `From_Natural (3)` is 3.0.
### Hurwitz_Mul
**In plain words:** Multiplies two Hurwitz quaternions. **Call:** `Hurwitz_Mul (A, B : Hurwitz; Result : out Hurwitz; Err : out Error)`. **Units:** Doubled coordinates. **Limits:** Both must be Hurwitz. **Errors:** Invalid_Input for a non-Hurwitz argument; No_Value on overflow. **Example:** `Hurwitz_Mul ([2, 0, 0, 0], [0, 2, 0, 0], R, E)`
### Hurwitz_Norm
**In plain words:** Gives the norm of a Hurwitz quaternion, an integer. **Call:** `Hurwitz_Norm (A : Hurwitz; Result : out Int; Err : out Error)`. **Units:** Norm in unit squares. **Limits:** Hurwitz input. **Errors:** Invalid_Input; No_Value on overflow. **Example:** `Hurwitz_Norm ([2, 0, 0, 0], N, E)`
### Integral_Octonion_Mul
**In plain words:** Multiplies two integral octonions of one order. **Call:** `Integral_Octonion_Mul (Order : Integer; A, B : Octonion; Result : out Octonion; Err : out Error)`. **Units:** Doubled coordinates. **Limits:** Order 1 .. 7; both in the order. **Errors:** Invalid_Input for a bad order, an element outside the order or a product that is not integral; No_Value on overflow. **Example:** `Integral_Octonion_Mul (1, A, B, R, E)`
### Octonion_Norm
**In plain words:** Gives the norm of an integral octonion, an integer. **Call:** `Octonion_Norm (Order : Integer; A : Octonion; Result : out Int; Err : out Error)`. **Units:** Norm in unit squares. **Limits:** Order 1 .. 7. **Errors:** Invalid_Input; No_Value on overflow. **Example:** `Octonion_Norm (1, A, N, E)`
### Hurwitz_Count
**In plain words:** Counts the Hurwitz quaternions of norm N (24 times the sum of the odd divisors). **Call:** `Hurwitz_Count (N : Interfaces.Unsigned_64; Result : out Interfaces.Unsigned_64; Err : out Error)`. **Units:** A count. **Limits:** N > 0. **Errors:** Invalid_Input for N = 0; No_Value on overflow. **Example:** `Hurwitz_Count (2, C, E)`
### Octonion_Count
**In plain words:** Counts the integral octonions of norm N (240 times the sum of the cubes of the divisors). **Call:** `Octonion_Count (N : Interfaces.Unsigned_64; Result : out Interfaces.Unsigned_64; Err : out Error)`. **Units:** A count. **Limits:** N > 0. **Errors:** Invalid_Input for N = 0; No_Value on overflow. **Example:** `Octonion_Count (2, C, E)`
### Hurwitz_For_Each
**In plain words:** Calls a procedure for each Hurwitz quaternion of norm N, in a fixed order. **Call:** `Hurwitz_For_Each (N : Interfaces.Unsigned_64; Visit : Visit_4; Err : out Error)`. **Units:** Doubled coordinates. **Limits:** N > 0. **Errors:** Invalid_Input for N = 0; No_Value when 4 N does not fit. **Example:** `Hurwitz_For_Each (1, Show'Access, E)`
### Octonion_For_Each
**In plain words:** Calls a procedure for each integral octonion of the order and norm N. **Call:** `Octonion_For_Each (Order : Integer; N : Interfaces.Unsigned_64; Visit : Visit_8; Err : out Error)`. **Units:** Doubled coordinates. **Limits:** Order 1 .. 7; N > 0. **Errors:** Invalid_Input; No_Value when 4 N does not fit. **Example:** `Octonion_For_Each (1, 1, Show'Access, E)`
### Hurwitz_Unit
**In plain words:** Gives unit number Index (0 .. 23) in the order of Hurwitz_For_Each. **Call:** `Hurwitz_Unit (Index : Integer; Result : out Hurwitz; Err : out Error)`. **Units:** Doubled coordinates. **Limits:** Index 0 .. 23. **Errors:** Invalid_Input for an index outside 0 .. 23. **Example:** `Hurwitz_Unit (0, U, E)`
### Octonion_Unit
**In plain words:** Gives unit number Index (0 .. 239) in the order of Octonion_For_Each. **Call:** `Octonion_Unit (Order : Integer; Index : Integer; Result : out Octonion; Err : out Error)`. **Units:** Doubled coordinates. **Limits:** Order 1 .. 7; Index 0 .. 239. **Errors:** Invalid_Input. **Example:** `Octonion_Unit (1, 0, U, E)`
### Hurwitz_Nearest
**In plain words:** Gives the nearest Hurwitz quaternion to a point. **Call:** `Hurwitz_Nearest (P : Float_Point_4; Result : out Hurwitz; Err : out Error)`. **Units:** P in units; the result in doubled coordinates. **Limits:** Finite P. **Errors:** Invalid_Input for a nonfinite coordinate; No_Value for a coordinate that is too large. **Example:** `Hurwitz_Nearest ([0.4, 0.4, 0.4, 0.4], R, E)`
### Hurwitz_Nearest_Exact
**In plain words:** The same for an exact point of fractions. **Call:** `Hurwitz_Nearest_Exact (P : Ratio_Point_4; Result : out Hurwitz; Err : out Error)`. **Units:** P in units. **Limits:** Fractions. **Errors:** No_Value for a coordinate that is too large. **Example:** `Hurwitz_Nearest_Exact (P, R, E)`
### Octonion_Nearest
**In plain words:** Gives the nearest integral octonion of the order to a point. **Call:** `Octonion_Nearest (Order : Integer; P : Float_Point_8; Result : out Octonion; Err : out Error)`. **Units:** P in units; the result in doubled coordinates. **Limits:** Order 1 .. 7; finite P. **Errors:** Invalid_Input; No_Value. **Example:** `Octonion_Nearest (1, P, R, E)`
### Octonion_Nearest_Exact
**In plain words:** The same for an exact point of fractions. **Call:** `Octonion_Nearest_Exact (Order : Integer; P : Ratio_Point_8; Result : out Octonion; Err : out Error)`. **Units:** P in units. **Limits:** Order 1 .. 7. **Errors:** Invalid_Input; No_Value. **Example:** `Octonion_Nearest_Exact (1, P, R, E)`
### Hurwitz_Div_Rem_Right
**In plain words:** Divides with remainder: a = q b + r with N(r) <= N(b)/2. **Call:** `Hurwitz_Div_Rem_Right (A, B : Hurwitz; Q, R : out Hurwitz; Err : out Error)`. **Units:** Doubled coordinates. **Limits:** B nonzero. **Errors:** Invalid_Input for a non-Hurwitz argument or B zero; No_Value on overflow. **Example:** `Hurwitz_Div_Rem_Right (A, B, Q, R, E)`
### Hurwitz_Div_Rem_Left
**In plain words:** Divides with remainder on the other side: a = b q + r. **Call:** `Hurwitz_Div_Rem_Left (A, B : Hurwitz; Q, R : out Hurwitz; Err : out Error)`. **Units:** Doubled coordinates. **Limits:** B nonzero. **Errors:** Invalid_Input; No_Value on overflow. **Example:** `Hurwitz_Div_Rem_Left (A, B, Q, R, E)`
### Octonion_Div_Rem_Right
**In plain words:** Divides integral octonions with remainder: r = a - q b. **Division with remainder of integral octonions:** with order 1, a = (14, 2, 0, 0, 0, 0, 0, 0) and b = (4, 2, 0, 0, 0, 2, 0, 0) in doubled coordinates, q = (6, -2, 0, 0, 0, -2, 0, 0) and r = (-2, 0, 0, 0, 0, -2, 0, 0); the test `Symmetry : octonion division with remainder` checks it. **Call:** `Octonion_Div_Rem_Right (Order : Integer; A, B : Octonion; Q, R : out Octonion; Err : out Error)`. **Units:** Doubled coordinates. **Limits:** Order 1 .. 7; B nonzero. **Errors:** Invalid_Input for a bad order, an element outside the order or B zero; No_Value on overflow. **Example:** `Octonion_Div_Rem_Right (1, [14, 2, 0, 0, 0, 0, 0, 0], [4, 2, 0, 0, 0, 2, 0, 0], Q, R, E)`
### Octonion_Div_Rem_Left
**In plain words:** Divides on the other side: r = a - b q. **Call:** `Octonion_Div_Rem_Left (Order : Integer; A, B : Octonion; Q, R : out Octonion; Err : out Error)`. **Units:** Doubled coordinates. **Limits:** Order 1 .. 7; B nonzero. **Errors:** Invalid_Input; No_Value on overflow. **Example:** `Octonion_Div_Rem_Left (1, A, B, Q, R, E)`
### Work_Len
**In plain words:** Gives the work size for a zero divisor test. **Call:** `Zero_Divisors.Work_Len (Levels : Natural) return Natural`. **Units:** A count of entries. **Limits:** 4 to the power Levels. **Errors:** None. **Example:** `Work_Len (5)`
### Is_Zero_Divisor_In
**In plain words:** Tells you whether a nonzero element of a Cayley-Dickson algebra has a nonzero partner that makes zero. Exact elimination without fractions. **Call:** `Zero_Divisors.Is_Zero_Divisor_In (Sg : Signature; S : Side; V : Int_Array; Work : in out Int_Array; Result : out Boolean; Err : out Error)`. **Units:** Coefficients of v are free integers. **Limits:** Dimension up to 64; V has Dim entries; Work has Dim * Dim entries. **Errors:** Invalid_Input for a wrong length; No_Value on overflow. **Example:** `Is_Zero_Divisor_In (Sedenion, Left, V, W, B, E)`
### Annihilator_In
**In plain words:** Gives a basis of the annihilator: the elements that v sends to zero. **Call:** `Zero_Divisors.Annihilator_In (Sg : Signature; S : Side; V : Int_Array; Work : in out Int_Array; Out_V : in out Int_Array; Count : out Natural; Err : out Error)`. **Units:** Integers, not scaled. **Limits:** Out_V holds Dim entries per vector; Count is the dimension. **Errors:** Invalid_Input; No_Value on overflow. **Example:** `Annihilator_In (Sedenion, Left, V, W, O, N, E)`
### Is_Zero_Divisor_Float_In
**In plain words:** The float test with the answer Yes, No or Unknown. **Call:** `Zero_Divisors.Is_Zero_Divisor_Float_In (Sg : Signature; S : Side; V : Float_Array; Work : in out Float_Array; Result : out Test_Result; Err : out Error)`. **Units:** Coefficients in any unit. **Limits:** Finite V. **Errors:** Invalid_Input for a wrong length or nonfinite input. **Example:** `Is_Zero_Divisor_Float_In (Sedenion, Left, V, W, T, E)`
### Annihilator_Float_In
**In plain words:** Gives an orthonormal basis of the annihilator for a float vector. **Call:** `Zero_Divisors.Annihilator_Float_In (Sg : Signature; S : Side; V : Float_Array; Work : in out Float_Array; Out_V : in out Float_Array; Count : out Natural; Err : out Error)`. **Units:** Dimensionless unit vectors. **Limits:** Finite V. **Errors:** Invalid_Input; No_Value when the basis is degenerate. **Example:** `Annihilator_Float_In (Sedenion, Left, V, W, O, N, E)`
### Two_Term_Zero_Divisor_Count
**In plain words:** Counts the elements e_i + s e_j that have a two-term partner, and the planes (i, j). **Zero divisors of dimension 32:** Levels = 5 gives 588 elements in 294 planes (dimension 16: 84 and 42; dimension 64: 3036 and 1518). **Call:** `Zero_Divisors.Two_Term_Zero_Divisor_Count (Levels : Integer; Elements, Planes : out Natural; Err : out Error)`. **Units:** Counts. **Limits:** Levels 0 .. 6. **Errors:** Invalid_Input for Levels above 6. **Example:** `Two_Term_Zero_Divisor_Count (5, El, Pl, E)`
### Two_Term_Zero_Divisor_Planes
**In plain words:** Lists the planes (i, j) of dimension 2**Levels that hold a two-term zero divisor. For Levels = 5 the list has 294 planes; for each plane, e_i + e_j or e_i - e_j is a zero divisor of dimension 32 (the test `Symmetry: zero divisors any dimension` checks it). **Call:** `Zero_Divisors.Two_Term_Zero_Divisor_Planes (Levels : Integer; Out_P : in out Plane_List; Count : out Natural; Err : out Error)`. **Units:** Basis indices 0 .. 63. **Limits:** Count is the total; the available prefix is written. **Errors:** Invalid_Input for Levels above 6. **Example:** `Two_Term_Zero_Divisor_Planes (5, Planes, N, E)`
### Annihilator_Angles
**In plain words:** Gives the four principal angles between the annihilators of two sedenion zero divisors. **Call:** `Zero_Divisors.Annihilator_Angles (V, U : Float_Array; Out_A : in out Float_Array; Err : out Error)`. **Units:** Radians, ascending. **Limits:** V and U have 16 entries; Out_A has 4. **Errors:** Invalid_Input for a wrong length or an input that is not a zero divisor; No_Value when undecided. **Example:** `Annihilator_Angles (V, U, A, E)`
### Zero_Divisor_From_Octonions
**In plain words:** Builds the sedenion zero divisor (0, a, 0, b) from two orthonormal imaginary octonion parts. **Call:** `Zero_Divisors.Zero_Divisor_From_Octonions (A, B : Float_Array; Out_V : in out Float_Array; Err : out Error)`. **Units:** Dimensionless. **Limits:** A and B have 7 entries; Out_V has 16. **Errors:** Invalid_Input when not orthonormal. **Example:** `Zero_Divisor_From_Octonions (A, B, V, E)`
### Derivation_Matrix
**In plain words:** Gives the derivation D(a,b) of the octonions as a matrix. **Call:** `Symmetry.Derivation_Matrix (A, B : Vector8; Result : out Matrix8; Err : out Error)`. **Units:** Units of the coefficients. **Limits:** 8 entries each. **Errors:** No_Value on overflow. **Example:** `Derivation_Matrix (A, B, M, E)`
### Is_Derivation
**In plain words:** Tells you whether a matrix obeys the Leibniz rule for the octonions. **Call:** `Symmetry.Is_Derivation (M : Matrix8; Result : out Boolean; Err : out Error)`. **Units:** Units of the coefficients. **Limits:** Finite entries. **Errors:** Invalid_Input for a nonfinite entry; No_Value on overflow. **Example:** `Is_Derivation (M, B, E)`
### Is_Automorphism
**In plain words:** Tells you whether a matrix keeps the octonion product. **Call:** `Symmetry.Is_Automorphism (M : Matrix8; Result : out Boolean; Err : out Error)`. **Units:** Units of the coefficients. **Limits:** Finite entries. **Errors:** Invalid_Input; No_Value. **Example:** `Is_Automorphism (M, B, E)`
### Derivation_Defect
**In plain words:** Gives the largest gap in the derivation rule. **Call:** `Symmetry.Derivation_Defect (M : Matrix8; Result : out Num; Err : out Error)`. **Units:** Units of the coefficients. **Limits:** Float instance. **Errors:** Invalid_Input; No_Value. **Example:** `Derivation_Defect (M, D, E)`
### Automorphism_Defect
**In plain words:** Gives the largest gap in the automorphism rule. **Call:** `Symmetry.Automorphism_Defect (M : Matrix8; Result : out Num; Err : out Error)`. **Units:** Units of the coefficients. **Limits:** Float instance. **Errors:** Invalid_Input; No_Value. **Example:** `Automorphism_Defect (M, D, E)`
### Derivation_Basis
**In plain words:** Gives the 14 derivations of the pairs (1,2) to (4,7). **Call:** `Symmetry.Derivation_Basis (Result : out Basis14; Err : out Error)`. **Units:** Integers in the exact instance. **Limits:** None. **Errors:** No_Value on overflow. **Example:** `Derivation_Basis (Basis, E)`
### Automorphism_From_Triple
**In plain words:** Builds the automorphism that sends e1, e2, e4 to a basic triple of unit imaginary octonions. **Call:** `Symmetry.Automorphism_From_Triple (U : Vector_Triple; Result : out Matrix8; Err : out Error)`. **Units:** Units of the coefficients. **Limits:** U is a basic triple. **Errors:** Invalid_Input when U is not a basic triple. **Example:** `Automorphism_From_Triple (U, M, E)`
### Automorphism_From_Triple_Tol
**In plain words:** The same with a tolerance on the equations of the triple. **Call:** `Symmetry.Automorphism_From_Triple_Tol (U : Vector_Triple; Tol : Num; Result : out Matrix8; Err : out Error)`. **Units:** Tol in the units of the squares of the coefficients. **Limits:** Tol finite and not negative. **Errors:** Invalid_Input for a bad Tol or a bad triple. **Example:** `Automorphism_From_Triple_Tol (U, 1.0E-12, M, E)`
### Exp_Derivation
**In plain words:** Gives the exponential of a derivation (an automorphism) and its defect. **Call:** `Symmetry.Exp_Derivation (D : Matrix8; Result : out Matrix8; Defect : out Num; Err : out Error)`. **Units:** Dimensionless. **Limits:** Float instance; 24 Taylor terms with scaling and squaring. **Errors:** Invalid_Input for a nonfinite entry; No_Value. **Example:** `Exp_Derivation (D, M, Df, E)`
### Triality_Matrices
**In plain words:** Gives the matrices L_u, R_u and L_u R_u. **Call:** `Symmetry.Triality_Matrices (U : Vector8; Result : out Matrix_Triple; Err : out Error)`. **Units:** Units of u. **Limits:** 8 entries. **Errors:** No_Value on overflow. **Example:** `Triality_Matrices (U, T, E)`
### Triality_Identity_Holds
**In plain words:** Tells you whether (u (x y)) u = (u x) (y u). **Call:** `Symmetry.Triality_Identity_Holds (U, X, Y : Vector8; Result : out Boolean; Err : out Error)`. **Units:** Units of the coefficients. **Limits:** 8 entries each. **Errors:** No_Value on overflow. **Example:** `Triality_Identity_Holds (U, X, Y, B, E)`
## Release notes

0.1.1: The Ada port covers all 55 algebra operations. This page and the checked example are included. No Ada package has been published.

`RT` means an instance of `Ricemath_Algebras.Rotation`. Quaternions are (w, x, y, z); matrices are row-major. The arithmetic runs in `Long_Float` and the result is rounded to `Real`.

### rotation_from_matrix
**In plain words:** Converts a proper row-major 3 by 3 rotation matrix to a unit quaternion (w, x, y, z). **Call:** `RT.Rotation_From_Matrix (Matrix : Mat9) return Quad_Result`. **Units:** Input 1; output 1. **Limits:** Mat9 has nine finite values. The residuals of M*M^T-I and det(M)-1 must be at most 128 epsilon, where epsilon is `Real'Model_Epsilon`. **Errors:** Invalid_Input matrix for a value that is not finite or a matrix that is not a proper rotation. **Example:** `R := RT.Rotation_From_Matrix ([0.0, 0.0, 1.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0]);` gives (0.5, 0.5, 0.5, 0.5).
### to_axis_angle
**In plain words:** Gives the unit axis and the angle of a quaternion. The identity gives axis (1, 0, 0) and angle 0. **Call:** `RT.To_Axis_Angle (Q : Quad) return Axis_Angle_Result`. **Units:** Input 1; angle rad, in 0 .. 2*pi. **Limits:** Q has four finite values and is not zero. Q need not have length one. **Errors:** Invalid_Input q for a zero or nonfinite quaternion. **Example:** `R := RT.To_Axis_Angle ([0.5, 0.5, 0.5, 0.5]);` gives angle 2.0943951 rad.
### from_rotation_vector
**In plain words:** Gives the unit quaternion of a rotation vector. The direction is the axis and the length is the angle. **Call:** `RT.From_Rotation_Vector (Vector : Vec3) return Quad_Result`. **Units:** Input rad; output 1. **Limits:** Vector has three finite values. **Errors:** Invalid_Input vector for a nonfinite value; No_Value when the length does not fit. **Example:** `R := RT.From_Rotation_Vector ([0.6, 0.0, 0.0]);`
### to_rotation_vector
**In plain words:** Gives the principal rotation vector of a quaternion. Its length is at most pi. **Call:** `RT.To_Rotation_Vector (Q : Quad) return Vec3_Result`. **Units:** Input 1; output rad. **Limits:** Q has four finite values and is not zero. **Errors:** Invalid_Input q for a zero or nonfinite quaternion. **Example:** `R := RT.To_Rotation_Vector ([0.5, 0.5, 0.5, 0.5]);`
### from_euler
**In plain words:** Gives the unit quaternion of three fixed-axis Euler angles. The angles apply in the order of the letters of the order. **Call:** `RT.From_Euler (Angles : Vec3; Order : Euler_Order) return Quad_Result`. **Units:** Input rad; output 1. **Limits:** Angles has three finite values. Order is one of the twelve values XYZ, XZY, YXZ, YZX, ZXY, ZYX, XYX, XZX, YXY, YZY, ZXZ, ZYZ. **Errors:** Invalid_Input angles for a nonfinite angle. **Example:** `R := RT.From_Euler ([0.3, 0.7, -1.2], RT.XYZ);`
### to_euler
**In plain words:** Gives the Euler angles of a quaternion and a flag for gimbal lock. At lock the third angle is zero. **Call:** `RT.To_Euler (Q : Quad; Order : Euler_Order) return Euler_Result`. **Units:** Input 1; output rad. **Limits:** Q has four finite values and is not zero. **Errors:** Invalid_Input q for a zero or nonfinite quaternion. **Example:** `R := RT.To_Euler ([0.5, 0.5, 0.5, 0.5], RT.ZYX);`
### mean_rotation
**In plain words:** Gives the weighted mean rotation: the largest eigenvector of the sum of w*q*q^T. The sign of a quaternion has no effect. **Call:** `RT.Mean_Rotation (Quaternions : Quad_Array; Weights : Real_Array) return Quad_Result`. **Units:** Input 1; output 1. **Limits:** One nonnegative weight for each quaternion; the weights have a positive sum; no quaternion is zero. **Errors:** Invalid_Input weights for a bad weight list; Invalid_Input quaternions for a bad quaternion. **Example:** `R := RT.Mean_Rotation ([[1.0, 0.0, 0.0, 0.0]], [1.0]);`

## Functions that Ada does not have yet

Every C function of the algebras header and the exact header has an Ada function in this release, by its own name or by another name that is listed below. The coverage test in `ada/tests/gate.mjs` reads the C header and fails when a name is missing.

These C names are in Ada under another name or by a generic call, so they are not missing: `cd_mul`, `quaternion_mul` and `split_octonion_mul` are `Cd.Mul` with the signature of the algebra; `split_quaternion_to_matrix` and `split_quaternion_from_matrix` are `Split_Quaternion.To_Matrix` and `From_Matrix`; `cd_conj` and `cd_norm` are `Cd.Conj` and `Cd.Norm`. `compose_u`, `inverse_rotation_u` and `octonion_table_product` are `Compose_U`, `Inverse_Rotation_U` and `Table_Product` above (the plain `compose` and `inverse_rotation` do not exist in Rust).

`cd_conj` and `cd_norm` are `Cd.Conj` and `Cd.Norm`; `split_quaternion_from_matrix` and `split_quaternion_to_matrix` are `SQ.From_Matrix` and `SQ.To_Matrix`.

## Exact division, determinant and uncertain quotient

All nine Rust functions `associator_exact`, `inverse_exact`, `div_right_exact`, `div_left_exact`, `zero_divisor_quartic`, `left_determinant`, `div_right_u`, `div_left_u` and `evaluate_u` are in Ada. The six exact ones are in package `Ricemath_Algebras.Exact_Division` (over `Exact.Ratio`, no float). The three with a covariance are in the generic package `Ricemath_Algebras.Uncertain_Division`. Tests: `ada/tests/exact_division_tests.adb` (rows of the files `coefficients.tsv` with a zero irrational part, and `sedenion.tsv` in the shared test data folder) and `ada/tests/uncertain_division_tests.adb` (central differences, and one invalid input each). Rows of `coefficients.tsv` with a nonzero irrational part (a surd `a + b sqrt(d)`) are not run in Ada, because Ada has no `Surd` type; that is a limit of the test, not of the functions.

### Associator_Exact
**In plain words:** Gives (a b) c - a (b c) with fractions. **Call:** `Exact_Division.Associator_Exact (Sig, A, B, C, O, E)`. **Units:** Cubed units of the coefficients. **Limits:** Each element has Dim fractions. **Errors:** Invalid_Input for a bad length; No_Value outside the i128 range. **Example:** `Associator_Exact (Sig, A, B, C, O, E)`
### Inverse_Exact
**In plain words:** Gives a* / N(a) with fractions. **Call:** `Exact_Division.Inverse_Exact (Sig, A, O, E)`. **Units:** Reciprocal units. **Limits:** Dim fractions. **Errors:** Invalid_Input; No_Value for a zero norm or a result outside the i128 range. **Example:** `Inverse_Exact (Sig, A, O, E)`
### Div_Right_Exact
**In plain words:** Gives a inverse(b) with fractions. **Call:** `Exact_Division.Div_Right_Exact (Sig, A, B, O, E)`. **Units:** Ratio of the units. **Limits:** Dim fractions each. **Errors:** As Inverse_Exact for b. **Example:** `Div_Right_Exact (Sig, A, B, O, E)`
### Div_Left_Exact
**In plain words:** Gives inverse(b) a with fractions. **Call:** `Exact_Division.Div_Left_Exact (Sig, A, B, O, E)`. **Units:** Ratio of the units. **Limits:** Dim fractions each. **Errors:** As Inverse_Exact for b. **Example:** `Div_Left_Exact (Sig, A, B, O, E)`
### Zero_Divisor_Quartic
**In plain words:** Gives the quartic that is zero exactly for a sedenion zero divisor. **Call:** `Exact_Division.Zero_Divisor_Quartic (V, Value, E)`. **Units:** Fourth power of the units. **Limits:** 16 coordinates. **Errors:** Invalid_Input when the length is not 16; No_Value outside the i128 range. **Example:** `Zero_Divisor_Quartic (V, X, E)`
### Left_Determinant
**In plain words:** Gives the determinant of the left multiplication matrix of a sedenion. **Call:** `Exact_Division.Left_Determinant (V, Value, E)`. **Units:** Sixteenth power of the units. **Limits:** 16 coordinates. **Errors:** As Zero_Divisor_Quartic. **Example:** `Left_Determinant (V, X, E)`
### Div_Right_U
**In plain words:** Gives a inverse(b) and its covariance matrix (Dim * Dim numbers, row by row). **Call:** `Uncertain_Division.Div_Right_U (Sig, A, Cov_A, B, Cov_B, O, Cov, E)`. **Units:** Ratio of the units, and its square for the covariance. **Limits:** Covariances finite, symmetric and positive. Float instance. **Errors:** Invalid_Input for a bad element, covariance or output length; No_Value for a zero b. **Example:** `Div_Right_U (Sig, A, CA, B, CB, O, C, E)`
### Div_Left_U
**In plain words:** Gives inverse(b) a and its covariance matrix. **Call:** `Uncertain_Division.Div_Left_U (Sig, A, Cov_A, B, Cov_B, O, Cov, E)`. **Units:** As Div_Right_U. **Limits:** As Div_Right_U. **Errors:** As Div_Right_U. **Example:** `Div_Left_U (Sig, A, CA, B, CB, O, C, E)`
### Evaluate_U
**In plain words:** Gives the value and covariance of a postfix expression. The step codes are Step_Mul, Step_Add, Step_Sub, Step_Neg, Step_Conj and Step_Inv, as in the C library; an input that occurs twice is one variable. **Call:** `Uncertain_Division.Evaluate_U (Sig, Steps, Inputs, Covs, Input_Count, O, Cov, E)`. **Units:** Units of the expression, squared for the covariance. **Limits:** Inputs holds Input_Count * Dim numbers; Covs holds Input_Count * Dim * Dim. **Errors:** Invalid_Input for a bad expression, element or covariance; No_Value for a zero inverse or an overflow. **Example:** `Evaluate_U (Sig, [0, 1, Step_Inv, Step_Mul], X, C, 2, O, Cv, E)`

## Technical notes

The project gate always runs them: when `gprbuild` or `aunit.gpr` is missing, the AUnit step fails and names the tool (`ada/gate.sh` adds `/usr/share/gpr`, `/usr/local/share/gpr` and `$HOME/.local/share/gpr` to `GPR_PROJECT_PATH`).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-algebras/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-algebras/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
