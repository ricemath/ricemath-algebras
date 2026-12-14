--  Generic over the float type. Instances: Float and Long_Float.

generic
   type Real is digits <>;
package Ricemath_Algebras.Real_Types with
    SPARK_Mode => Off
    --  The unit does float arithmetic.
is

   Half            : constant Real := 0.5;
   Two             : constant Real := 2.0;
   Epsilon         : constant Real := Real'Model_Epsilon;
   Mantissa_Digits : constant Positive := Real'Machine_Mantissa;
   Max             : constant Real := Real'Last;
   Min_Positive    : constant Real := Real (2.0**(Real'Machine_Emin - 1));
   Pi_C64          : constant Long_Float := 3.14159265358979323846;
   Pi              : constant Real := Real (Pi_C64);

   function To_C64 (X : Real) return Long_Float
   is (Long_Float (X));
   function Abs_Value (X : Real) return Real;
   function Is_Finite (X : Real) return Boolean;
   function Scale2 (X : Real; E : Integer) return Real;
   function Exponent (X : Real) return Integer;
   --  Exponent uses the libm sentinel values for zero, infinity and NaN.

   function From_C64 (C : Long_Float) return Real
   is (Real (C));
   --  A constant that Rust builds from an f64 is built with this function.

end Ricemath_Algebras.Real_Types;
