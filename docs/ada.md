# Ada library ricemath_algebras

**Languages:** [Rust](https://github.com/ricemath/ricemath-algebras/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-algebras/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-algebras/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-algebras/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-algebras/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-algebras/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-algebras/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-algebras/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#vb)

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

Instantiate each numeric package with `Float` or `Long_Float`. Below, `Cd`, `D`, `L`, `U`, `M`, `SC` and `SQ` mean instances of `Ricemath_Algebras.Cd`, `Division`, `Exp_Log`, `Dual`, `Matrix`, `Split_Complex` and `Split_Quaternion`. `P` means `Ricemath_Algebras.Properties`; `F` means `Ricemath_Algebras.Long_Float_Types`. Use `Ricemath_Algebras.Signatures` and `Ricemath_Algebras.Errors` for the shared types.

`Real` is the chosen float type. Each package has its own array types. `Element` is indexed by any `Natural` range. Its length is `Dim (Sig)`, with the real part first. Output arrays need at least that length; matrix outputs need `Dim (Sig)**2` slots. Extra output slots stay unchanged. `Pair` has indices 1 .. 2; `Quad` has indices 1 .. 4. `Int_Pair` and `Int_Quad` use checked `Long_Long_Integer` coefficients. `Result` has `Item` and `Err`; `Kind_Result` has `Class` and `Err`. Read results only on success.

A `Signature` has `Gammas : Gamma_Array` (six entries, each -1 .. 1) and `Levels : Level_Count` (0 .. 6). Only the first `Levels` entries are used. Named constants are `Real`, `Complex`, `Quaternion`, `Octonion`, `Sedenion`, `Split_Complex`, `Dual`, `Split_Quaternion` and `Split_Octonion`. Coefficients have unit 1. Circular angles use radians; rapidities have unit 1.

`Error.Kind` is `No_Error`, `Invalid_Input` or `No_Value`. Inputs are checked in argument order. Wrong lengths, short output arrays and nonfinite inputs give `Invalid_Input`. Overflow or a missing mathematical answer gives `No_Value`. Never use an output after an error. An Ada subtype constraint can raise `Constraint_Error` before a call.

## Checked example

Save this program as `algebras_example.adb`. The AUnit project includes `ada/examples/`. To build it as a main program, run `gprbuild -j2 -p -P ada/tests/ricemath_algebras_tests.gpr -XRICEMATH_ADA_BUILD="$PWD/target/ada" algebras_example.adb`, then `target/ada/tests/algebras_example`. The AUnit test checks the source and each output line below.

```ada
with Ada.Text_IO;                  use Ada.Text_IO;
with Ricemath_Algebras.Errors;     use Ricemath_Algebras.Errors;
with Ricemath_Algebras.Signatures; use Ricemath_Algebras.Signatures;
with Ricemath_Algebras.Division;
with Ricemath_Algebras.Dual;
with Ricemath_Algebras.Exp_Log;
with Ricemath_Algebras.Properties;

procedure Algebras_Example with SPARK_Mode => Off is
   --  The example uses float arithmetic and text output.
   package D is new Ricemath_Algebras.Division (Long_Float);
   package U is new Ricemath_Algebras.Dual (Long_Float);
   package L is new Ricemath_Algebras.Exp_Log (Long_Float);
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

Calls show parameter types and result types. Examples are Ada statements. Use the package instance named in the call. For element examples, declare `O` as that package's `Element (0 .. 3)`, initialized to zero, and `E : Error`. Matrix examples state their output size. `Sig` denotes `Quaternion` unless stated otherwise.

### Check
**In plain words:** Checks the length and finite coefficients of an element. **Call:** `Cd.Check (Sig : Signature; Name : Text; A : Element) return Error; procedure Basis_Product (Sig : Signature; I, J : Integer; S : out Integer; K : out Natural; Err : out Error); function Sign (Sig : Signature; I, J : Natural) return Integer; function Weight (Sig : Signature; I : Natural) return Integer; procedure Mul (Sig : Signature; A, B : Element; Item : in out Element; Err : out Error); procedure Conj (Sig : Signature; A : Element; Item : in out Element; Err : out Error); procedure Norm (Sig : Signature; A : Element; Result : out Real; Err : out Error); writes output and error parameters`. **Units:** 1. **Limits:** Finite coefficients; dimension 1 .. 64. **Errors:** Invalid_Input names the supplied argument; no arithmetic is done. **Example:** `E := Cd.Check (Quaternion, Name, [1.0, 0.0, 0.0, 0.0]); -- Name : Errors.Text`

### Inverse
**In plain words:** Tells you the element that undoes `a`, the same as 1 divided by `a`. You need it to solve `a * x = 1`. **Call:** `D.Inverse (Sig : Signature; A : Element; O : in out Element; E : out Error); procedure Div_Right (Sig : Signature; A, B : Element; O : in out Element; E : out Error); procedure Div_Left (Sig : Signature; A, B : Element; O : in out Element; E : out Error); procedure Commutator (Sig : Signature; A, B : Element; O : in out Element; E : out Error); procedure Associator (Sig : Signature; A, B, C : Element; O : in out Element; E : out Error); procedure Moufang_Left (Sig : Signature; X, Y, Z : Element; O : in out Element; E : out Error); procedure Moufang_Right (Sig : Signature; X, Y, Z : Element; O : in out Element; E : out Error); procedure Moufang_Middle (Sig : Signature; X, Y, Z : Element; O : in out Element; E : out Error); writes output and error parameters`. **Units:** 1. **Limits:** Finite coefficients; dimension 1 .. 64. **Errors:** Invalid_Input for nonfinite inputs or wrong array lengths; No_Value for nonfinite arithmetic. No_Value for a zero element or zero norm in the divisor. **Example:** `D.Inverse (Sig, [1.0, 0.0, 0.0, 0.0], O, E);`

### Exp
**In plain words:** Gives `e` raised to an element. You need it to turn a small rotation or boost into a full one. **Call:** `L.Exp (Sg : Signature; A : Element; O : in out Element; E : out Error); procedure Ln (Sg : Signature; A : Element; O : in out Element; E : out Error); procedure Powf (Sg : Signature; A : Element; P : Real; O : in out Element; E : out Error); procedure Sin (Sg : Signature; A : Element; O : in out Element; E : out Error); procedure Cos (Sg : Signature; A : Element; O : in out Element; E : out Error); procedure Sinh (Sg : Signature; A : Element; O : in out Element; E : out Error); procedure Cosh (Sg : Signature; A : Element; O : in out Element; E : out Error); writes output and error parameters`. **Units:** 1. **Limits:** Finite coefficients; dimension 1 .. 64. **Errors:** Invalid_Input for nonfinite inputs or wrong array lengths; No_Value for nonfinite arithmetic. **Example:** `L.Exp (Sig, [1.0, 0.0, 0.0, 0.0], O, E);`

### Dual_Sin
**In plain words:** Gives the sine of a number and its slope. Use it when you need the sine and its derivative in one call. **Call:** `U.Dual_Sin (X : Pair) return Result; function Dual_Cos (X : Pair) return Result; function Dual_Tan (X : Pair) return Result; function Dual_Sinh (X : Pair) return Result; function Dual_Cosh (X : Pair) return Result; function Dual_Tanh (X : Pair) return Result; function Dual_Atan (X : Pair) return Result; function Dual_Sqrt (X : Pair) return Result; function Dual_Powf (X : Pair; P : Real) return Result; function Dual_Asin (X : Pair) return Result; function Dual_Acos (X : Pair) return Result; function Dual_Asinh (X : Pair) return Result; function Dual_Acosh (X : Pair) return Result; function Dual_Atanh (X : Pair) return Result; function Dual_Exp_M1 (X : Pair) return Result; function Dual_Ln_1p (X : Pair) return Result`. **Units:** Input angle rad; value 1; slope per rad times b.. **Limits:** X = [a,b]; returns [f(a), b*f'(a)]. **Errors:** Invalid_Input for nonfinite X or P; No_Value outside the domain or on overflow. **Example:** `R := U.Dual_Sin ([0.5, 1.0]); -- R : U.Result`

### Left_Mul_Matrix
**In plain words:** Gives the matrix that multiplies by `a` on the left. You need it to run a product as a matrix by vector product. **Call:** `M.Left_Mul_Matrix (Sg : Signature; A : Element; O : in out Element; E : out Error); procedure Right_Mul_Matrix (Sg : Signature; A : Element; O : in out Element; E : out Error); procedure Cross7 (U, V : Element; O : in out Element; E : out Error); procedure Is_Zero_Divisor_Pair (Sg : Signature; A, B : Element; Result : out Boolean; E : out Error); type Pair is array (1 .. 6) of Integer range -128 .. 127; type Pair_List is array (Natural range <>) of Pair; procedure Two_Term_Zero_Divisors (Sg : Signature; O : in out Pair_List; Count : out Natural); writes output and error parameters`. **Units:** 1. **Limits:** Finite coefficients; dimension 1 .. 64. O needs at least 16 slots for this example. **Errors:** Invalid_Input for nonfinite inputs or wrong array lengths; No_Value for nonfinite arithmetic. **Example:** `M.Left_Mul_Matrix (Sig, [1.0, 0.0, 0.0, 0.0], O, E);`

### Is_Commutative
**In plain words:** Tells you if the order of a product never matters in this algebra. The real and complex numbers pass; the quaternions do not. **Call:** `P.Is_Commutative (Sg : Signature) return Boolean; function Is_Associative (Sg : Signature) return Boolean; function Is_Alternative (Sg : Signature) return Boolean; function Is_Flexible (Sg : Signature) return Boolean; function Is_Composition (Sg : Signature) return Boolean`. **Units:** 1. **Limits:** Any valid Signature; exact basis checks. **Errors:** None. **Example:** `B := P.Is_Commutative (Quaternion); -- B : Boolean`

### Split_Polar
**In plain words:** Turns a split-complex number into a radius and a boost size (rapidity). You need it to read how far and how fast something moves. **Call:** `SC.Split_Polar (Z : Pair) return Result; function Split_From_Polar (Rho, Phi : Real) return Result; function To_Null_Basis (Z : Pair) return Result; function To_Null_Basis (Z : Int_Pair) return Int_Result; function From_Null_Basis (P : Pair) return Result; function Split_Sqrt (Z : Pair) return Result; function Split_Sin (Z : Pair) return Result; function Split_Cos (Z : Pair) return Result`. **Units:** 1. **Limits:** Pair has two finite coefficients. z0 > abs(z1); Item = [radius, rapidity]. **Errors:** Invalid_Input for nonfinite input or negative Rho; No_Value outside the domain or on overflow. **Example:** `R := SC.Split_Polar ([2.0, 1.0]); -- R : SC.Result`

### split_quaternion_to_matrix
**In plain words:** Writes a split quaternion as a 2 by 2 matrix. You need it to use matrix tools on split quaternions. **Call:** `SQ.To_Matrix (Q : Quad) return Result; function To_Matrix (Q : Int_Quad) return Int_Result; function From_Matrix (M : Quad) return Result; function Kind (Q : Int_Quad) return Kind_Result; function Kind (Q : Quad) return Kind_Result`. **Units:** 1. **Limits:** Quad has four finite coefficients; matrices are row-major. Also accepts Int_Quad with checked integer arithmetic. **Errors:** Invalid_Input for nonfinite inputs or wrong array lengths; No_Value for nonfinite arithmetic. **Example:** `R := SQ.To_Matrix ([1.0, 2.0, 3.0, 4.0]);`

### Dim
**In plain words:** Returns the number of coefficients. **Call:** `Signatures.Dim (S : Signature) return Positive is (2**S.Levels); Real : constant Signature := ([0, 0, 0, 0, 0, 0], 0); Complex : constant Signature := ([-1, 0, 0, 0, 0, 0], 1); Quaternion : constant Signature := ([-1, -1, 0, 0, 0, 0], 2); Octonion : constant Signature := ([-1, -1, -1, 0, 0, 0], 3); Sedenion : constant Signature := ([-1, -1, -1, -1, 0, 0], 4); Split_Complex : constant Signature := ([1, 0, 0, 0, 0, 0], 1); Dual : constant Signature := ([0, 0, 0, 0, 0, 0], 1); Split_Quaternion : constant Signature := ([-1, 1, 0, 0, 0, 0], 2); Split_Octonion : constant Signature := ([-1, -1, 1, 0, 0, 0], 3); writes output and error parameters`. **Units:** 1. **Limits:** Use valid values of the declared types. **Errors:** None within the stated limits. **Example:** `N := Signatures.Dim (Quaternion); -- N : Positive`

### Invalid
**In plain words:** Builds an invalid input error. **Call:** `Errors.Invalid (Name : Text; Reason : Text) return Error is (Kind => Invalid_Input, Name => Name, Reason => Reason); function No_Value_Error (Reason : Text) return Error is (Kind => No_Value, No_Value_Reason => Reason); Overflow_Reason : aliased constant String := "the result or an intermediate value does not fit the scalar type"; function Overflow return Error is (No_Value_Error (Overflow_Reason'Access)); function Display (E : Error) return String`. **Units:** 1. **Limits:** Use valid values of the declared types. Text references must be nonnull and remain alive. **Errors:** None within the stated limits. **Example:** `E := Errors.Invalid (Name, Reason); -- library-level aliased text references`

### To_C64
**In plain words:** Converts a coefficient to Long_Float. **Call:** `F.To_C64 (X : Real) return Long_Float is (Long_Float (X)); function Abs_Value (X : Real) return Real; function Is_Finite (X : Real) return Boolean; function Scale2 (X : Real; E : Integer) return Real; function Exponent (X : Real) return Integer; function From_C64 (C : Long_Float) return Real is (Real (C)); writes output and error parameters`. **Units:** 1. **Limits:** Use valid values of the declared types. **Errors:** None within the stated limits. **Example:** `Y := F.To_C64 (0.5); -- Y : Long_Float`

## Release notes

0.1.1: The Ada port covers all 55 algebra operations. This page and the checked example are included. No Ada package has been published.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-algebras/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-algebras/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
