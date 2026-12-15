with Ricemath_Algebras.Errors;

generic
   type Real is digits <>;
package Ricemath_Algebras.Split_Complex with
    SPARK_Mode => Off
    --  The unit does float arithmetic and uses error text access values.
is
   use Ricemath_Algebras.Errors;
   type Pair is array (1 .. 2) of Real;
   type Result is record
      Item : Pair := [others => 0.0];
      Err  : Error;
   end record;
   type Int_Pair is array (1 .. 2) of Long_Long_Integer;
   type Int_Result is record
      Item : Int_Pair := [others => 0];
      Err  : Error;
   end record;
   --  Errors: Invalid_Input names the argument (z, rho, phi or p) for a
   --  nonfinite input; No_Value for a result that does not fit.
   --  z = rho (cosh phi + j sinh phi), z_0 > |z_1|; rho keeps the units
   --  of z; phi has no units. No_Value outside the right sector.
   --  Steps: d = z0-z1, s = z0+z1, rho = sqrt d sqrt s, phi = ln_1p(2 z1/d)/2.
   function Split_Polar (Z : Pair) return Result;
   --  [rho cosh phi, rho sinh phi]; rho >= 0 (Invalid_Input rho, then phi).
   --  The units of rho. No_Value when a hyperbolic function overflows.
   function Split_From_Polar (Rho, Phi : Real) return Result;
   --  [z0+z1, z0-z1], the coefficients of the idempotents (1+j)/2, (1-j)/2.
   --  Units of z. No_Value on overflow. The integer form is exact.
   function To_Null_Basis (Z : Pair) return Result;
   function To_Null_Basis (Z : Int_Pair) return Int_Result;
   --  [(p0+p1)*0.5, (p0-p1)*0.5]; units of p; No_Value if a sum overflows.
   function From_Null_Basis (P : Pair) return Result;
   --  Principal root, z0 >= |z1|: r = sqrt(s)+sqrt(d), [r*0.5, z1/r].
   --  Units: root of z. No_Value outside the closed right sector or on
   --  overflow; Invalid_Input z for a nonfinite coefficient.
   function Split_Sqrt (Z : Pair) return Result;
   --  [sin z0 cos z1, cos z0 sin z1]; angles in radians; no units.
   --  Invalid_Input z for nonfinite input; No_Value on overflow.
   function Split_Sin (Z : Pair) return Result;
   --  [cos z0 cos z1, -(sin z0 sin z1)]; angles in radians; no units.
   --  Invalid_Input z for nonfinite input; No_Value on overflow.
   function Split_Cos (Z : Pair) return Result;
end Ricemath_Algebras.Split_Complex;
