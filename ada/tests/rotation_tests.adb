<<<<<<< HEAD
with Ada.Strings.Fixed;
with AUnit.Assertions;
with Fixture;
with Ricemath_Algebras.Errors;
with Ricemath_Algebras.Rotation;

package body Rotation_Tests is
   use AUnit.Assertions;
   use type Ricemath_Algebras.Errors.Error_Kind;

   --  The gate runs from the repository root.
   Dir : constant String := "tests/fixtures/";

   Orders : constant array (1 .. 12) of String (1 .. 3) :=
     ["xyz",
      "xzy",
      "yxz",
      "yzx",
      "zxy",
      "zyx",
      "xyx",
      "xzx",
      "yxy",
      "yzy",
      "zxz",
      "zyz"];

   --  Numbers of a fixture field, separated by ';'.
   function Nums (Field : String) return Fixture.Field_Vectors.Vector
   is (Fixture.Split (Field, ';'));

   package RL is new Ricemath_Algebras.Rotation (Long_Float);
   package RS is new Ricemath_Algebras.Rotation (Float);
=======
with AUnit.Assertions;                 use AUnit.Assertions;
with Fixture;
with Ricemath_Algebras.Errors;         use Ricemath_Algebras.Errors;
with Ricemath_Algebras.Real_Types;
with Ricemath_Algebras.Octonion_Table; use Ricemath_Algebras.Octonion_Table;
with Ricemath_Algebras.Rotation;

package body Rotation_Tests is
   package R32 is new Ricemath_Algebras.Rotation (Float);
   package R64 is new Ricemath_Algebras.Rotation (Long_Float);
>>>>>>> f4f11db8891ac6f8aee195dff8323d647877886d

   generic
      type Real is digits <>;
      with package R is new Ricemath_Algebras.Rotation (Real);
      File : String;
