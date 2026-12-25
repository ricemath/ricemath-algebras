with AUnit.Assertions;                 use AUnit.Assertions;
with Fixture;
with Ricemath_Algebras.Errors;         use Ricemath_Algebras.Errors;
with Ricemath_Algebras.Real_Types;
with Ricemath_Algebras.Octonion_Table; use Ricemath_Algebras.Octonion_Table;
with Ricemath_Algebras.Rotation;

package body Rotation_Tests is
   package R32 is new Ricemath_Algebras.Rotation (Float);
   package R64 is new Ricemath_Algebras.Rotation (Long_Float);

   generic
      type Real is digits <>;
      with package R is new Ricemath_Algebras.Rotation (Real);
      File : String;
   procedure Check_All (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Check_All (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      package F is new Ricemath_Algebras.Real_Types (Real);
      type Real_Array is array (Positive range <>) of Real;
      Table : constant Fixture.Table :=
        Fixture.Read ("tests/fixtures/" & File);
      Seen  : array (1 .. 3) of Natural := [others => 0];

      function Numbers (Text : String) return Real_Array;
      function Numbers (Text : String) return Real_Array is
         Parts  : constant Fixture.Field_Vectors.Vector :=
           Fixture.Split (Text, ';');
         Result : Real_Array (1 .. Natural (Parts.Length));
      begin
         for I in Result'Range loop
            Result (I) := Real (Fixture.Parse_Float (Parts (I)));
         end loop;
         return Result;
      end Numbers;

      procedure Compare
        (Got, Want, Scale : Real_Array; K : Real; What : String; Sign : Real);
      procedure Compare
        (Got, Want, Scale : Real_Array; K : Real; What : String; Sign : Real)
      is
      begin
         Assert (Got'Length = Want'Length, What & ": length");
         for I in Got'Range loop
            Assert
              (F.Abs_Value (Sign * Got (I) - Want (I))
               <= K
                  * F.Epsilon
                  * Scale (Scale'First + (I - 1) mod Scale'Length),
               What & ": value" & Integer'Image (I));
         end loop;
      end Compare;
   begin
      --  Given the rows of rotation.tsv, when replayed, then each value is
      --  within the bound of the row (a quaternion may differ in sign).
      for Row of Table.Rows loop
         declare
            Name  : constant String := Row (Fixture.Col (Table, "function"));
            Args  : constant Fixture.Field_Vectors.Vector :=
              Fixture.Split (Row (Fixture.Col (Table, "args")), '|');
            Want  : constant Real_Array :=
              Numbers (Row (Fixture.Col (Table, "o")));
            Scale : constant Real_Array :=
              Numbers (Row (Fixture.Col (Table, "scale")));
            K     : constant Real :=
              Real (Fixture.Parse_Float (Row (Fixture.Col (Table, "k"))));
         begin
            if Name = "rotation_to_matrix" then
               declare
                  Q : constant Real_Array := Numbers (Args (1));
                  Y : constant R.Mat_Result :=
                    R.Rotation_To_Matrix (R.Quat (Q));
               begin
                  Assert (Y.Err.Kind = No_Error, Name & ": error");
                  Compare (Real_Array (Y.Item), Want, Scale, K, Name, 1.0);
                  Seen (1) := Seen (1) + 1;
               end;
            elsif Name = "rotate" then
               declare
                  Q : constant Real_Array := Numbers (Args (1));
                  V : constant Real_Array := Numbers (Args (2));
                  Y : constant R.Vec_Result :=
                    R.Rotate (R.Quat (Q), R.Vec3 (V));
               begin
                  Assert (Y.Err.Kind = No_Error, Name & ": error");
                  Compare (Real_Array (Y.Item), Want, Scale, K, Name, 1.0);
                  Seen (2) := Seen (2) + 1;
               end;
            elsif Name = "from_axis_angle" then
               declare
                  Axis  : constant Real_Array := Numbers (Args (1));
                  Angle : constant Real_Array := Numbers (Args (2));
                  Y     : constant R.Quat_Result :=
                    R.From_Axis_Angle (R.Vec3 (Axis), Angle (1));
               begin
                  Assert (Y.Err.Kind = No_Error, Name & ": error");
                  Compare (Real_Array (Y.Item), Want, Scale, K, Name, 1.0);
                  Seen (3) := Seen (3) + 1;
               end;
            end if;
         end;
      end loop;
      Assert (Seen = [1, 1, 16], "row counts of " & File);
   end Check_All;

   procedure Check32 is new Check_All (Float, R32, "rotation_f32.tsv");
   procedure Check64 is new Check_All (Long_Float, R64, "rotation.tsv");

   procedure Check_Shapes (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Check_Shapes (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      use R64;
      Huge     : constant Long_Float := Fixture.Parse_Float ("inf");
      Identity : constant Quat := [1.0, 0.0, 0.0, 0.0];
      Turn     : constant Quat_Result :=
        From_Axis_Angle ([0.0, 0.0, 1.0], 0.8);
      Half     : constant Quat_Result := Slerp (Identity, Turn.Item, 0.5);
      Angle    : constant Angle_Result := Angle_Between (Identity, Half.Item);
   begin
      --  Given a half step on an arc, when the angle is read, then it is 0.4.
      Assert (Angle.Err.Kind = No_Error, "angle error");
      Assert (abs (Angle.Item - 0.4) <= 1.0e-15, "slerp half angle");
      Assert
        (abs (Angle_Between (Identity, [0.0, 1.0, 0.0, 0.0]).Item
              - 3.14159265358979323846)
         <= 1.0e-15,
         "half turn");
      --  Given invalid input, when a function is called, then Invalid_Input
      --  names the argument.
      Assert
        (Rotation_To_Matrix ([0.0, 0.0, 0.0, 0.0]).Err.Kind = Invalid_Input,
         "q");
      Assert
        (Rotate (Identity, [0.0, Huge, 0.0]).Err.Kind = Invalid_Input, "v");
      Assert
        (From_Axis_Angle ([0.0, 0.0, 0.0], 1.0).Err.Kind = Invalid_Input,
         "axis");
      Assert
        (Angle_Between ([0.0, 0.0, 0.0, 0.0], Identity).Err.Kind
         = Invalid_Input,
         "a");
      Assert (Slerp (Identity, Identity, 1.5).Err.Kind = Invalid_Input, "t");
      --  Given a quarter turn about z, when composed with the identity and
      --  inverted, then the covariance follows Ca + Ra Cb Ra^T and R^T C R.
      declare
         Zero_Cov : constant Mat3 := [others => 0.0];
         Cov      : constant Mat3 :=
           [2.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.5];
         Quarter  : constant Quat_Result :=
           From_Axis_Angle ([0.0, 0.0, 1.0], 1.57079632679489661923);
         Comp     : constant Quat_Cov_Result :=
           Compose_U (Quarter.Item, Zero_Cov, Identity, Cov);
         Inv      : constant Quat_Cov_Result :=
           Inverse_Rotation_U (Quarter.Item, Cov);
         Want     : constant Mat3 :=
           [1.0, 0.0, 0.0, 0.0, 2.0, 0.0, 0.0, 0.0, 0.5];
      begin
         Assert
           (Comp.Err.Kind = No_Error and Inv.Err.Kind = No_Error, "u err");
         for I in Want'Range loop
            Assert (abs (Comp.Cov (I) - Want (I)) <= 1.0e-12, "compose cov");
            Assert (abs (Inv.Cov (I) - Want (I)) <= 1.0e-12, "inverse cov");
         end loop;
         Assert
           (abs (Comp.Item (1) - Quarter.Item (1)) <= 1.0e-12, "compose q");
         Assert
           (abs (Inv.Item (4) + Quarter.Item (4)) <= 1.0e-12, "inverse q");
      end;
      Assert
        (Compose_U
           ([0.0, 0.0, 0.0, 0.0], [others => 0.0], Identity, [others => 0.0])
           .Err
           .Kind
         = Invalid_Input,
         "u a");
      Assert
        (Compose_U
           (Identity,
            [1.0, 5.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0],
            Identity,
            [others => 0.0])
           .Err
           .Kind
         = Invalid_Input,
         "u ca");
      Assert
        (Inverse_Rotation_U
           (Identity, [-1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0])
           .Err
           .Kind
         = Invalid_Input,
         "u cq");
   end Check_Shapes;

   procedure Check_Table (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Check_Table (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      --  Given the cycling table, when e1 e2 and e2 e1 are read, then they
      --  are +e4 and -e4.
      Assert
        (Table_Product (Cycling, 1, 2).Sign = 1
         and then Table_Product (Cycling, 1, 2).Index = 4
         and then Table_Product (Cycling, 2, 1).Sign = -1,
         "cycling");
      --  Given the doubling table, when e1 e2 is read, then it is +e3.
      Assert
        (Table_Product (Doubling, 1, 2).Sign = 1
         and then Table_Product (Doubling, 1, 2).Index = 3,
         "doubling");
      --  Given two different nonzero units of either table, then the
      --  products anticommute and square to -1.
      for Table in Table_Kind loop
         for I in 1 .. 7 loop
            Assert (Table_Product (Table, I, I).Sign = -1, "square");
            for J in 1 .. 7 loop
               if I /= J then
                  declare
                     Fwd : constant Product_Result :=
                       Table_Product (Table, I, J);
                     Rev : constant Product_Result :=
                       Table_Product (Table => Table, I => J, J => I);
                  begin
                     Assert
                       (Fwd.Err.Kind = No_Error
                        and then Fwd.Sign = -Rev.Sign
                        and then Fwd.Index = Rev.Index,
                        "anticommute");
                  end;
               end if;
            end loop;
         end loop;
      end loop;
      --  Given an index above 7, when called, then Invalid_Input.
      Assert (Table_Product (Cycling, 8, 1).Err.Kind = Invalid_Input, "i");
      Assert (Table_Product (Doubling, 1, 8).Err.Kind = Invalid_Input, "j");
   end Check_Table;

   overriding
   procedure Register_Tests (T : in out Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Check32'Access, "rotation f32 fixtures");
      Register_Routine (T, Check64'Access, "rotation f64 fixtures");
      Register_Routine (T, Check_Shapes'Access, "rotation shapes and errors");
      Register_Routine (T, Check_Table'Access, "octonion table product");
   end Register_Tests;
   overriding
   function Name (T : Test_Case) return AUnit.Message_String
   is (AUnit.Format ("Rotation"));
end Rotation_Tests;
