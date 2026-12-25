with Ada.Numerics.Big_Numbers.Big_Integers;
with Ricemath_Algebras.Errors;
with Ricemath_Algebras.Exact;

package Ricemath_Algebras.Integral
  with
    SPARK_Mode => Off
    --  The unit uses Big_Integers and error text access values.
is
   use Ricemath_Algebras.Errors;
   type Int_Array is array (Natural range <>) of Long_Long_Integer;
   --  Doubled coordinates: the value 1/2 is stored as 1. A Hurwitz quaternion
   --  has 4 entries, all even or all odd. An integral octonion has 8.
   type Ratio_Array is array (Natural range <>) of Exact.Ratio;
   --  Exact point coordinates (not doubled).
   --  Errors: Invalid_Input names order (not 1 .. 7), a, b, p or out for a
   --  wrong length, an input that is not in the lattice, or b = 0; No_Value
   --  when a result does not fit Long_Long_Integer. Never use an output
   --  after an error.

   --  The Hurwitz quaternion nearest to P (length 4).
   procedure Hurwitz_Nearest_Exact
     (P : Ratio_Array; Item : out Int_Array; Err : out Error);
   --  The integral octonion of the order (1 .. 7) nearest to P (length 8).
   procedure Octonion_Nearest_Exact
     (Order : Integer;
      P     : Ratio_Array;
      Item  : out Int_Array;
      Err   : out Error);
   --  Q and R with A = Q B + R (right) or A = B Q + R (left), N(R) < N(B).
   procedure Hurwitz_Div_Rem_Right
     (A, B : Int_Array; Q, R : out Int_Array; Err : out Error);
   procedure Hurwitz_Div_Rem_Left
     (A, B : Int_Array; Q, R : out Int_Array; Err : out Error);
   procedure Octonion_Div_Rem_Right
     (Order : Integer; A, B : Int_Array; Q, R : out Int_Array; Err : out Error);
   procedure Octonion_Div_Rem_Left
     (Order : Integer; A, B : Int_Array; Q, R : out Int_Array; Err : out Error);

   --  Calls Visit once for each Hurwitz quaternion of norm N (N > 0).
   generic
      with procedure Visit (X : Int_Array);
   procedure Hurwitz_For_Each (N : Long_Long_Integer; Err : out Error);
   --  The same for the integral octonions of the order (1 .. 7).
   generic
      with procedure Visit (X : Int_Array);
   procedure Octonion_For_Each
     (Order : Integer; N : Long_Long_Integer; Err : out Error);
end Ricemath_Algebras.Integral;
