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
   --  Inputs are dimensionless, except sin/cos/tan angles in radians.
   --  Inverse circular values are in radians; all other values are dimensionless.
   --  Domains: sqrt/powf a>0; asin/acos/atanh |a|<1; acosh a>1; ln1p a>-1.
   function Dual_Sin (X : Pair) return Result; -- sin(a),b*cos(a)
   function Dual_Cos (X : Pair) return Result; -- cos(a),-(b*sin(a))
   function Dual_Tan (X : Pair) return Result; -- t=tan(a): t,b*(1+t*t)
   function Dual_Sinh (X : Pair) return Result; -- sinh(a),b*cosh(a)
   function Dual_Cosh (X : Pair) return Result; -- cosh(a),b*sinh(a)
   function Dual_Tanh (X : Pair) return Result; -- h=1/cosh(a): tanh(a),b*h*h
   function Dual_Atan (X : Pair) return Result; -- atan(a),b/(1+a*a)
   function Dual_Sqrt (X : Pair) return Result; -- sqrt(a),b/(2*sqrt(a))
   function Dual_Powf
     (X : Pair; P : Real) return Result; -- a**p,b*(p*(a**p/a))
   function Dual_Asin (X : Pair) return Result; -- asin(a),b/sqrt(1-a*a)
   function Dual_Acos (X : Pair) return Result; -- acos(a),-b/sqrt(1-a*a)
   function Dual_Asinh (X : Pair) return Result; -- asinh(a),b/hypot(1,a)
   function Dual_Acosh (X : Pair) return Result; -- acosh(a),b/sqrt(a*a-1)
   function Dual_Atanh (X : Pair) return Result; -- atanh(a),b/(1-a*a)
   function Dual_Exp_M1 (X : Pair) return Result; -- expm1(a),b*exp(a)
   function Dual_Ln_1p (X : Pair) return Result; -- ln1p(a),b/(1+a)
end Ricemath_Algebras.Dual;
