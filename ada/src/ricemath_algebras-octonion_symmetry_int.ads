--  Octonion symmetries over 64-bit integers: exact, and an overflow is a
--  No_Value error.

with Ricemath_Algebras.Octonion_Symmetry;

package Ricemath_Algebras.Octonion_Symmetry_Int
  with
    SPARK_Mode => Off
    --  The instance has the same mode as the generic unit.
is
   subtype Int is Long_Long_Integer;

   function Valid (A : Int) return Boolean
   is (A'Valid);
   --  Every integer is a valid coefficient.

   function From_Natural (K : Natural) return Int
   is (Int (K));

   package Symmetry is new
     Ricemath_Algebras.Octonion_Symmetry
       (Num          => Int,
        Zero         => 0,
        One          => 1,
        Two          => 2,
        Valid        => Valid,
        From_Natural => From_Natural);
end Ricemath_Algebras.Octonion_Symmetry_Int;
