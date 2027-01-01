with Ada.Numerics.Big_Numbers.Big_Integers;
use Ada.Numerics.Big_Numbers.Big_Integers;
with Ada.Strings.Unbounded;
with AUnit.Assertions;
with Ricemath_Algebras.Errors;
with Ricemath_Algebras.Exact;               use Ricemath_Algebras.Exact;

package body Exact_Tests is
   use type Ricemath_Algebras.Errors.Error_Kind;

   function Big (X : Integer) return Big_Integer
   is (To_Big_Integer (X));

   procedure Make (N, D : Integer; R : out Ratio);
   procedure Make (N, D : Integer; R : out Ratio) is
      E : Ricemath_Algebras.Errors.Error;
   begin
      New_Ratio (Big (N), Big (D), R, E);
      AUnit.Assertions.Assert
        (E.Kind = Ricemath_Algebras.Errors.No_Error, "construction");
   end Make;

   procedure Check_Normalize (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Check_Normalize (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Item : Ada.Strings.Unbounded.Unbounded_String;
      E    : Ricemath_Algebras.Errors.Error;
   begin
      --  Given "-6/4" and "10", when normalized, then "-3/2" and "10/1".
      Big_Ratio_Normalize ("-6/4", Item, E);
      AUnit.Assertions.Assert
        (E.Kind = Ricemath_Algebras.Errors.No_Error
         and then Ada.Strings.Unbounded.To_String (Item) = "-3/2",
         "reduced fraction");
      Big_Ratio_Normalize ("10", Item, E);
      AUnit.Assertions.Assert
        (E.Kind = Ricemath_Algebras.Errors.No_Error
         and then Ada.Strings.Unbounded.To_String (Item) = "10/1",
         "whole number");
   end Check_Normalize;

   procedure Check_Reduce (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Check_Reduce (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      A, B : Ratio;
   begin
      --  Given 2/4 and -3/-6, when built, then both equal 1/2.
      Make (2, 4, A);
      Make (-3, -6, B);
      AUnit.Assertions.Assert (A = B, "equal");
      AUnit.Assertions.Assert (Numerator (A) = Big (1), "num");
      AUnit.Assertions.Assert (Denominator (A) = Big (2), "den");
   end Check_Reduce;

   procedure Check_Inverse (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Check_Inverse (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      A, B, V : Ratio;
      E       : Ricemath_Algebras.Errors.Error;
   begin
      --  Given 2/3, when inverted, then the value is 3/2; zero has none.
      Make (2, 3, A);
      Make (3, 2, B);
      Inverse (A, V, E);
      AUnit.Assertions.Assert (V = B, "inverse");
      Inverse (Zero, V, E);
      AUnit.Assertions.Assert
        (E.Kind = Ricemath_Algebras.Errors.No_Value, "zero");
      New_Ratio (Big (1), Big (0), V, E);
      AUnit.Assertions.Assert
        (E.Kind = Ricemath_Algebras.Errors.Invalid_Input, "zero den");
   end Check_Inverse;

   procedure Check_Arith (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Check_Arith (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      A, B, C : Ratio;
   begin
      --  Given 1/2 and 1/3, when combined, then 5/6, 1/6, 1/6 and 3/2.
      Make (1, 2, A);
      Make (1, 3, B);
      Make (5, 6, C);
      AUnit.Assertions.Assert (A + B = C, "add");
      Make (1, 6, C);
      AUnit.Assertions.Assert (A - B = C, "sub");
      AUnit.Assertions.Assert (A * B = C, "mul");
      Make (3, 2, C);
      AUnit.Assertions.Assert (A / B = C, "div");
      AUnit.Assertions.Assert (B < A and then A >= B, "order");
   end Check_Arith;

   procedure Check_Range (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Check_Range (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      V : Ratio;
      E : Ricemath_Algebras.Errors.Error;
   begin
      --  Given 2**127, when built, then it does not fit the i128 range.
      New_Ratio (Big (2)**127, Big (1), V, E);
      AUnit.Assertions.Assert
        (E.Kind = Ricemath_Algebras.Errors.No_Value, "overflow");
      New_Ratio (-(Big (2)**127), Big (1), V, E);
      AUnit.Assertions.Assert
        (E.Kind = Ricemath_Algebras.Errors.No_Error, "i128 min fits");
   end Check_Range;

   overriding
   procedure Register_Tests (T : in out Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Check_Normalize'Access, "big ratio normalize");
      Register_Routine (T, Check_Reduce'Access, "ratio reduces");
      Register_Routine (T, Check_Inverse'Access, "ratio inverse and errors");
      Register_Routine (T, Check_Arith'Access, "ratio arithmetic");
      Register_Routine (T, Check_Range'Access, "ratio i128 range");
   end Register_Tests;

   overriding
   function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Exact");
   end Name;
end Exact_Tests;
