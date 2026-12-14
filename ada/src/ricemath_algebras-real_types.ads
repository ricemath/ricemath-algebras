--  Generic over the float type. Instances: Float and Long_Float.

generic
   type Real is digits <>;
package Ricemath_Algebras.Real_Types with
    SPARK_Mode => Off
    --  The unit does float arithmetic.
is

   function From_C64 (C : Long_Float) return Real
   is (Real (C));
   --  A constant that Rust builds from an f64 is built with this function.

end Ricemath_Algebras.Real_Types;
