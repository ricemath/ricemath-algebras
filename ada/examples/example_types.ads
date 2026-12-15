with Ricemath_Algebras.Division;
with Ricemath_Algebras.Dual;
with Ricemath_Algebras.Exp_Log;

package Example_Types
  with SPARK_Mode => Off
is
   --  Instances use float arithmetic and error text access values.
   package D is new Ricemath_Algebras.Division (Long_Float);
   package U is new Ricemath_Algebras.Dual (Long_Float);
   package L is new Ricemath_Algebras.Exp_Log (Long_Float);
end Example_Types;
