--  Root package of the Ricemath algebras library.
package Ricemath_Algebras
  with SPARK_Mode => On, Pure
is

   Version : constant String := "0.1.1";
   --  Equals the version in Cargo.toml.

   Max_Levels : constant := 6;
   --  The largest number of doublings.

   Max_Dim : constant := 2 ** Max_Levels;
   --  The largest dimension.

end Ricemath_Algebras;