<<<<<<< HEAD
   procedure Replay_File (T : in out AUnit.Test_Cases.Test_Case'Class);

   procedure Replay_File (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Table : constant Fixture.Table := Fixture.Read (Dir & File);
      C_Fn  : constant Natural := Fixture.Col (Table, "function");
      C_Arg : constant Natural := Fixture.Col (Table, "args");
      C_O   : constant Natural := Fixture.Col (Table, "o");
      C_X   : constant Natural := Fixture.Col (Table, "x");
      C_Sc  : constant Natural := Fixture.Col (Table, "scale");
      C_K   : constant Natural := Fixture.Col (Table, "k");
      Seen  : Natural := 0;

      function Vec (Text : String) return R.Vec3;
      function Quad (Text : String) return R.Quad;
      procedure Check
        (Name : String; Got : R.Quad; Row : Fixture.Field_Vectors.Vector);

      function Vec (Text : String) return R.Vec3 is
         V : constant Fixture.Field_Vectors.Vector := Nums (Text);
      begin
         return
           [Real (Fixture.Parse_Float (V (1))),
            Real (Fixture.Parse_Float (V (2))),
            Real (Fixture.Parse_Float (V (3)))];
      end Vec;

      function Quad (Text : String) return R.Quad is
         V : constant Fixture.Field_Vectors.Vector := Nums (Text);
      begin
         return
           [Real (Fixture.Parse_Float (V (1))),
            Real (Fixture.Parse_Float (V (2))),
            Real (Fixture.Parse_Float (V (3))),
            Real (Fixture.Parse_Float (V (4)))];
      end Quad;

      --  The bound of the Rust test: k * epsilon * scale; either sign.
      procedure Check
        (Name : String; Got : R.Quad; Row : Fixture.Field_Vectors.Vector)
      is
         Eps : constant Long_Float := Long_Float (Real'Epsilon);
         K   : constant Long_Float := Fixture.Parse_Float (Row (C_K));
         Sc  : constant Fixture.Field_Vectors.Vector := Nums (Row (C_Sc));
      begin
         for Col in C_O .. C_X loop
            declare
               Want : constant Fixture.Field_Vectors.Vector :=
                 Nums (Row (Col));
               Dot  : Long_Float := 0.0;
               Sign : Long_Float := 1.0;
            begin
               for I in 1 .. 4 loop
                  Dot :=
                    Dot
                    + Long_Float (Got (I)) * Fixture.Parse_Float (Want (I));
               end loop;
               if Dot < 0.0 then
                  Sign := -1.0;
               end if;
               for I in 1 .. 4 loop
                  Assert
                    (abs (Long_Float (Got (I))
                          * Sign
                          - Fixture.Parse_Float (Want (I)))
                     <= K * Eps * Fixture.Parse_Float (Sc (I)),
                     Name & ": component" & Integer'Image (I));
               end loop;
            end;
         end loop;
      end Check;
   begin
      for Row of Table.Rows loop
         declare
            Name : constant String := Row (C_Fn);
            Args : constant Fixture.Field_Vectors.Vector :=
              Fixture.Split (Row (C_Arg), '|');
            Res  : R.Quad_Result;
         begin
            if Name = "from_rotation_vector" then
               Res := R.From_Rotation_Vector (Vec (Args (1)));
            elsif Name = "mean_rotation" then
               declare
                  W : constant Fixture.Field_Vectors.Vector := Nums (Args (3));
               begin
                  Res :=
                    R.Mean_Rotation
                      ([Quad (Args (1)), Quad (Args (2))],
                       [Real (Fixture.Parse_Float (W (1))),
                        Real (Fixture.Parse_Float (W (2)))]);
               end;
            elsif Ada.Strings.Fixed.Index (Name, "from_euler_") = 1 then
               declare
                  Suffix : constant String :=
                    Name (Name'Last - 2 .. Name'Last);
               begin
                  for I in Orders'Range loop
                     if Orders (I) = Suffix then
                        Res :=
                          R.From_Euler
                            (Vec (Args (1)), R.Euler_Order'Val (I - 1));
                     end if;
                  end loop;
               end;
            else
               goto Next;
            end if;
            Assert
              (Res.Err.Kind = Ricemath_Algebras.Errors.No_Error,
               Name & ": error");
            Check (Name, Res.Item, Row);
            Seen := Seen + 1;
         end;
         <<Next>>
      end loop;
      Assert (Seen = 29, File & ": replayed rows" & Natural'Image (Seen));
   end Replay_File;

   procedure Replay_Long is new Replay_File (Long_Float, RL, "rotation.tsv");
   procedure Replay_Short is new Replay_File (Float, RS, "rotation_f32.tsv");

   generic
      type Real is digits <>;
      with package R is new Ricemath_Algebras.Rotation (Real);
   procedure Round_Trips (T : in out AUnit.Test_Cases.Test_Case'Class);

   procedure Round_Trips (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Tol : constant Real := 2048.0 * Real'Epsilon;
      Q   : constant R.Quad := [0.5, 0.5, 0.5, 0.5];
      function Close (A, B : R.Quad) return Boolean;
      function Close (A, B : R.Quad) return Boolean is
         Plus, Minus : Real := 0.0;
      begin
         for I in 1 .. 4 loop
            Plus := Real'Max (Plus, abs (A (I) - B (I)));
            Minus := Real'Max (Minus, abs (A (I) + B (I)));
         end loop;
         return Real'Min (Plus, Minus) <= Tol;
      end Close;
   begin
      declare
         M   : constant R.Mat9 :=
           [0.0, 0.0, 1.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0];
         Res : constant R.Quad_Result := R.Rotation_From_Matrix (M);
      begin
         Assert
           (Res.Err.Kind = Ricemath_Algebras.Errors.No_Error, "matrix ok");
         Assert (Close (Res.Item, Q), "matrix of a third turn");
      end;
      declare
         AA   : constant R.Axis_Angle_Result := R.To_Axis_Angle (Q);
         RV   : constant R.Vec3_Result := R.To_Rotation_Vector (Q);
         Back : constant R.Quad_Result := R.From_Rotation_Vector (RV.Item);
      begin
         Assert (AA.Err.Kind = Ricemath_Algebras.Errors.No_Error, "axis ok");
         Assert (abs (AA.Angle - 2.0943951) < 1.0e-5, "angle of a third turn");
         Assert (Close (Back.Item, Q), "rotation vector round trip");
      end;
      for O in R.Euler_Order loop
         declare
            Angles : constant R.Vec3 := [0.3, 0.7, -1.2];
            Qe     : constant R.Quad_Result := R.From_Euler (Angles, O);
            Eu     : constant R.Euler_Result := R.To_Euler (Qe.Item, O);
            Qb     : constant R.Quad_Result := R.From_Euler (Eu.Angles, O);
         begin
            Assert (not Eu.Locked, "no lock");
            Assert (Close (Qe.Item, Qb.Item), "euler round trip");
         end;
      end loop;
   end Round_Trips;

   procedure Round_Trips_Long is new Round_Trips (Long_Float, RL);
   procedure Round_Trips_Short is new Round_Trips (Float, RS);

   procedure Check_Invalid (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Check_Invalid (T : in out AUnit.Test_Cases.Test_Case'Class) is
      package R renames RL;
      pragma Unreferenced (T);
      Zero : constant R.Quad := [others => 0.0];
      Skew : constant R.Mat9 := [2.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
      Inf  : constant Long_Float := Fixture.Parse_Float ("inf");
   begin
      Assert
        (R.Rotation_From_Matrix (Skew).Err.Kind
         = Ricemath_Algebras.Errors.Invalid_Input,
         "improper matrix");
      Assert
        (R.To_Axis_Angle (Zero).Err.Kind
         = Ricemath_Algebras.Errors.Invalid_Input,
         "zero quaternion");
      Assert
        (R.To_Rotation_Vector (Zero).Err.Kind
         = Ricemath_Algebras.Errors.Invalid_Input,
         "zero quaternion, vector");
      Assert
        (R.To_Euler (Zero, R.XYZ).Err.Kind
         = Ricemath_Algebras.Errors.Invalid_Input,
         "zero quaternion, euler");
      Assert
        (R.From_Rotation_Vector ([Inf, 0.0, 0.0]).Err.Kind
         = Ricemath_Algebras.Errors.Invalid_Input,
         "infinite vector");
      Assert
        (R.From_Euler ([0.0, Inf, 0.0], R.ZYX).Err.Kind
         = Ricemath_Algebras.Errors.Invalid_Input,
         "infinite angle");
      Assert
        (R.Mean_Rotation ([[1.0, 0.0, 0.0, 0.0]], [-1.0]).Err.Kind
         = Ricemath_Algebras.Errors.Invalid_Input,
         "negative weight");
      Assert
        (R.Mean_Rotation ([[1.0, 0.0, 0.0, 0.0]], [1.0, 2.0]).Err.Kind
         = Ricemath_Algebras.Errors.Invalid_Input,
         "weight count");
   end Check_Invalid;
=======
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
>>>>>>> f4f11db8891ac6f8aee195dff8323d647877886d

   overriding
   procedure Register_Tests (T : in out Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
<<<<<<< HEAD
      Register_Routine (T, Replay_Long'Access, "rotation replay, Long_Float");
      Register_Routine (T, Replay_Short'Access, "rotation replay, Float");
      Register_Routine
        (T, Round_Trips_Long'Access, "rotation round trips, Long_Float");
      Register_Routine
        (T, Round_Trips_Short'Access, "rotation round trips, Float");
      Register_Routine (T, Check_Invalid'Access, "rotation invalid input");
   end Register_Tests;

   overriding
   function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Rotation");
   end Name;
=======
      Register_Routine (T, Check32'Access, "rotation f32 fixtures");
      Register_Routine (T, Check64'Access, "rotation f64 fixtures");
      Register_Routine (T, Check_Shapes'Access, "rotation shapes and errors");
      Register_Routine (T, Check_Table'Access, "octonion table product");
   end Register_Tests;
   overriding
   function Name (T : Test_Case) return AUnit.Message_String
   is (AUnit.Format ("Rotation"));
>>>>>>> f4f11db8891ac6f8aee195dff8323d647877886d
end Rotation_Tests;
