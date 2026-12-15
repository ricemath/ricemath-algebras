with Ricemath_Algebras.Errors;

generic
   type Real is digits <>;
package Ricemath_Algebras.Dual with
    SPARK_Mode => Off
    --  The unit does float arithmetic and uses error text access values.
is
   use Ricemath_Algebras.Errors;
   type Pair is array (1 .. 2) of Real;
   type Result is record
      Item : Pair := [others => 0.0];
      Err  : Error;
   end record;
   --  x=[a,b] represents a+b*e, e*e=0, with b the tangent seed.
   --  All functions check finite x first: Invalid_Input x.
   --  Powf then checks finite p: Invalid_Input p.
   --  A strict domain failure gives No_Value with the Rust domain text.
   --  Every nonfinite intermediate or output gives No_Value (Overflow).
   function Dual_Sin (X : Pair) return Result; -- sin(a),b*cos(a); rad
   function Dual_Cos (X : Pair) return Result; -- cos(a),-(b*sin(a)); rad
   function Dual_Tan (X : Pair) return Result; -- t=tan(a): t,b*(1+t*t); rad
   function Dual_Sinh (X : Pair) return Result; -- sinh(a),b*cosh(a); unitless
   function Dual_Cosh (X : Pair) return Result; -- cosh(a),b*sinh(a); unitless
   function Dual_Tanh (X : Pair) return Result;
   --  h=1/cosh(a): tanh(a),b*h*h; unitless
   function Dual_Atan (X : Pair) return Result; -- atan(a),b/(1+a*a); rad
   function Dual_Sqrt (X : Pair) return Result;
   --  s=sqrt(a): s,b/(2*s); a>0; unitless
   function Dual_Powf (X : Pair; P : Real) return Result;
   --  v=a**p: v,b*(p*(v/a)); a>0; unitless
   function Dual_Asin (X : Pair) return Result;
   --  r=sqrt((1-a)*(1+a)): asin(a),b/r; rad
   function Dual_Acos (X : Pair) return Result;
   --  acos(a),-b/r; r as above; rad
   function Dual_Asinh (X : Pair) return Result;
   --  asinh(a),b/hypot(1,a); unitless
   function Dual_Acosh (X : Pair) return Result;
   --  acosh(a),b/sqrt(a*a-1); a>1; unitless
   function Dual_Atanh (X : Pair) return Result;
   --  atanh(a),(b/(1+abs(a)))/(1-abs(a)); unitless
   function Dual_Exp_M1 (X : Pair) return Result;
   --  expm1(a),b*exp(a); unitless
   function Dual_Ln_1p (X : Pair) return Result;
   --  ln1p(a),b/(1+a); a>-1; unitless
end Ricemath_Algebras.Dual;
