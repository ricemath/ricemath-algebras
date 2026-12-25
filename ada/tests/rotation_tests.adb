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

   generic
      type Real is digits <>;
      with package R is new Ricemath_Algebras.Rotation (Real);
      File : String;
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
      Assert (Seen = 31, File & ": replayed rows" & Natural'Image (Seen));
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
      Q   : constant R.Quad := [0.5, -0.5, 0.5, 0.5];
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

   overriding
   procedure Register_Tests (T : in out Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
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
end Rotation_Tests;
