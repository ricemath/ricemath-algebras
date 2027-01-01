with Ricemath_Algebras.Errors;
with Ricemath_Algebras.Expression;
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
   --  The conjugate of A: the first interval is kept, the others are
   --  negated. Invalid_Input names a. Item needs the length of A.
   procedure Interval_Conj
     (Sig  : Signature;
      A    : Bounds_Array;
      Item : in out Bounds_Array;
      Err  : out Error);

   --  Intervals that hold (a b) c - a (b c) for every element of A, B, C.
   --  Invalid_Input names a, b, c or out; No_Value on overflow.
   procedure Interval_Associator
     (Sig     : Signature;
      A, B, C : Bounds_Array;
      Item    : in out Bounds_Array;
      Err     : out Error);

   --  The inverse of A: the conjugate divided by the norm interval. Item
   --  needs the length of A. Invalid_Input names a or out; No_Value when the
   --  norm interval holds 0 or on overflow.
   procedure Interval_Inverse
     (Sig  : Signature;
      A    : Bounds_Array;
      Item : in out Bounds_Array;
      Err  : out Error);

   --  Evaluates the postfix expression Steps. Inputs holds the input
   --  elements one after the other (Input_Count times Dim (Sig) intervals).
   --  The result holds the value for every choice of elements inside the
   --  inputs. Invalid_Input names steps, inputs or out. No_Value on overflow
   --  or for the inverse of an element whose norm interval holds 0.
   procedure Interval_Evaluate
     (Sig         : Signature;
      Steps       : Ricemath_Algebras.Expression.Step_Array;
      Input_Count : Natural;
      Inputs      : Bounds_Array;
      Item        : in out Bounds_Array;
      Err         : out Error);

   --  Intervals that hold the product of the factors in every bracketing:
   --  the hull over all bracketings. Factors holds Count elements one after
   --  the other. Invalid_Input names factors (Count below 1, a wrong length
   --  or a bad interval) or out.
   procedure Interval_Product_All_Orders
     (Sig     : Signature;
      Count   : Natural;
      Factors : Bounds_Array;
      Item    : in out Bounds_Array;
      Err     : out Error);
end Ricemath_Algebras.Interval;
