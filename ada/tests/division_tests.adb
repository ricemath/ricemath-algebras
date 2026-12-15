with Ada.Strings.Fixed;
with AUnit.Assertions;             use AUnit.Assertions;
with Fixture;
with Replay;
with Ricemath_Algebras.Division;
with Ricemath_Algebras.Errors;     use Ricemath_Algebras.Errors;
with Ricemath_Algebras.Signatures; use Ricemath_Algebras.Signatures;

package body Division_Tests is
   package D32 is new Ricemath_Algebras.Division (Float);
   package D64 is new Ricemath_Algebras.Division (Long_Float);
   function Matches (S : String; E : Error) return Boolean
   is (if S = "-"
       then E.Kind = No_Error
       elsif S = "NoValue"
       then E.Kind = No_Value
       else E.Kind = Invalid_Input and then S = "InvalidInput:" & E.Name.all);
   function Parse_Sig (S : String) return Signature;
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
      with package D is new Ricemath_Algebras.Division (Real);
   package Test_For is
      procedure Check_All (T : in out AUnit.Test_Cases.Test_Case'Class);
   end Test_For;
   package body Test_For is
      package R is new Replay (Real);
      subtype Element is D.Element;
      type Operation is (Inv, Right_Q, Left_Q, Comm, Assoc, ML, MR, MM);
      type Counts is array (Operation) of Natural;
      function Op_Name (Op : Operation) return String
      is (case Op is
            when Inv     => "inverse",
            when Right_Q => "div_right",
            when Left_Q  => "div_left",
            when Comm    => "commutator",
            when Assoc   => "associator",
            when ML      => "moufang_left",
            when MR      => "moufang_right",
            when MM      => "moufang_middle");
      procedure Call
        (Op      : Operation;
         Sig     : Signature;
         A, B, C : Element;
         V       : in out Element;
         E       : out Error);
      procedure Replay_File (Path : String; Exact : Boolean);
      procedure Identities;
      procedure Brackets;
      procedure Checks;
      procedure Nonfinite_Checks;
      procedure Call
        (Op      : Operation;
         Sig     : Signature;
         A, B, C : Element;
         V       : in out Element;
         E       : out Error) is
      begin
         case Op is
            when Inv     =>
               D.Inverse (Sig, A, V, E);

            when Right_Q =>
               D.Div_Right (Sig, A, B, V, E);

            when Left_Q  =>
               D.Div_Left (Sig, A, B, V, E);

            when Comm    =>
               D.Commutator (Sig, A, B, V, E);

            when Assoc   =>
               D.Associator (Sig, A, B, C, V, E);

            when ML      =>
               D.Moufang_Left (Sig, A, B, C, V, E);

            when MR      =>
               D.Moufang_Right (Sig, A, B, C, V, E);

            when MM      =>
               D.Moufang_Middle (Sig, A, B, C, V, E);
         end case;
      end Call;
      procedure Check_Row
        (Table        : Fixture.Table;
         Row          : Fixture.Field_Vectors.Vector;
         Op           : Operation;
         Exact        : Boolean;
         Seen, Errors : in out Counts);
      procedure Check_Row
        (Table        : Fixture.Table;
         Row          : Fixture.Field_Vectors.Vector;
         Op           : Operation;
         Exact        : Boolean;
         Seen, Errors : in out Counts)
      is
         function F (N : String) return String
         is (Row (Fixture.Col (Table, N)));
         function Num (N : String; I : Positive) return Long_Float
         is (Fixture.Parse_Float (Fixture.Split (F (N), ';') (I)));
         Args : constant Fixture.Field_Vectors.Vector :=
           Fixture.Split (F ("args"), '|');
         function Values (I : Positive) return Element;
         function Values (I : Positive) return Element is
            Parts : constant Fixture.Field_Vectors.Vector :=
              Fixture.Split (Args (I), ';');
            V     : Element (1 .. Natural (Parts.Length));
         begin
            for J in V'Range loop
               V (J) := Real (Fixture.Parse_Float (Parts (J)));
            end loop;
            return V;
         end Values;
         Sig  : constant Signature := Parse_Sig (F ("sig"));
         A    : constant Element := Values (1);
         B    : constant Element :=
           (if Natural (Args.Length) >= 2 then Values (2) else A);
         C    : constant Element :=
           (if Natural (Args.Length) >= 3 then Values (3) else A);
         V    : Element (3 .. Dim (Sig) + 3) := [others => 99.0];
         E    : Error;
      begin
         Call (Op, Sig, A, B, C, V, E);
         Seen (Op) := Seen (Op) + 1;
         Assert
           (Matches (F ("error"), E),
            F ("function") & F ("case") & " error " & Display (E));
         if E.Kind /= No_Error then
            Errors (Op) := Errors (Op) + 1;
            return;
         end if;
         Assert (R.Same_Bits (V (V'Last), 99.0), "output tail");
         for I in 1 .. Dim (Sig) loop
            declare
               O     : constant Long_Float := Num ("o", I);
               Bound : constant Long_Float :=
                 (if Exact
                  then 0.0
                  else R.Bound_Of (Num ("k", 1), Num ("scale", I)));
            begin
               Assert
                 (R.Within (abs (Long_Float (V (I + 2)) - O), Bound),
                  F ("function") & F ("case") & " O");
               if F ("x") /= "-" then
                  Assert
                    (R.Within
                       (abs (Long_Float (V (I + 2)) - Num ("x", I)),
                        Bound + abs (Num ("x", I) - O)),
                     F ("case") & " X");
               end if;
            end;
         end loop;
      end Check_Row;
      procedure Replay_File (Path : String; Exact : Boolean) is
         Table        : constant Fixture.Table := Fixture.Read (Path);
         Seen, Errors : Counts := [others => 0];
      begin
         for Row of Table.Rows loop
            for Op in Operation loop
               if Row (Fixture.Col (Table, "function")) = Op_Name (Op)
                 and then (not Exact
                           or else Row (Fixture.Col (Table, "error"))
                                   /= "NoValue")
               then
                  --  Integer overflow rows do not describe float arithmetic.
                  Check_Row (Table, Row, Op, Exact, Seen, Errors);
               end if;
            end loop;
         end loop;
         if not Exact then
            Assert
              (Seen
               = (if Real'Digits = Float'Digits
                  then [88, 53, 53, 78, 65, 0, 0, 0]
                  else [94, 54, 54, 78, 65, 0, 0, 0]),
               "float row counts");
            Assert (Errors = [30, 16, 16, 13, 13, 0, 0, 0], "error counts");
         elsif Ada.Strings.Fixed.Index (Path, "moufang") /= 0 then
            Assert (Seen = [0, 0, 0, 0, 0, 11, 11, 11], "Moufang counts");
         else
            Assert (Seen = [0, 0, 0, 39, 39, 0, 0, 0], "exact counts");
         end if;
      end Replay_File;
      procedure Identities is
         type Sigs is array (Positive range <>) of Signature;
         Set : constant Sigs :=
           [Quaternion, Octonion, Split_Quaternion, Sedenion];
         E   : Error;
      begin
         --  Given nonzero elements, when inverted, then both products are 1.
         for Sig of Set loop
            for Seed in 0 .. 4 loop
               declare
                  A, B, V, P : Element (0 .. Dim (Sig) - 1);
               begin
                  for I in A'Range loop
                     A (I) := Real ((I + Seed) mod 7 - 3) / 8.0;
                     B (I) := Real ((I + Seed + 1) mod 7 - 3) / 8.0;
                  end loop;
                  A (0) := 4.0;
                  B (0) := 2.0;
                  D.Inverse (Sig, A, V, E);
                  Assert (E.Kind = No_Error, "inverse identity");
                  for Left in Boolean loop
                     if Left then
                        D.C.Mul (Sig, V, A, P, E);
                     else
                        D.C.Mul (Sig, A, V, P, E);
                     end if;
                     Assert (E.Kind = No_Error, "product identity");
                     for I in P'Range loop
                        Assert
                          (R.Accepts
                             (P (I), (if I = 0 then 1.0 else 0.0), 64.0, 1.0),
                           "unit");
                     end loop;
                  end loop;
                  if Sig = Octonion then
                     for Op in Right_Q .. Left_Q loop
                        Call (Op, Sig, A, B, A, V, E);
                        Assert (E.Kind = No_Error, "quotient identity");
                        if Op = Right_Q then
                           D.C.Mul (Sig, V, B, P, E);
                        else
                           D.C.Mul (Sig, B, V, P, E);
                        end if;
                        Assert (E.Kind = No_Error, "quotient product");
                        for I in P'Range loop
                           Assert
                             (R.Accepts (P (I), Long_Float (A (I)), 64.0, 4.0),
                              "quotient recovery");
                        end loop;
                     end loop;
                  end if;
               end;
            end loop;
         end loop;
      end Identities;
      procedure Brackets is
         type Sigs is array (Positive range <>) of Signature;
         Set : constant Sigs :=
           [Complex, Dual, Quaternion, Octonion, Split_Octonion];
         E   : Error;
      begin
         --  Given alternative algebras, when brackets and Moufang defects
         --  run, then skew symmetry, alternativity and zero defects hold.
         for Sig of Set loop
            for Seed in 0 .. 19 loop
               declare
                  A, B, C, V, W       : Element (0 .. Dim (Sig) - 1);
                  Sum_A, Sum_B, Sum_C : Long_Float := 0.0;
                  Bound               : Long_Float;
               begin
                  for I in A'Range loop
                     A (I) := Real (I + Seed - 2);
                     B (I) := Real (((I + Seed - 2)**2 + 3) mod 7 - 3);
                     C (I) := Real ((3 * (I + Seed - 2) + 1) rem 5 - 2);
                  end loop;
                  D.Commutator (Sig, A, B, V, E);
                  Assert (E.Kind = No_Error, "commutator");
                  D.Commutator (Sig, B, A, W, E);
                  Assert (E.Kind = No_Error, "reverse commutator");
                  for I in V'Range loop
                     Assert
                       (R.Within (Long_Float (abs (V (I) + W (I))), 0.0),
                        "skew symmetry");
                     if Dim (Sig) = 2 then
                        Assert
                          (R.Within (Long_Float (abs V (I)), 0.0),
                           "commutative");
                     end if;
                  end loop;
                  D.Associator (Sig, A, A, B, V, E);
                  Assert (E.Kind = No_Error, "repeated associator");
                  for X of V loop
                     Assert
                       (R.Within (Long_Float (abs X), 0.0), "alternative");
                  end loop;
                  if Dim (Sig) <= 4 then
                     D.Associator (Sig, A, B, C, V, E);
                     Assert (E.Kind = No_Error, "associator");
                     for X of V loop
                        Assert
                          (R.Within (Long_Float (abs X), 0.0), "associative");
                     end loop;
                  end if;
                  for I in A'Range loop
                     A (I) := A (I) / 50.0;
                     B (I) := B (I) / 50.0;
                     C (I) := C (I) / 50.0;
                     Sum_A := Sum_A + abs Long_Float (A (I));
                     Sum_B := Sum_B + abs Long_Float (B (I));
                     Sum_C := Sum_C + abs Long_Float (C (I));
                  end loop;
                  Bound := R.Bound_Of (1024.0, Sum_A * Sum_B * Sum_C * Sum_C);
                  for Op in ML .. MM loop
                     Call (Op, Sig, A, B, C, V, E);
                     Assert (E.Kind = No_Error, "Moufang arithmetic");
                     for X of V loop
                        Assert
                          (R.Within (Long_Float (abs X), Bound),
                           "Moufang identity");
                     end loop;
                  end loop;
               end;
            end loop;
         end loop;
      end Brackets;
      procedure Checks is
         S     : constant Signature := Ricemath_Algebras.Signatures.Real;
         E     : Error;
         V     : Element (1 .. 9) := [others => 7.0];
         Empty : constant Element (1 .. 0) := [];
         One   : constant Element := [1.0];
      begin
         --  Given bad arguments, when called, then checks follow input order.
         for Op in Operation loop
            Call (Op, S, Empty, Empty, Empty, V (1 .. 0), E);
            Assert
              (Matches
                 ((if Op in ML .. MM
                   then "InvalidInput:x"
                   else "InvalidInput:a"),
                  E),
               "first argument");
            if Op /= Inv then
               Call (Op, S, One, Empty, Empty, V (1 .. 0), E);
               Assert
                 (Matches
                    ((if Op in ML .. MM
                      then "InvalidInput:y"
                      else "InvalidInput:b"),
                     E),
                  "second argument");
            end if;
            if Op in Assoc .. MM then
               Call (Op, S, One, One, Empty, V (1 .. 0), E);
               Assert
                 (Matches
                    ((if Op in ML .. MM
                      then "InvalidInput:z"
                      else "InvalidInput:c"),
                     E),
                  "third argument");
            end if;
            Call (Op, S, One, One, One, V (1 .. 0), E);
            Assert (Matches ("InvalidInput:out", E), "short output");
            Call (Op, S, One, One, One, V, E);
            Assert
              (E.Kind = No_Error and then R.Same_Bits (V (2), 7.0),
               "real and output tail");
         end loop;
         D.Inverse (Complex, [Real'Last / 4.0, Real'Last / 4.0], V, E);
         Assert
           (E.Kind = No_Error and then V (1) > 0.0 and then V (2) < 0.0,
            "large inverse");
         D.Inverse (Split_Complex, [1.0, 1.0], V, E);
         Assert
           (E.Kind = No_Value and then E.No_Value_Reason.all = "the norm is 0",
            "null norm");
         D.Inverse (Complex, [0.0, 0.0], V, E);
         Assert
           (E.Kind = No_Value
            and then E.No_Value_Reason.all = "the element is 0",
            "zero element");
         for Op in Comm .. MM loop
            Call (Op, Complex, [Real'Last, 1.0], [2.0, 1.0], [2.0, 1.0], V, E);
            Assert
              (E.Kind = No_Value
               and then E.No_Value_Reason.all = Overflow_Reason,
               "overflow");
         end loop;
      end Checks;
      procedure Nonfinite_Checks is
         S   : constant Signature := Ricemath_Algebras.Signatures.Real;
         Bad : constant Element := [Real (Fixture.Parse_Float ("nan"))];
         One : constant Element := [1.0];
         V   : Element (1 .. 0);
         E   : Error;
      begin
         --  Given NaN inputs and short output, when called, then the first
         --  invalid input wins and has the Rust finite-coefficient reason.
         for Op in Operation loop
            Call (Op, S, Bad, Bad, Bad, V, E);
            Assert
              (Matches
                 ((if Op in ML .. MM
                   then "InvalidInput:x"
                   else "InvalidInput:a"),
                  E),
               "NaN first");
            Assert
              (E.Reason.all = "a coefficient is NaN or infinite",
               "finite reason");
            if Op /= Inv then
               Call (Op, S, One, Bad, Bad, V, E);
               Assert
                 (Matches
                    ((if Op in ML .. MM
                      then "InvalidInput:y"
                      else "InvalidInput:b"),
                     E),
                  "NaN second");
            end if;
            if Op in Assoc .. MM then
               Call (Op, S, One, One, Bad, V, E);
               Assert
                 (Matches
                    ((if Op in ML .. MM
                      then "InvalidInput:z"
                      else "InvalidInput:c"),
                     E),
                  "NaN third");
            end if;
         end loop;
      end Nonfinite_Checks;
      procedure Check_All (T : in out AUnit.Test_Cases.Test_Case'Class) is
         pragma Unreferenced (T);
      begin
         --  Given division fixtures, when replayed, then values/errors pass.
         Replay_File
           ((if Real'Digits = Float'Digits
             then "tests/fixtures/values_f32.tsv"
             else "tests/fixtures/values.tsv"),
            False);
         Replay_File ("tests/fixtures/exact.tsv", True);
         Replay_File ("tests/data/moufang.tsv", True);
         Identities;
         Brackets;
         Checks;
         Nonfinite_Checks;
      end Check_All;
   end Test_For;
   package Test32 is new Test_For (Float, D32);
   package Test64 is new Test_For (Long_Float, D64);
   overriding
   procedure Register_Tests (T : in out Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine
        (T, Test32.Check_All'Access, "division f32 fixtures and units");
      Register_Routine
        (T, Test64.Check_All'Access, "division f64 fixtures and units");
   end Register_Tests;
   overriding
   function Name (T : Test_Case) return AUnit.Message_String
   is (AUnit.Format ("Division"));
end Division_Tests;
