with Ada.Text_IO;                  use Ada.Text_IO;
with Ricemath_Algebras.Errors;     use Ricemath_Algebras.Errors;
with Ricemath_Algebras.Signatures; use Ricemath_Algebras.Signatures;
with Ricemath_Algebras.Division;
with Ricemath_Algebras.Dual;
with Ricemath_Algebras.Exp_Log;
with Ricemath_Algebras.Properties;

procedure Algebras_Example with SPARK_Mode => Off is
   --  The example uses float arithmetic and text output.
   package D is new Ricemath_Algebras.Division (Long_Float);
   package U is new Ricemath_Algebras.Dual (Long_Float);
   package L is new Ricemath_Algebras.Exp_Log (Long_Float);
   O : D.Element (0 .. 3) := [others => 0.0];
   V : L.Element (0 .. 1) := [others => 0.0];
   E : Error;
   N : Long_Float;
   R : constant U.Result := U.Dual_Sqrt ([4.0, 1.0]);
begin
   D.C.Mul (Quaternion, [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], O, E);
   pragma Assert (E.Kind = No_Error);
   Put_Line ("i j has k coefficient" & Integer'Image (Integer (O (3))));
   D.C.Norm (Quaternion, O, N, E);
   pragma Assert (E.Kind = No_Error);
   Put_Line ("norm" & Integer'Image (Integer (N)));
   L.Exp (Complex, [0.0, 0.0], V, E);
   pragma Assert (E.Kind = No_Error);
   Put_Line ("exp(0)" & Integer'Image (Integer (V (0))));
   pragma Assert (R.Err.Kind = No_Error);
   Put_Line
     ("sqrt derivative x 4" & Integer'Image (Integer (R.Item (2) * 4.0)));
   Put_Line
     ("quaternions associative: "
      & Boolean'Image
          (Ricemath_Algebras.Properties.Is_Associative (Quaternion)));
   D.Inverse (Quaternion, [0.0, 0.0, 0.0, 0.0], O, E);
   Put_Line (Display (E));
end Algebras_Example;
