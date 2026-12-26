--  Exact products, quotients, the associator and the sedenion quartic and
--  determinant over fractions, as in src/division.rs and src/matrix.rs.
--  Citation: definitions; read: none; locator: missing.

with Ricemath_Algebras.Errors;
with Ricemath_Algebras.Exact;
with Ricemath_Algebras.Signatures;

package Ricemath_Algebras.Exact_Division
  with
    SPARK_Mode => Off
    --  Big_Integers use controlled types.
is
   use Ricemath_Algebras.Errors;
   use Ricemath_Algebras.Signatures;

   type Element is array (Natural range <>) of Exact.Ratio;
   --  Dim (Sig) fractions in basis order; units are the units of a.

   --  (a b) c - a (b c); cubed units. Invalid_Input: a, b, c, out in order;
   --  No_Value on a result outside the i128 range.
   procedure Associator_Exact
     (Sig     : Signature;
      A, B, C : Element;
      O       : in out Element;
      E       : out Error);

   --  a* / N(a); reciprocal units. Invalid_Input: a, out; No_Value for a
   --  zero norm or a result outside the i128 range.
   procedure Inverse_Exact
     (Sig : Signature; A : Element; O : in out Element; E : out Error);

   --  a inverse(b); ratio units. Errors as Inverse_Exact for b.
   procedure Div_Right_Exact
     (Sig : Signature; A, B : Element; O : in out Element; E : out Error);

   --  inverse(b) a; ratio units. Errors as Inverse_Exact for b.
   procedure Div_Left_Exact
     (Sig : Signature; A, B : Element; O : in out Element; E : out Error);

   --  N^2 - 4 (A B - C^2) of the 16 coordinates of a sedenion, the quartic
   --  that is zero exactly for a zero divisor. Invalid_Input v when the
   --  length is not 16; No_Value outside the i128 range.
   procedure Zero_Divisor_Quartic
     (V : Element; Value : out Exact.Ratio; E : out Error);

   --  N^4 D2^2, the determinant of the left multiplication matrix of a
   --  sedenion. Errors as Zero_Divisor_Quartic.
   procedure Left_Determinant
     (V : Element; Value : out Exact.Ratio; E : out Error);

end Ricemath_Algebras.Exact_Division;
