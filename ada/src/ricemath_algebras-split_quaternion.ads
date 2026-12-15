with Ricemath_Algebras.Errors;

generic
   type Real is digits <>;
package Ricemath_Algebras.Split_Quaternion with
    SPARK_Mode => Off
    --  The unit does float arithmetic and uses error text access values.
is
   use Ricemath_Algebras.Errors;
   type Quad is array (1 .. 4) of Real;
   type Result is record
      Item : Quad := [others => 0.0];
      Err  : Error;
   end record;
   type Int_Quad is array (1 .. 4) of Long_Long_Integer;
   type Int_Result is record
      Item : Int_Quad := [others => 0];
      Err  : Error;
   end record;
   type Kind_Result is record
      Class : Integer range -1 .. 1 := 0;
      Err   : Error;
   end record;
   --  Errors: Invalid_Input names q (or m) for a nonfinite coefficient;
   --  No_Value when a sum, difference or product does not fit.
   --  The matrix [[q0+q3, q1+q2], [q2-q1, q0-q3]] as [a, b, c, d].
   --  Units of q. The integer form is exact; No_Value on i64 overflow.
   function To_Matrix (Q : Quad) return Result;
   function To_Matrix (Q : Int_Quad) return Int_Result;
   --  q from the matrix: [(a+d)/2, (b-c)/2, (b+c)/2, (a-d)/2] with
   --  each sum or difference taken before the product by 0.5.
   --  Units of m; Invalid_Input m for nonfinite input, No_Value on overflow.
   function From_Matrix (M : Quad) return Result;
   --  Sign of e^2 - h^2 - m^2 (the last three coefficients): 1, -1 or 0.
   --  The result is unitless. No_Value on intermediate overflow.
   --  Invalid_Input q for a nonfinite input in the float form.
   function Kind (Q : Int_Quad) return Kind_Result;
   function Kind (Q : Quad) return Kind_Result;
end Ricemath_Algebras.Split_Quaternion;
