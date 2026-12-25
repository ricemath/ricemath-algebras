with Ricemath_Algebras.Errors;
with Ricemath_Algebras.Signatures;

generic
   type Real is digits <>;
package Ricemath_Algebras.Interval with
    SPARK_Mode => Off
    --  The unit does float arithmetic and uses error text access values.
is
   use Ricemath_Algebras.Errors;
   use Ricemath_Algebras.Signatures;
   type Bounds is record
      Lo, Hi : Real := 0.0;
   end record;
   --  A closed interval [Lo, Hi] of finite values with Lo <= Hi.
   type Bounds_Array is array (Natural range <>) of Bounds;
   --  An element: one interval per coefficient, real part first.
   --  Invalid_Input names a, b or out for a wrong length, an end that is not
   --  finite or Lo above Hi. No_Value on overflow. Never use Item after an
   --  error.
   --  Item_(i xor j) gets the sum of s(i,j) A_i B_j; each operation rounds
   --  outward by one step of Real'Model_Epsilon, or not at all when exact.
   procedure Interval_Mul
     (Sig  : Signature;
      A, B : Bounds_Array;
      Item : in out Bounds_Array;
      Err  : out Error);
   --  An interval that holds N(a) = sum w_i a_i^2 for each element in A.
   --  Unit: square of the unit of a. Invalid_Input names a.
   procedure Interval_Norm
     (Sig : Signature; A : Bounds_Array; Item : out Bounds; Err : out Error);
end Ricemath_Algebras.Interval;
