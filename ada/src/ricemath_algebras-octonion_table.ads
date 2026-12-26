with Ricemath_Algebras.Errors;

package Ricemath_Algebras.Octonion_Table
  with
    SPARK_Mode => Off
    --  The unit uses error text access values.
is
   use Ricemath_Algebras.Errors;
   type Table_Kind is (Doubling, Cycling);
   type Product_Result is record
      Sign  : Integer := 0;
      Index : Natural := 0;
      Err   : Error;
   end record;
   --  The product e_I e_J of a table as Sign * e_Index; I and J are 0 .. 7.
   --  Doubling is the table of the crate (index xor), Cycling has the triples
   --  (i, i+1, i+3) modulo 7. Invalid_Input names i or j when above 7.
   function Table_Product
     (Table : Table_Kind; I, J : Natural) return Product_Result;
end Ricemath_Algebras.Octonion_Table;
