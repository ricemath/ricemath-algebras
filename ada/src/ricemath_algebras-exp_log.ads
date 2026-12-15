with Ricemath_Algebras.Cd;
with Ricemath_Algebras.Errors;
with Ricemath_Algebras.Signatures;

generic
   type Real is digits <>;
package Ricemath_Algebras.Exp_Log with SPARK_Mode => Off is
   --  The unit does float arithmetic and uses error text access values.
   use Ricemath_Algebras.Errors;
   use Ricemath_Algebras.Signatures;
   package C is new Ricemath_Algebras.Cd (Real);
   subtype Element is C.Element;
   --  All inputs are dimensionless; circular angles are in radians.
   --  Errors: invalid a, then out; nonfinite arithmetic gives No_Value.
   --  exp(r+v)=exp(r)(C+S*v), with scaled q=N(v) and C=S=1 at q=0.
   procedure Exp
     (Sig : Signature; A : Element; O : in out Element; E : out Error);
   --  ln(r+v): log radius plus principal angle times v/|v|.
   --  Also No_Value for zero, negative reals, or outside the positive cone.
   procedure Ln
     (Sig : Signature; A : Element; O : in out Element; E : out Error);
   --  exp(p*ln(a)); same domain even at p=0. Errors: a,p,out, then ln/exp.
   procedure Powf
     (Sig : Signature;
      A   : Element;
      P   : Real;
      O   : in out Element;
      E   : out Error);
   --  sin(r+v)=sin(r)C+cos(r)S*v; common units and errors above.
   procedure Sin
     (Sig : Signature; A : Element; O : in out Element; E : out Error);
   --  cos(r+v)=cos(r)C-sin(r)S*v; common units and errors above.
   procedure Cos
     (Sig : Signature; A : Element; O : in out Element; E : out Error);
   --  sinh(r+v)=sinh(r)C+cosh(r)S*v; common units and errors above.
   procedure Sinh
     (Sig : Signature; A : Element; O : in out Element; E : out Error);
   --  cosh(r+v)=cosh(r)C+sinh(r)S*v; common units and errors above.
   procedure Cosh
     (Sig : Signature; A : Element; O : in out Element; E : out Error);
end Ricemath_Algebras.Exp_Log;
