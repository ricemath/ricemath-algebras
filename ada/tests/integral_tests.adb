with Ada.Numerics.Big_Numbers.Big_Integers;
use Ada.Numerics.Big_Numbers.Big_Integers;
with Ada.Strings.Fixed;
with AUnit.Assertions;
with Fixture;
with Interfaces;
with Ricemath_Algebras.Errors;              use Ricemath_Algebras.Errors;
with Ricemath_Algebras.Exact;
with Ricemath_Algebras.Integral;            use Ricemath_Algebras.Integral;

package body Integral_Tests is

   use AUnit.Assertions;
   use type Interfaces.Unsigned_64;

   function Ints (S : String) return Int_Array;
   function Ints (S : String) return Int_Array is
      F : constant Fixture.Field_Vectors.Vector := Fixture.Split (S, ';');
      R : Int_Array (0 .. Natural (F.Length) - 1);
   begin
      for I in R'Range loop
         R (I) := Int'Value (F (I + 1));
      end loop;
      return R;
   end Ints;

   function Text (X : Int_Array) return String;
   function Text (X : Int_Array) return String is
      R : String (1 .. 24 * X'Length);
      N : Natural := 0;
   begin
      for I in X'Range loop
         declare
            S : constant String :=
              Ada.Strings.Fixed.Trim (Int'Image (X (I)), Ada.Strings.Left);
         begin
            if I /= X'First then
               N := N + 1;
               R (N) := ';';
            end if;
            R (N + 1 .. N + S'Length) := S;
            N := N + S'Length;
         end;
      end loop;
      return R (1 .. N);
   end Text;

   function Bool (B : Boolean) return String
   is (if B then "True" else "False");

   function Failure (E : Error) return String
   is (if E.Kind = Invalid_Input
       then "InvalidInput:" & E.Name.all
       else "NoValue");

   function Ratio_Of (S : String) return Ricemath_Algebras.Exact.Ratio;
   function Ratio_Of (S : String) return Ricemath_Algebras.Exact.Ratio is
      Slash : constant Natural := Ada.Strings.Fixed.Index (S, "/");
      R     : Ricemath_Algebras.Exact.Ratio;
      E     : Error;
   begin
      if Slash = 0 then
         Ricemath_Algebras.Exact.New_Ratio
           (From_String (S), To_Big_Integer (1), R, E);
      else
         Ricemath_Algebras.Exact.New_Ratio
           (From_String (S (S'First .. Slash - 1)),
            From_String (S (Slash + 1 .. S'Last)),
            R,
            E);
      end if;
      return R;
   end Ratio_Of;

   function Float_Of (S : String) return Long_Float;
   function Float_Of (S : String) return Long_Float is
      Slash : constant Natural := Ada.Strings.Fixed.Index (S, "/");
   begin
      if Slash = 0 then
         return Long_Float'Value (S);
      end if;
      return
        Long_Float'Value (S (S'First .. Slash - 1))
        / Long_Float'Value (S (Slash + 1 .. S'Last));
   end Float_Of;

   function Call
     (Fn : String; Order : Integer; Args : Fixture.Field_Vectors.Vector)
      return String;
   function Call
     (Fn : String; Order : Integer; Args : Fixture.Field_Vectors.Vector)
      return String
   is
      E             : Error;
      B             : Boolean;
      N             : Int;
      U             : Interfaces.Unsigned_64;
      H, H2, Q, R   : Hurwitz;
      O, O2, QO, RO : Octonion;

      function Pair (X, Y : Int_Array) return String
      is (Text (X) & "|" & Text (Y));

      function Out_Of (Ok : String) return String
      is (if E.Kind = No_Error then Ok else Failure (E));
   begin
      if Fn = "is_hurwitz" then
         H := Ints (Args (1));
         return Bool (Is_Hurwitz (H));
      elsif Fn = "is_integral_octonion" then
         O := Ints (Args (1));
         Is_Integral_Octonion (Order, O, B, E);
         return (if E.Kind = No_Error then Bool (B) else Failure (E));
      elsif Fn = "hurwitz_mul" then
         H := Ints (Args (1));
         H2 := Ints (Args (2));
         Hurwitz_Mul (H, H2, Q, E);
         return Out_Of (Text (Q));
      elsif Fn = "hurwitz_norm" then
         H := Ints (Args (1));
         Hurwitz_Norm (H, N, E);
         return
           Out_Of (Ada.Strings.Fixed.Trim (Int'Image (N), Ada.Strings.Left));
      elsif Fn = "integral_octonion_mul" then
         O := Ints (Args (1));
         O2 := Ints (Args (2));
         Integral_Octonion_Mul (Order, O, O2, QO, E);
         return Out_Of (Text (QO));
      elsif Fn = "octonion_norm" then
         O := Ints (Args (1));
         Octonion_Norm (Order, O, N, E);
         return
           Out_Of (Ada.Strings.Fixed.Trim (Int'Image (N), Ada.Strings.Left));
      elsif Fn = "hurwitz_count" or else Fn = "octonion_count" then
         if Fn = "hurwitz_count" then
            Hurwitz_Count (Interfaces.Unsigned_64'Value (Args (1)), U, E);
         else
            Octonion_Count (Interfaces.Unsigned_64'Value (Args (1)), U, E);
         end if;
         return
           Out_Of
             (Ada.Strings.Fixed.Trim
                (Interfaces.Unsigned_64'Image (U), Ada.Strings.Left));
      elsif Fn = "hurwitz_unit" then
         Hurwitz_Unit (Integer'Value (Args (1)), Q, E);
         return Out_Of (Text (Q));
      elsif Fn = "octonion_unit" then
         Octonion_Unit (Order, Integer'Value (Args (1)), QO, E);
         return Out_Of (Text (QO));
      elsif Fn = "hurwitz_nearest" then
         declare
            F  : constant Fixture.Field_Vectors.Vector :=
              Fixture.Split (Args (1), ';');
            P  : Float_Point_4;
            X  : Ratio_Point_4;
            Ex : Hurwitz;
            E2 : Error;
         begin
            for I in P'Range loop
               P (I) := Float_Of (F (I + 1));
               X (I) := Ratio_Of (F (I + 1));
            end loop;
            Hurwitz_Nearest (P, Q, E);
            Hurwitz_Nearest_Exact (X, Ex, E2);
            if E2.Kind /= No_Error or else Ex /= Q then
               return "exact route differs";
            end if;
            return Out_Of (Text (Q));
         end;
      elsif Fn = "octonion_nearest" then
         declare
            F  : constant Fixture.Field_Vectors.Vector :=
              Fixture.Split (Args (1), ';');
            P  : Float_Point_8;
            X  : Ratio_Point_8;
            Ex : Octonion;
            E2 : Error;
         begin
            for I in P'Range loop
               P (I) := Float_Of (F (I + 1));
               X (I) := Ratio_Of (F (I + 1));
            end loop;
            Octonion_Nearest (Order, P, QO, E);
            Octonion_Nearest_Exact (Order, X, Ex, E2);
            if E2.Kind /= No_Error or else Ex /= QO then
               return "exact route differs";
            end if;
            return Out_Of (Text (QO));
         end;
      elsif Fn = "hurwitz_div_rem_right" or else Fn = "hurwitz_div_rem_left"
      then
         H := Ints (Args (1));
         H2 := Ints (Args (2));
         if Fn = "hurwitz_div_rem_right" then
            Hurwitz_Div_Rem_Right (H, H2, Q, R, E);
         else
            Hurwitz_Div_Rem_Left (H, H2, Q, R, E);
         end if;
         return Out_Of (Pair (Q, R));
      elsif Fn = "octonion_div_rem_right" or else Fn = "octonion_div_rem_left"
      then
         O := Ints (Args (1));
         O2 := Ints (Args (2));
         if Fn = "octonion_div_rem_right" then
            Octonion_Div_Rem_Right (Order, O, O2, QO, RO, E);
         else
            Octonion_Div_Rem_Left (Order, O, O2, QO, RO, E);
         end if;
         return Out_Of (Pair (QO, RO));
      end if;
      return "unknown function " & Fn;
   end Call;

   procedure Test_Replay (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Table : constant Fixture.Table :=
        Fixture.Read ("tests/fixtures/integral.tsv");
      Seen  : Natural := 0;
      Last  : String (1 .. 40) := [others => ' '];
      Names : Fixture.Field_Vectors.Vector;
   begin
      --  Given the integral fixtures, when each row is replayed, then the
      --  text of the result equals the fixture, error rows included.
      Assert (Fixture.Col (Table, "args") = 3, "columns");
      for Row of Table.Rows loop
         declare
            Parts : constant Fixture.Field_Vectors.Vector :=
              Fixture.Split (Row (3), '|');
            Order : constant Integer := Integer'Value (Parts (1));
            Args  : Fixture.Field_Vectors.Vector;
            Got   : Boolean := False;
         begin
            for I in 2 .. Natural (Parts.Length) loop
               Args.Append (Parts (I));
            end loop;
            declare
               Rest : constant String := Call (Row (2), Order, Args);
            begin
               --  A pair result keeps its bar, so compare the whole text.
               Assert
                 (Rest = Row (4),
                  "case "
                  & Row (1)
                  & " "
                  & Row (2)
                  & ": got "
                  & Rest
                  & " want "
                  & Row (4));
            end;
            for Name of Names loop
               if Name = Row (2) then
                  Got := True;
               end if;
            end loop;
            if not Got then
               Names.Append (Row (2));
               Seen := Seen + 1;
            end if;
         end;
      end loop;
      pragma Unreferenced (Last);
      Assert (Seen = 16, "functions replayed");
   end Test_Replay;

   procedure Test_Overflow (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Overflow (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Big   : constant Int := 2**62;
      H     : Hurwitz;
      N     : Int;
      E     : Error;
      Cnt   : Interfaces.Unsigned_64;
      Total : Natural := 0;

      procedure Count (X : Octonion);
      procedure Count (X : Octonion) is
         pragma Unreferenced (X);
      begin
         Total := Total + 1;
      end Count;
   begin
      --  Given values of 2**62, when multiplied or normed, then No_Value.
      Hurwitz_Norm ([Big, Big, Big, Big], N, E);
      Assert (E.Kind = No_Value, "norm overflow");
      Hurwitz_Mul ([Big, 0, 0, 0], [Big, 0, 0, 0], H, E);
      Assert (E.Kind = No_Value, "mul overflow");
      --  Given order 3 and norm 2, then 2160 elements are visited.
      Octonion_For_Each (3, 2, Count'Unrestricted_Access, E);
      Assert (E.Kind = No_Error and then Total = 2160, "for each");
      Octonion_Count (2, Cnt, E);
      Assert (Cnt = 2160, "count");
      Octonion_For_Each (0, 2, Count'Unrestricted_Access, E);
      Assert (E.Kind = Invalid_Input, "bad order");
   end Test_Overflow;

   overriding
   procedure Register_Tests (T : in out Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Test_Replay'Access, "integral fixtures replay");
      Register_Routine
        (T, Test_Overflow'Access, "integral overflow and for each");
   end Register_Tests;

   overriding
   function Name (T : Test_Case) return AUnit.Message_String
   is (AUnit.Format ("Integral"));

end Integral_Tests;
