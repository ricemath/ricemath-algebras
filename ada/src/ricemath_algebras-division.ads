with Ricemath_Algebras.Cd;
with Ricemath_Algebras.Errors;
with Ricemath_Algebras.Signatures;

generic
   type Real is digits <>;
package Ricemath_Algebras.Division with
    SPARK_Mode => Off
    --  The unit does float arithmetic and uses access values.
is
   use Ricemath_Algebras.Errors;
   use Ricemath_Algebras.Signatures;
   package C is new Ricemath_Algebras.Cd (Real);
   subtype Element is C.Element;
   --  a*/N(a), with power-of-two scaling; reciprocal coefficient units.
   --  Invalid_Input: a,out in order. No_Value: zero element/norm, overflow.
   procedure Inverse
     (Sig : Signature; A : Element; Item : in out Element; Err : out Error);
   --  a inverse(b); ratio units. Invalid_Input: a,b,out in order.
   --  No_Value: failed inverse or nonfinite product or sum.
   procedure Div_Right
     (Sig : Signature; A, B : Element; Item : in out Element; Err : out Error);
   --  inverse(b) a; ratio units. Invalid_Input: a,b,out in order.
   --  No_Value: failed inverse or nonfinite product or sum.
   procedure Div_Left
     (Sig : Signature; A, B : Element; Item : in out Element; Err : out Error);
   --  a b - b a; squared coefficient units. Invalid_Input: a,b,out.
   --  No_Value: nonfinite product, sum or difference.
   procedure Commutator
     (Sig : Signature; A, B : Element; Item : in out Element; Err : out Error);
   --  (a b) c - a (b c); cubed coefficient units.
   --  Invalid_Input: a,b,c,out. No_Value: nonfinite arithmetic.
   procedure Associator
     (Sig     : Signature;
      A, B, C : Element;
      Item    : in out Element;
      Err     : out Error);
   --  z (x (z y)) - ((z x) z) y; fourth-power coefficient units.
   --  Invalid_Input: x,y,z,out. No_Value: nonfinite arithmetic.
   procedure Moufang_Left
     (Sig     : Signature;
      X, Y, Z : Element;
      Item    : in out Element;
      Err     : out Error);
   --  x (z (y z)) - ((x z) y) z; fourth-power coefficient units.
   --  Invalid_Input: x,y,z,out. No_Value: nonfinite arithmetic.
   procedure Moufang_Right
     (Sig     : Signature;
      X, Y, Z : Element;
      Item    : in out Element;
      Err     : out Error);
   --  (z x) (y z) - (z (x y)) z; fourth-power coefficient units.
   --  Invalid_Input: x,y,z,out. No_Value: nonfinite arithmetic.
   procedure Moufang_Middle
     (Sig     : Signature;
      X, Y, Z : Element;
      Item    : in out Element;
      Err     : out Error);
end Ricemath_Algebras.Division;
