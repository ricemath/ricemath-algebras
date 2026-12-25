--  Octonion symmetries over Long_Float: the float instance, with the
--  defects, the tolerance triple and the exponential of a derivation.

with Ricemath_Algebras.Octonion_Symmetry;

package Ricemath_Algebras.Octonion_Symmetry_Float
  with
    SPARK_Mode => Off
    --  The instance has the same mode as the generic unit.
is
   function Valid (A : Long_Float) return Boolean
   is (A = A and then abs A <= Long_Float'Last);
   --  False for a NaN or an infinity.

   function From_Natural (K : Natural) return Long_Float
   is (Long_Float (K));

   package Symmetry is new
     Ricemath_Algebras.Octonion_Symmetry
       (Num          => Long_Float,
        Zero         => 0.0,
        One          => 1.0,
        Two          => 2.0,
        Valid        => Valid,
        From_Natural => From_Natural);
end Ricemath_Algebras.Octonion_Symmetry_Float;
