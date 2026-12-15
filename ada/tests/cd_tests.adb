with Ada.Strings.Fixed;
with AUnit.Assertions;             use AUnit.Assertions;
with Fixture;
with Replay;
with Ricemath_Algebras.Cd;
with Ricemath_Algebras.Errors;     use Ricemath_Algebras.Errors;
with Ricemath_Algebras.Signatures; use Ricemath_Algebras.Signatures;

package body Cd_Tests is
   function Parse_Sig (S : String) return Signature;
   function Matches (S : String; E : Error) return Boolean
   is (if S = "-"
       then E.Kind = No_Error
       elsif S = "NoValue"
       then E.Kind = No_Value
       else E.Kind = Invalid_Input and then S = "InvalidInput:" & E.Name.all);
   function Parse_Sig (S : String) return Signature is
      Sig : Signature := ([others => 0], 0);
   begin
      for P of
        Fixture.Split (S (Ada.Strings.Fixed.Index (S, ":") + 1 .. S'Last), ',')
      loop
         if P /= "" then
            Sig.Levels := Sig.Levels + 1;
            Sig.Gammas (Sig.Levels) := Integer'Value (P);
         end if;
      end loop;
      return Sig;
   end Parse_Sig;
   generic
      type Real is digits <>;
   procedure Check_All (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Check_All (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      package C is new Ricemath_Algebras.Cd (Real);
      package R is new Replay (Real);
      use type C.Element;
      procedure Replay_File (File : String);
      procedure Units;
      procedure Replay_File (File : String) is
         Table : constant Fixture.Table :=
           Fixture.Read ("tests/fixtures/" & File);
         Rows  : Natural := 0;
         procedure Check_Row (Row : Fixture.Field_Vectors.Vector);
         procedure Check_Row (Row : Fixture.Field_Vectors.Vector) is
            function F (N : String) return String
            is (Row (Fixture.Col (Table, N)));
            function Values (S : String) return C.Element;
            function Values (S : String) return C.Element is
               Parts : constant Fixture.Field_Vectors.Vector :=
                 Fixture.Split (S, ';');
               V     : C.Element (1 .. Natural (Parts.Length));
            begin
               for I in V'Range loop
                  V (I) := Real (Fixture.Parse_Float (Parts (I)));
               end loop;
               return V;
            end Values;
            Sig  : constant Signature := Parse_Sig (F ("sig"));
            Args : constant Fixture.Field_Vectors.Vector :=
              Fixture.Split (F ("args"), '|');
            V    : C.Element (1 .. 64) := [others => 0.0];
            N    : Natural := Dim (Sig);
            S    : Integer;
            K    : Natural;
            E    : Error;
         begin
            if F ("function") = "basis_product" then
               C.Basis_Product
                 (Sig,
                  Integer'Value (Args (1)),
                  Integer'Value (Args (2)),
                  S,
                  K,
                  E);
               V (1 .. 2) := [Real (S), Real (K)];
               N := 2;
            elsif F ("function") = "mul" then
               C.Mul (Sig, Values (Args (1)), Values (Args (2)), V, E);
            elsif F ("function") = "conj" then
               C.Conj (Sig, Values (Args (1)), V, E);
            else
               C.Norm (Sig, Values (Args (1)), V (1), E);
               N := 1;
            end if;
            Assert (Matches (F ("error"), E), F ("case") & " error");
            if E.Kind /= No_Error then
               return;
            end if;
            for I in 1 .. N loop
               declare
                  O     : constant Long_Float :=
                    Fixture.Parse_Float (Fixture.Split (F ("o"), ';') (I));
                  Scale : constant Long_Float :=
                    (if N = 2 and then F ("function") = "basis_product"
                     then 0.0
                     else
                       Fixture.Parse_Float
                         (Fixture.Split (F ("scale"), ';') (I)));
                  Bound : constant Long_Float :=
                    (if Scale = 0.0
                     then 0.0
                     else R.Bound_Of (Fixture.Parse_Float (F ("k")), Scale));
               begin
                  Assert
                    (R.Within (abs (Long_Float (V (I)) - O), Bound),
                     F ("case") & " O");
                  if F ("x") /= "-" then
                     declare
                        X : constant Long_Float :=
                          Fixture.Parse_Float
                            (Fixture.Split (F ("x"), ';') (I));
                     begin
                        Assert
                          (R.Within
                             (abs (Long_Float (V (I)) - X),
                              Bound + abs (X - O)),
                           F ("case") & " X");
                     end;
                  end if;
               end;
            end loop;
         end Check_Row;
      begin
         for Row of Table.Rows loop
            declare
               F : constant String := Row (Fixture.Col (Table, "function"));
            begin
               if F = "basis_product"
                 or else (File /= "exact.tsv"
                          and then (F = "mul"
                                    or else F = "conj"
                                    or else F = "norm"))
               then
                  Rows := Rows + 1;
                  Check_Row (Row);
               end if;
            end;
         end loop;
         Assert
           (Rows = (if File = "exact.tsv" then 311 else 247),
            File & " row count");
      end Replay_File;
      procedure Units is
         E : Error;
         V : C.Element (1 .. 5) := [others => 99.0];
         N : Real;
      begin
         for I in 1 .. 7 loop
            Assert
              (C.Sign (Octonion, I, I) = -1
               and then C.Sign (Octonion, 0, I) = 1
               and then C.Sign (Octonion, I, 0) = 1,
               "unit");
            for J in 1 .. 7 loop
               Assert
                 (I = J
                  or else C.Sign (Octonion, I, J) = -C.Sign (Octonion, J, I),
                  "anticommute");
            end loop;
         end loop;
         C.Mul (Quaternion, [1.0, 2.0, 3.0, 4.0], [5.0, 6.0, 7.0, 8.0], V, E);
         Assert
           (E.Kind = No_Error
            and then V (1 .. 4) = C.Element'[-60.0, 12.0, 30.0, 24.0],
            "product");
         C.Conj (Quaternion, [1.0, 2.0, 3.0, 4.0], V, E);
         Assert
           (E.Kind = No_Error
            and then V = C.Element'[1.0, -2.0, -3.0, -4.0, 99.0],
            "conjugate suffix");
         C.Norm (Dual, [3.0, Real'Last], N, E);
         Assert
           (E.Kind = No_Error and then R.Same_Bits (N, 9.0), "zero weight");
         C.Mul (Complex, [0.0, 1.0], [0.0, 1.0], V, E);
         Assert
           (E.Kind = No_Error
            and then R.Same_Bits (V (1), -1.0)
            and then R.Same_Bits (V (2), 0.0),
            "f32 bits");
         C.Mul (Quaternion, [1.0, 2.0, 3.0], [1.0, 2.0, 3.0], V (1 .. 1), E);
         Assert (Matches ("InvalidInput:a", E), "argument order");
         C.Conj (Complex, [1.0, 2.0], V (1 .. 1), E);
         Assert (Matches ("InvalidInput:out", E), "conj short output");
         C.Mul (Complex, [1.0, 2.0], [1.0, 2.0], V (1 .. 1), E);
         Assert (Matches ("InvalidInput:out", E), "mul short output");
      end Units;
   begin
      --  Given CD fixtures, replay both precisions; then all values and errors pass.
      Replay_File
        (if Real'Digits = Float'Digits
         then "values_f32.tsv"
         else "values.tsv");
      Replay_File ("exact.tsv");
      Units;
   end Check_All;
   procedure Check_F32 is new Check_All (Float);
   procedure Check_F64 is new Check_All (Long_Float);
   overriding
   procedure Register_Tests (T : in out Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Check_F32'Access, "cd f32 fixtures and units");
      Register_Routine (T, Check_F64'Access, "cd f64 fixtures and units");
   end Register_Tests;
   overriding
   function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Cd");
   end Name;
end Cd_Tests;
