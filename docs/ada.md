# Ada library ricemath_algebras
**Languages:** [Rust](https://github.com/ricemath/ricemath-algebras/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-algebras/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-algebras/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-algebras/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-algebras/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-algebras/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-algebras/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-algebras/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-algebras/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-algebras/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-algebras/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-algebras/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-algebras/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-algebras/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#vb)
This native Ada 2022 library works with complex numbers, quaternions, octonions, split numbers and dual numbers. It computes products, inverses, elementary functions and slopes. A signature selects up to six doublings, or 64 coefficients.
## Install
The Ada package version is 0.1.1. The owner will publish it later. After it enters the Alire index, use `alr with ricemath_algebras` in your application. Add `with "ricemath_algebras";` to your GPR project. AUnit is needed only for the tests.
To use a clone now, clone `https://github.com/ricemath/ricemath-algebras`, then run from the repository root:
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
### Hurwitz_Nearest_Exact
**In plain words:** Finds the Hurwitz quaternion nearest to an exact point. **Call:** `Hurwitz_Nearest_Exact (P : Ratio_Array; Item : out Int_Array; Err : out Error), in `Ricemath_Algebras.Integral``. **Units:** 1. The result has doubled coordinates: the value 1/2 is stored as 1. **Limits:** `P` has 4 (Hurwitz) or 8 (octonion) exact fractions. `Order` is 1 to 7. **Errors:** Invalid_Input names order, p or out. No_Value when a result does not fit `Long_Long_Integer`. **Example:** `Hurwitz_Nearest_Exact (P, Item, E);`
### Octonion_Nearest_Exact
**In plain words:** Finds the integral octonion of an order nearest to an exact point. **Call:** `Octonion_Nearest_Exact (Order : Integer; P : Ratio_Array; Item : out Int_Array; Err : out Error), in `Ricemath_Algebras.Integral``. **Units:** 1. The result has doubled coordinates: the value 1/2 is stored as 1. **Limits:** `P` has 4 (Hurwitz) or 8 (octonion) exact fractions. `Order` is 1 to 7. **Errors:** Invalid_Input names order, p or out. No_Value when a result does not fit `Long_Long_Integer`. **Example:** `Octonion_Nearest_Exact (1, P, Item, E);`
### Hurwitz_Div_Rem_Right
**In plain words:** Divides with a remainder: A = Q B + R, with N(R) smaller than N(B). **Call:** `Hurwitz_Div_Rem_Right (A, B : Int_Array; Q, R : out Int_Array; Err : out Error), in `Ricemath_Algebras.Integral``. **Units:** 1. Doubled coordinates. **Limits:** `A` and `B` are in the lattice (all even or all odd for Hurwitz). `B` is not zero. **Errors:** Invalid_Input names order, a, b or out. No_Value on overflow. **Example:** `Hurwitz_Div_Rem_Right (A, B, Q, R, E);`
### Hurwitz_Div_Rem_Left
**In plain words:** Divides with a remainder: A = B Q + R, with N(R) smaller than N(B). **Call:** `Hurwitz_Div_Rem_Left (A, B : Int_Array; Q, R : out Int_Array; Err : out Error), in `Ricemath_Algebras.Integral``. **Units:** 1. Doubled coordinates. **Limits:** `A` and `B` are in the lattice (all even or all odd for Hurwitz). `B` is not zero. **Errors:** Invalid_Input names order, a, b or out. No_Value on overflow. **Example:** `Hurwitz_Div_Rem_Left (A, B, Q, R, E);`
### Octonion_Div_Rem_Right
**In plain words:** Divides with a remainder: A = Q B + R, with N(R) smaller than N(B). **Call:** `Octonion_Div_Rem_Right (Order : Integer; A, B : Int_Array; Q, R : out Int_Array; Err : out Error), in `Ricemath_Algebras.Integral``. **Units:** 1. Doubled coordinates. **Limits:** `A` and `B` are in the lattice (all even or all odd for Hurwitz). `B` is not zero. **Errors:** Invalid_Input names order, a, b or out. No_Value on overflow. **Example:** `Octonion_Div_Rem_Right (1, A, B, Q, R, E);`
### Octonion_Div_Rem_Left
**In plain words:** Divides with a remainder: A = B Q + R, with N(R) smaller than N(B). **Call:** `Octonion_Div_Rem_Left (Order : Integer; A, B : Int_Array; Q, R : out Int_Array; Err : out Error), in `Ricemath_Algebras.Integral``. **Units:** 1. Doubled coordinates. **Limits:** `A` and `B` are in the lattice (all even or all odd for Hurwitz). `B` is not zero. **Errors:** Invalid_Input names order, a, b or out. No_Value on overflow. **Example:** `Octonion_Div_Rem_Left (1, A, B, Q, R, E);`
### Hurwitz_For_Each
**In plain words:** Calls your procedure once for each lattice element of norm N. **Call:** `Hurwitz_For_Each (N : Long_Long_Integer; Err : out Error), a generic procedure with the formal `procedure Visit (X : Int_Array)`, in `Ricemath_Algebras.Integral``. **Units:** 1. Doubled coordinates. **Limits:** N is above 0 and `4 N` fits `Long_Long_Integer`. **Errors:** Invalid_Input names order or n. No_Value when `4 N` does not fit. **Example:** `procedure Each is new Hurwitz_For_Each (Visit); Each (1, E);`
### Octonion_For_Each
**In plain words:** Calls your procedure once for each lattice element of norm N. **Call:** `Octonion_For_Each (Order : Integer; N : Long_Long_Integer; Err : out Error), a generic procedure with the formal `procedure Visit (X : Int_Array)`, in `Ricemath_Algebras.Integral``. **Units:** 1. Doubled coordinates. **Limits:** N is above 0 and `4 N` fits `Long_Long_Integer`. **Errors:** Invalid_Input names order or n. No_Value when `4 N` does not fit. **Example:** `procedure Each is new Octonion_For_Each (Visit); Each (1, 1, E);`
### Big_Ratio_Quotient
**In plain words:** Divides two fractions of any size exactly. **Call:** `Big_Ratio_Quotient (X, Y : String; Item : out Unbounded_String; Error : out Errors.Error)`, in `Ricemath_Algebras.Exact`. **Units:** 1. **Limits:** X and Y are decimal text `p/q` or `p`, with q above 0. The result is text `p/q` in lowest terms. **Errors:** Invalid_Input names x or y. No_Value when Y is zero. **Example:** `Big_Ratio_Quotient ("1", "3/9", Item, E);`
## Release notes

0.1.1: The Ada port covers all 55 algebra operations. This page and the checked example are included. No Ada package has been published.

## Functions that Ada does not have yet

Every C function of the algebras header and the exact header has an Ada function in this release, by its own name or by another name that is listed below. The coverage test in `ada/tests/gate.mjs` reads the C header and fails when a name is missing.


These C names are in Ada under another name or by a generic call, so they are not missing: `cd_mul`, `quaternion_mul` and `split_octonion_mul` are `Cd.Mul` with the signature of the algebra; `split_quaternion_to_matrix` and `split_quaternion_from_matrix` are `Split_Quaternion.To_Matrix` and `From_Matrix`; `cd_conj` and `cd_norm` are `Cd.Conj` and `Cd.Norm`. `compose_u`, `inverse_rotation_u` and `octonion_table_product` are `Compose_U`, `Inverse_Rotation_U` and `Table_Product` above (the plain `compose` and `inverse_rotation` do not exist in Rust).

`cd_conj` and `cd_norm` are `Cd.Conj` and `Cd.Norm`; `split_quaternion_from_matrix` and `split_quaternion_to_matrix` are `SQ.From_Matrix` and `SQ.To_Matrix`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-algebras/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-algebras/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
