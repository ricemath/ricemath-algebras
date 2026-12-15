with Ada.Strings.Fixed;
with Ada.Strings.Unbounded;
with AUnit.Assertions;
with Fixture;
with Replay;
with Ricemath_Algebras.Errors;     use Ricemath_Algebras.Errors;
with Ricemath_Algebras.Signatures; use Ricemath_Algebras.Signatures;
with Ricemath_Algebras.Cd;

package body Cd_Tests is

   use AUnit.Assertions;

   package Cd_Long is new Ricemath_Algebras.Cd (Long_Float);
   package Cd_Short is new Ricemath_Algebras.Cd (Float);
   package L renames Cd_Long;
   use type L.Element;
   package Replay_Long is new Replay (Long_Float);
   package Replay_Short is new Replay (Float);

   Dir : constant String := "tests/fixtures/";

   function Parse_Sig (Text : String) return Signature;
   function Matches (Want : String; E : Error) return Boolean;

   function Parse_Sig (Text : String) return Signature is
      Result : Signature := ([others => 0], 0);
   begin
      if Text = "-" then
         return Result;
      end if;
      declare
         Colon : constant Natural := Ada.Strings.Fixed.Index (Text, ":");
         Parts : constant Fixture.Field_Vectors.Vector :=
           Fixture.Split (Text (Colon + 1 .. Text'Last), ',');
      begin
         for P of Parts loop
            if P /= "" then
               Result.Levels := Result.Levels + 1;
               Result.Gammas (Result.Levels) := Integer'Value (P);
            end if;
         end loop;
      end;
      return Result;
   end Parse_Sig;

   function Matches (Want : String; E : Error) return Boolean is
      Prefix : constant String := "InvalidInput:";
   begin
      if Want = "-" then
         return E.Kind = No_Error;
      elsif Want'Length > Prefix'Length
        and then Want (Want'First .. Want'First + Prefix'Length - 1) = Prefix
      then
         return
           E.Kind = Invalid_Input
           and then E.Name.all
                    = Want (Want'First + Prefix'Length .. Want'Last);
      else
         return E.Kind = No_Value;
      end if;
   end Matches;

   --  Replays the rows of one function of a float fixture file.
   generic
      type Real is digits <>;
      with package C is new Ricemath_Algebras.Cd (Real);
      with package R is new Replay (Real);
   procedure Replay_Float (File : String; Func : String);

   procedure Replay_Float (File : String; Func : String) is
      Table : constant Fixture.Table := Fixture.Read (Dir & File);
      Rows  : Natural := 0;
      Bad   : Ada.Strings.Unbounded.Unbounded_String;

      function To_Element (S : String) return C.Element;
      function Check_Values
        (Row   : Fixture.Field_Vectors.Vector;
         Out_V : C.Element;
         Count : Natural) return Boolean;

      function To_Element (S : String) return C.Element is
         V : constant Fixture.Field_Vectors.Vector := Fixture.Split (S, ';');
         E : C.Element (0 .. Natural (V.Length) - 1);
      begin
         for I in E'Range loop
            declare
               L : constant Long_Float := Fixture.Parse_Float (V (I + 1));
            begin
               E (I) :=
                 (if L > Long_Float (Real'Last)
                  then Real'Last * 2.0
                  elsif L < -Long_Float (Real'Last)
                  then -Real'Last * 2.0
                  else Real (L));
            end;
         end loop;
         return E;
      end To_Element;

      function Check_Values
        (Row   : Fixture.Field_Vectors.Vector;
         Out_V : C.Element;
         Count : Natural) return Boolean
      is
         function F (N : String) return String
         is (Row (Fixture.Col (Table, N)));
         O  : constant Fixture.Field_Vectors.Vector :=
           Fixture.Split (F ("o"), ';');
         Sc : constant Fixture.Field_Vectors.Vector :=
           Fixture.Split (F ("scale"), ';');
         X  : constant Fixture.Field_Vectors.Vector :=
           Fixture.Split (F ("x"), ';');
         K  : constant Long_Float := Fixture.Parse_Float (F ("k"));
         Ok : Boolean := True;
      begin
         for I in 0 .. Count - 1 loop
            declare
               Ov : constant Long_Float := Fixture.Parse_Float (O (I + 1));
               Sv : constant Long_Float :=
                 Fixture.Parse_Float
                   (Sc (if I < Natural (Sc.Length) then I + 1 else 1));
            begin
               if not R.Accepts (Out_V (I), Ov, K, Sv) then
                  Ok := False;
               end if;
               if F ("x") /= "-" then
                  declare
                     Xv : constant Long_Float :=
                       Fixture.Parse_Float (X (I + 1));
                  begin
                     if not R.Within
                              (abs (Long_Float (Out_V (I)) - Xv),
                               R.Bound_Of (K, Sv) + abs (Xv - Ov))
                     then
                        Ok := False;
                     end if;
                  end;
               end if;
            end;
         end loop;
         return Ok;
      end Check_Values;
   begin
      for Row of Table.Rows loop
         if Row (Fixture.Col (Table, "function")) = Func then
            Rows := Rows + 1;
            declare
               function F (N : String) return String
               is (Row (Fixture.Col (Table, N)));
               Sig   : constant Signature := Parse_Sig (F ("sig"));
               Args  : constant Fixture.Field_Vectors.Vector :=
                 Fixture.Split (F ("args"), '|');
               Want  : constant String := F ("error");
               Err   : Error;
               Out_V : C.Element (0 .. 63) := [others => 0.0];
               Count : Natural := Dim (Sig);
               Ok    : Boolean;
            begin
               if Func = "mul" then
                  C.Mul
                    (Sig,
                     To_Element (Args (1)),
                     To_Element (Args (2)),
                     Out_V,
                     Err);
               elsif Func = "conj" then
                  C.Conj (Sig, To_Element (Args (1)), Out_V, Err);
               else
                  C.Norm (Sig, To_Element (Args (1)), Out_V (0), Err);
                  Count := 1;
               end if;
               Ok := Matches (Want, Err);
               if Ok and then Want = "-" then
                  Ok := Check_Values (Row, Out_V, Count);
               end if;
               if not Ok then
                  Ada.Strings.Unbounded.Append (Bad, " " & F ("case"));
               end if;
            end;
         end if;
      end loop;
      Assert (Rows > 0, File & " " & Func & ": no rows");
      Assert
        (Ada.Strings.Unbounded.Length (Bad) = 0,
         File
         & " "
         & Func
         & " failed:"
         & Ada.Strings.Unbounded.To_String (Bad));
   end Replay_Float;

   procedure Replay_Long_Float is new
     Replay_Float (Long_Float, Cd_Long, Replay_Long);
   procedure Replay_Short_Float is new
     Replay_Float (Float, Cd_Short, Replay_Short);

   procedure Test_Replay_F64 (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      --  Given the f64 fixture rows, when replayed, then every row passes.
      Replay_Long_Float ("values.tsv", "mul");
      Replay_Long_Float ("values.tsv", "conj");
      Replay_Long_Float ("values.tsv", "norm");
   end Test_Replay_F64;

   procedure Test_Replay_F32 (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Replay_Short_Float ("values_f32.tsv", "mul");
      Replay_Short_Float ("values_f32.tsv", "conj");
      Replay_Short_Float ("values_f32.tsv", "norm");
   end Test_Replay_F32;

   procedure Test_Replay_Basis (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Table : constant Fixture.Table := Fixture.Read (Dir & "exact.tsv");
      Rows  : Natural := 0;
   begin
      for Row of Table.Rows loop
         if Row (Fixture.Col (Table, "function")) = "basis_product" then
            Rows := Rows + 1;
            declare
               function F (N : String) return String
               is (Row (Fixture.Col (Table, N)));
               Sig  : constant Signature := Parse_Sig (F ("sig"));
               Args : constant Fixture.Field_Vectors.Vector :=
                 Fixture.Split (F ("args"), '|');
               Want : constant String := F ("error");
               S    : Integer;
               K    : Natural;
               Err  : Error;
            begin
               Cd_Long.Basis_Product
                 (Sig,
                  Integer'Value (Args (1)),
                  Integer'Value (Args (2)),
                  S,
                  K,
                  Err);
               Assert (Matches (Want, Err), "basis_product error kind");
               if Want = "-" then
                  declare
                     O : constant Fixture.Field_Vectors.Vector :=
                       Fixture.Split (F ("o"), ';');
                  begin
                     Assert (S = Integer'Value (O (1)), "sign");
                     Assert (K = Natural'Value (O (2)), "index");
                  end;
               end if;
            end;
         end if;
      end loop;
      Assert (Rows > 0, "no basis_product rows");
   end Test_Replay_Basis;

   --  Ports of the unit tests of src/cd.rs.

   procedure Test_Quaternion_Units
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      S   : Integer;
      K   : Natural;
      Err : Error;

      procedure Check (I, J, Want_S, Want_K : Integer);

      procedure Check (I, J, Want_S, Want_K : Integer) is
      begin
         L.Basis_Product (Quaternion, I, J, S, K, Err);
         Assert (Err.Kind = No_Error, "no error");
         Assert (S = Want_S and then K = Want_K, "basis product");
      end Check;
   begin
      for U in 1 .. 3 loop
         Check (U, U, -1, 0);
      end loop;
      Check (1, 2, 1, 3);
      Check (2, 3, 1, 1);
      Check (3, 1, 1, 2);
      Check (3, 2, -1, 1);
      Assert (L.Sign (Dual, 1, 1) = 0, "dual e^2 = 0");
      L.Basis_Product (Quaternion, 4, 0, S, K, Err);
      Assert (Matches ("InvalidInput:i", Err), "i out of range");
      L.Basis_Product (Quaternion, 0, 4, S, K, Err);
      Assert (Matches ("InvalidInput:j", Err), "j out of range");
   end Test_Quaternion_Units;

   procedure Test_Octonion_Units (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
   begin
      for U in 1 .. 7 loop
         Assert (L.Sign (Octonion, U, U) = -1, "square");
         Assert (L.Sign (Octonion, 0, U) = 1, "left unit");
         Assert (L.Sign (Octonion, U, 0) = 1, "right unit");
         for V in 1 .. 7 loop
            if U /= V then
               Assert
                 (L.Sign (Octonion, U, V) = -L.Sign (Octonion, V, U),
                  "anticommute");
            end if;
         end loop;
      end loop;
      Assert (L.Weight (Split_Quaternion, 2) = -1, "weight");
      Assert (L.Weight (Dual, 1) = 0, "dual weight");
   end Test_Octonion_Units;

   procedure Test_Products (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Err : Error;
      Q   : L.Element (0 .. 3) := [others => 0.0];
      C   : L.Element (0 .. 3) := [others => 0.0];
      AA  : L.Element (0 .. 3) := [others => 0.0];
      R   : Long_Float;
      F   : Cd_Short.Element (0 .. 1) := [0.0, 0.0];
   begin
      L.Mul (Quaternion, [1.0, 2.0, 3.0, 4.0], [5.0, 6.0, 7.0, 8.0], Q, Err);
      Assert
        (Err.Kind = No_Error and then Q = [-60.0, 12.0, 30.0, 24.0],
         "quaternion product");
      L.Conj (Quaternion, [1.0, 2.0, 3.0, 4.0], C, Err);
      L.Mul (Quaternion, [1.0, 2.0, 3.0, 4.0], C, AA, Err);
      Assert (AA = [30.0, 0.0, 0.0, 0.0], "a a* = N(a)");
      L.Norm (Quaternion, [1.0, 2.0, 3.0, 4.0], R, Err);
      Assert (R = 30.0, "norm");
      L.Norm (Split_Quaternion, [1.0, 2.0, 3.0, 4.0], R, Err);
      Assert (R = -20.0, "split norm");
      L.Norm (Dual, [3.0, 99.0], R, Err);
      Assert (R = 9.0, "dual norm");
      Cd_Short.Mul (Complex, [0.0, 1.0], [0.0, 1.0], F, Err);
      Assert (Replay_Short.Same_Bits (F (0), -1.0), "i i = -1");
      Assert (Replay_Short.Same_Bits (F (1), 0.0), "positive zero");
   end Test_Products;

   procedure Test_Errors (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Err : Error;
      Q   : L.Element (0 .. 3) := [others => 0.0];
      C   : L.Element (0 .. 1) := [others => 0.0];
      R   : Long_Float;
      Inf : constant Long_Float := Fixture.Parse_Float ("inf");
   begin
      L.Mul (Quaternion, [1.0, 2.0, 3.0], [1.0, 2.0, 3.0, 4.0], Q, Err);
      Assert (Matches ("InvalidInput:a", Err), "short a");
      L.Mul
        (Quaternion,
         [1.0, 2.0, 3.0, 4.0],
         [1.0, 2.0, 3.0, 4.0],
         Q (0 .. 2),
         Err);
      Assert (Matches ("InvalidInput:out", Err), "short out");
      L.Mul (Quaternion, [1.0, 0.0, 0.0, 0.0], [Inf, 0.0, 0.0, 0.0], Q, Err);
      Assert (Matches ("InvalidInput:b", Err), "infinite b");
      L.Mul
        (Quaternion,
         [1.0E200, 0.0, 0.0, 0.0],
         [1.0E200, 0.0, 0.0, 0.0],
         Q,
         Err);
      Assert (Matches ("NoValue", Err), "product overflow");
      L.Conj (Complex, [1.0, Inf], C, Err);
      Assert (Matches ("InvalidInput:a", Err), "infinite a");
      L.Conj (Complex, [1.0, 2.0], C (0 .. 0), Err);
      Assert (Matches ("InvalidInput:out", Err), "short out of conj");
      L.Norm (Complex, [1.0E200, 0.0], R, Err);
      Assert (Matches ("NoValue", Err), "norm overflow");
      Assert
        (Display (Err)
         = "no value: the result or an intermediate value does not fit "
           & "the scalar type",
         "no value text");
   end Test_Errors;

   overriding
   procedure Register_Tests (T : in out Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Test_Replay_F64'Access, "cd fixture replay f64");
      Register_Routine (T, Test_Replay_F32'Access, "cd fixture replay f32");
      Register_Routine (T, Test_Replay_Basis'Access, "cd basis_product rows");
      Register_Routine (T, Test_Quaternion_Units'Access, "quaternion units");
      Register_Routine (T, Test_Octonion_Units'Access, "octonion units");
      Register_Routine (T, Test_Products'Access, "products, conj, norms");
      Register_Routine (T, Test_Errors'Access, "cd errors");
   end Register_Tests;

   overriding
   function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Cd");
   end Name;

end Cd_Tests;
