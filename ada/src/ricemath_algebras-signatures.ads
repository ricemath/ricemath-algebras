--  The gammas of a Cayley-Dickson algebra, as in src/signature.rs.

package Ricemath_Algebras.Signatures
  with SPARK_Mode => On
is

   subtype Gamma is Integer range -1 .. 1;
   subtype Level_Count is Natural range 0 .. Max_Levels;
   type Gamma_Array is array (1 .. Max_Levels) of Gamma;

   type Signature is record
      Gammas : Gamma_Array;
      Levels : Level_Count;
   end record;

   function Dim (S : Signature) return Positive
   is (2**S.Levels);

   Real             : constant Signature := ([0, 0, 0, 0, 0, 0], 0);
   Complex          : constant Signature := ([-1, 0, 0, 0, 0, 0], 1);
   Quaternion       : constant Signature := ([-1, -1, 0, 0, 0, 0], 2);
   Octonion         : constant Signature := ([-1, -1, -1, 0, 0, 0], 3);
   Sedenion         : constant Signature := ([-1, -1, -1, -1, 0, 0], 4);
   Split_Complex    : constant Signature := ([1, 0, 0, 0, 0, 0], 1);
   Dual             : constant Signature := ([0, 0, 0, 0, 0, 0], 1);
   Split_Quaternion : constant Signature := ([-1, 1, 0, 0, 0, 0], 2);
   Split_Octonion   : constant Signature := ([-1, -1, 1, 0, 0, 0], 3);

end Ricemath_Algebras.Signatures;
