with Ada.Numerics.Big_Numbers.Big_Integers;
use Ada.Numerics.Big_Numbers.Big_Integers;
with Ada.Strings.Fixed;
with AUnit.Assertions;
with Fixture;
with Ricemath_Algebras.Errors;
with Ricemath_Algebras.Exact;
with Ricemath_Algebras.Exact_Division;
with Ricemath_Algebras.Signatures;

package body Exact_Division_Tests is
   use type Ricemath_Algebras.Errors.Error_Kind;
   use type Ricemath_Algebras.Exact.Ratio;
   use type Ricemath_Algebras.Exact_Division.Element;
   package ED renames Ricemath_Algebras.Exact_Division;
   package Sg renames Ricemath_Algebras.Signatures;
   package Ex renames Ricemath_Algebras.Exact;
   package Er renames Ricemath_Algebras.Errors;

   Dir : constant String := "tests/fixtures/";

   function Parse_Ratio (Text : String) return Ex.Ratio;
   function Parse_Ratio (Text : String) return Ex.Ratio is
      Slash : constant Natural := Ada.Strings.Fixed.Index (Text, "/");
      R     : Ex.Ratio;
      E     : Er.Error;
   begin
      if Slash = 0 then
         Ex.New_Ratio (From_String (Text), To_Big_Integer (1), R, E);
      else
         Ex.New_Ratio
           (From_String (Text (Text'First .. Slash - 1)),
            From_String (Text (Slash + 1 .. Text'Last)),
            R,
            E);
      end if;
      AUnit.Assertions.Assert (E.Kind = Er.No_Error, "fixture ratio " & Text);
      return R;
   end Parse_Ratio;

   function Parse_Signature (Text : String) return Sg.Signature;
   function Parse_Signature (Text : String) return Sg.Signature is
      S : Sg.Signature := Sg.Real;
   begin
      if Text /= "-" then
         declare
            Parts : constant Fixture.Field_Vectors.Vector :=
              Fixture.Split (Text, ',');
         begin
            for I in 1 .. Natural (Parts.Length) loop
               S.Gammas (I) := Integer'Value (Parts (I));
            end loop;
            S.Levels := Natural (Parts.Length);
         end;
      end if;
      return S;
   end Parse_Signature;

   --  True when every irrational part of a surd list is zero; the Ada
   --  package works over fractions, so only those rows apply. Fills Items
   --  with the rational parts.
   procedure Parse_Rational_Surds
     (Text : String; Items : out ED.Element; Rational : out Boolean);
   procedure Parse_Rational_Surds
     (Text : String; Items : out ED.Element; Rational : out Boolean)
   is
      Parts : constant Fixture.Field_Vectors.Vector :=
        Fixture.Split (Text, ';');
   begin
      Rational := Natural (Parts.Length) = Items'Length;
      if not Rational then
         return;
      end if;
      for I in 1 .. Natural (Parts.Length) loop
         declare
            Pair : constant Fixture.Field_Vectors.Vector :=
              Fixture.Split (Parts (I), ',');
         begin
            Items (Items'First + I - 1) := Parse_Ratio (Pair (1));
            if Parse_Ratio (Pair (2)) /= Ex.Zero then
               Rational := False;
            end if;
         end;
      end loop;
   end Parse_Rational_Surds;

   procedure Check_Coefficients (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Check_Coefficients (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      Table   : constant Fixture.Table :=
        Fixture.Read (Dir & "coefficients.tsv");
      Checked : Natural := 0;
   begin
      --  Given the rows of coefficients.tsv with a zero irrational part,
      --  when the Ada function runs, then it gives the fixture value, or
      --  No_Value where the row says NoValue.
      for Row of Table.Rows loop
         declare
            Name             : constant String := Row (1);
            Sig              : constant Sg.Signature :=
              Parse_Signature (Row (3));
            N                : constant Positive := Sg.Dim (Sig);
            A, B, Want, Got  : ED.Element (0 .. N - 1) := [others => Ex.Zero];
            Ok_A, Ok_B, Ok_W : Boolean;
            E                : Er.Error;
         begin
            if Name /= "mul" then
               Parse_Rational_Surds (Row (4), A, Ok_A);
               Parse_Rational_Surds (Row (5), B, Ok_B);
               if Row (6) = "NoValue" then
                  Ok_W := True;
               else
                  Parse_Rational_Surds (Row (6), Want, Ok_W);
               end if;
               if Ok_A and then Ok_B and then Ok_W then
                  if Name = "inverse_exact" then
                     ED.Inverse_Exact (Sig, B, Got, E);
                  elsif Name = "div_right_exact" then
                     ED.Div_Right_Exact (Sig, A, B, Got, E);
                  else
                     ED.Div_Left_Exact (Sig, A, B, Got, E);
                  end if;
                  Checked := Checked + 1;
                  if Row (6) = "NoValue" then
                     AUnit.Assertions.Assert
                       (E.Kind = Er.No_Value, Name & ": No_Value");
                  else
                     AUnit.Assertions.Assert
                       (E.Kind = Er.No_Error, Name & ": no error");
                     AUnit.Assertions.Assert (Got = Want, Name & ": value");
                  end if;
               end if;
            end if;
         end;
      end loop;
      AUnit.Assertions.Assert (Checked >= 30, "rational rows checked");
   end Check_Coefficients;

   procedure Check_Sedenion (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Check_Sedenion (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Table   : constant Fixture.Table := Fixture.Read (Dir & "sedenion.tsv");
      Checked : Natural := 0;
   begin
      --  Given the quartic and determinant rows of sedenion.tsv, when the
      --  Ada function runs, then the integer value is the fixture value.
      for Row of Table.Rows loop
         if Row (1) = "zero_divisor_quartic"
           or else Row (1) = "left_determinant"
         then
            declare
               Parts : constant Fixture.Field_Vectors.Vector :=
                 Fixture.Split (Row (4), ';');
               V     : ED.Element (0 .. 15) := [others => Ex.Zero];
               Value : Ex.Ratio;
               E     : Er.Error;
            begin
               for I in 1 .. 16 loop
                  V (I - 1) := Parse_Ratio (Parts (I));
               end loop;
               if Row (1) = "zero_divisor_quartic" then
                  ED.Zero_Divisor_Quartic (V, Value, E);
               else
                  ED.Left_Determinant (V, Value, E);
               end if;
               AUnit.Assertions.Assert (E.Kind = Er.No_Error, Row (1));
               AUnit.Assertions.Assert
                 (Value = Parse_Ratio (Row (6)), Row (1) & " " & Row (2));
               Checked := Checked + 1;
            end;
         end if;
      end loop;
      AUnit.Assertions.Assert (Checked >= 20, "sedenion rows checked");
   end Check_Sedenion;

   procedure Check_Invalid (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Check_Invalid (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Short : constant ED.Element (0 .. 2) := [others => Ex.Zero];
      Pair  : constant ED.Element (0 .. 1) := [others => Ex.Zero];
      Out2  : ED.Element (0 .. 1) := [others => Ex.Zero];
      V     : Ex.Ratio;
      E     : Er.Error;
   begin
      --  Given a vector of the wrong length, when a function runs, then
      --  the error is Invalid_Input; a zero divisor has no inverse.
      ED.Zero_Divisor_Quartic (Short, V, E);
      AUnit.Assertions.Assert (E.Kind = Er.Invalid_Input, "quartic length");
      ED.Left_Determinant (Short, V, E);
      AUnit.Assertions.Assert (E.Kind = Er.Invalid_Input, "det length");
      ED.Inverse_Exact (Sg.Complex, Short, Out2, E);
      AUnit.Assertions.Assert (E.Kind = Er.Invalid_Input, "inverse length");
      ED.Inverse_Exact (Sg.Complex, Pair, Out2, E);
      AUnit.Assertions.Assert (E.Kind = Er.No_Value, "zero has no inverse");
      ED.Associator_Exact (Sg.Complex, Short, Pair, Pair, Out2, E);
      AUnit.Assertions.Assert (E.Kind = Er.Invalid_Input, "associator");
   end Check_Invalid;

   overriding
   procedure Register_Tests (T : in out Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Check_Coefficients'Access, "exact quotient rows");
      Register_Routine (T, Check_Sedenion'Access, "quartic and determinant");
      Register_Routine (T, Check_Invalid'Access, "invalid input");
   end Register_Tests;

   overriding
   function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Exact division");
   end Name;
end Exact_Division_Tests;
