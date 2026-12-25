--  Integral quaternions (the Hurwitz order) and integral octonions (the E8
--  lattice). An element is an array of doubled coordinates: the value 1/2 is
--  stored as 1. Every step is checked; an overflow of the 64-bit integer is a
--  No_Value error. Port of src/integral.rs.
--  Citation: definitions; read: none; locator: missing.

with Interfaces;
with Ricemath_Algebras.Errors;
with Ricemath_Algebras.Exact;

package Ricemath_Algebras.Integral
  with
    SPARK_Mode => Off
    --  The unit uses access values and exact fractions.
is
   use Ricemath_Algebras.Errors;

   subtype Int is Long_Long_Integer;
   --  A doubled coordinate. Units: half of the unit.

   type Int_Array is array (Natural range <>) of Int;
   subtype Hurwitz is Int_Array (0 .. 3);
   subtype Octonion is Int_Array (0 .. 7);

   type Float_Array is array (Natural range <>) of Long_Float;
   subtype Float_Point_4 is Float_Array (0 .. 3);
   subtype Float_Point_8 is Float_Array (0 .. 7);

   type Ratio_Array is array (Natural range <>) of Exact.Ratio;
   subtype Ratio_Point_4 is Ratio_Array (0 .. 3);
   subtype Ratio_Point_8 is Ratio_Array (0 .. 7);

   type Visit_4 is access procedure (X : Hurwitz);
   type Visit_8 is access procedure (X : Octonion);

   --  True when all four doubled coordinates have the same parity.
   function Is_Hurwitz (X : Hurwitz) return Boolean;

   --  Order is 1 to 7. Invalid_Input for an order outside 1 to 7.
   procedure Is_Integral_Octonion
     (Order  : Integer;
      X      : Octonion;
      Result : out Boolean;
      Err    : out Error);

   --  a b of two Hurwitz quaternions. Invalid_Input when an argument is not
   --  Hurwitz; No_Value on overflow.
   procedure Hurwitz_Mul
     (A, B : Hurwitz; Result : out Hurwitz; Err : out Error);

   --  The norm (an integer). Invalid_Input when A is not Hurwitz;
   --  No_Value on overflow.
   procedure Hurwitz_Norm (A : Hurwitz; Result : out Int; Err : out Error);

   --  a b in the integral order number Order. Invalid_Input for a bad order
   --  or an element outside the order; No_Value on overflow.
   procedure Integral_Octonion_Mul
     (Order  : Integer;
      A, B   : Octonion;
      Result : out Octonion;
      Err    : out Error);

   --  The norm (an integer) of an integral octonion of the order.
   procedure Octonion_Norm
     (Order : Integer; A : Octonion; Result : out Int; Err : out Error);

   --  24 times the sum of the odd divisors of N. Invalid_Input for N = 0;
   --  No_Value on overflow.
   procedure Hurwitz_Count
     (N : Interfaces.Unsigned_64;
      Result : out Interfaces.Unsigned_64;
      Err    : out Error);

   --  240 times the sum of the cubes of the divisors of N.
   procedure Octonion_Count
     (N : Interfaces.Unsigned_64;
      Result : out Interfaces.Unsigned_64;
      Err    : out Error);

   --  Calls Visit for every Hurwitz quaternion of norm N, in a fixed order.
   --  Invalid_Input for N = 0; No_Value when 4 N does not fit.
   procedure Hurwitz_For_Each
     (N : Interfaces.Unsigned_64; Visit : Visit_4; Err : out Error);

   --  Calls Visit for every integral octonion of the order and norm N.
   procedure Octonion_For_Each
     (Order : Integer;
      N     : Interfaces.Unsigned_64;
      Visit : Visit_8;
      Err   : out Error);

   --  Unit number Index (0 to 23), in the order of Hurwitz_For_Each.
   procedure Hurwitz_Unit
     (Index : Integer; Result : out Hurwitz; Err : out Error);

   --  Unit number Index (0 to 239), in the order of Octonion_For_Each.
   procedure Octonion_Unit
     (Order  : Integer;
      Index  : Integer;
      Result : out Octonion;
      Err    : out Error);

   --  The nearest Hurwitz quaternion to P. Invalid_Input for a nonfinite
   --  coordinate; No_Value when a coordinate is too large.
   procedure Hurwitz_Nearest
     (P : Float_Point_4; Result : out Hurwitz; Err : out Error);

   procedure Hurwitz_Nearest_Exact
     (P : Ratio_Point_4; Result : out Hurwitz; Err : out Error);

   procedure Octonion_Nearest
     (Order  : Integer;
      P      : Float_Point_8;
      Result : out Octonion;
      Err    : out Error);

   procedure Octonion_Nearest_Exact
     (Order  : Integer;
      P      : Ratio_Point_8;
      Result : out Octonion;
      Err    : out Error);

   --  Q and R with a = q b + r and N(r) <= N(b)/2. Invalid_Input when an
   --  argument is not Hurwitz or B is zero; No_Value on overflow.
   procedure Hurwitz_Div_Rem_Right
     (A, B : Hurwitz; Q, R : out Hurwitz; Err : out Error);

   --  a = b q + r.
   procedure Hurwitz_Div_Rem_Left
     (A, B : Hurwitz; Q, R : out Hurwitz; Err : out Error);

   --  r = a - q b in the order. Invalid_Input for a bad order, an element
   --  outside the order or B zero; No_Value on overflow.
   procedure Octonion_Div_Rem_Right
     (Order : Integer;
      A, B  : Octonion;
      Q, R  : out Octonion;
      Err   : out Error);

   --  r = a - b q in the order.
   procedure Octonion_Div_Rem_Left
     (Order : Integer;
      A, B  : Octonion;
      Q, R  : out Octonion;
      Err   : out Error);

end Ricemath_Algebras.Integral;
