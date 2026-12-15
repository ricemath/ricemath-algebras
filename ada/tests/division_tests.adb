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
   procedure Check_All (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Check_All (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      package R is new Replay (Real);
      subtype Element is D.Element;
      type Operation is (Inv, Right_Q, Left_Q, Comm, Assoc, ML, MR, MM);
      type Counts is array (Operation) of Natural;
      Input_Names : constant String := "abcxyz";
      function Bad_Name (Op : Operation; I : Positive) return String
      is ("InvalidInput:"
          & Input_Names (I + (if Op in ML .. MM then 3 else 0)));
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
      procedure Require (P : Boolean);
      procedure Require (P : Boolean) is
      begin
         Assert (P, "division property");
      end Require;
      procedure Call
        (Op      : Operation;
         Sig     : Signature;
         A, B, C : Element;
         V       : in out Element;
         E       : out Error);
      procedure Check_Row
        (Table        : Fixture.Table;
         Row          : Fixture.Field_Vectors.Vector;
         Op           : Operation;
         Exact        : Boolean;
         Seen, Errors : in out Counts);
      procedure Replay_File (Path : String; Exact : Boolean);
      procedure Identities;
      procedure Brackets;
      procedure Checks;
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
         --  Given nonzero elements, when inverted or divided, then products recover them.
         for S of Set loop
            for Seed in 0 .. 4 loop
               declare
                  A, B, V, P : Element (0 .. Dim (S) - 1);
               begin
                  for I in A'Range loop
                     A (I) := Real ((I + Seed) mod 7 - 3) / 8.0;
                     B (I) := Real ((I + Seed + 1) mod 7 - 3) / 8.0;
                  end loop;
                  A (0) := 4.0;
                  B (0) := 2.0;
                  for Op in Inv .. Left_Q loop
                     if Op = Inv then
                        D.Inverse (S, A, V, E);
                     else
                        Call (Op, S, A, B, A, V, E);
                     end if;
                     Require (E.Kind = No_Error);
                     for Left in Boolean loop
                        if Left then
                           D.C.Mul (S, (if Op = Inv then A else B), V, P, E);
                        else
                           D.C.Mul (S, V, (if Op = Inv then A else B), P, E);
                        end if;
                        if Op = Inv
                          or else (S = Octonion and Left = (Op = Left_Q))
                        then
                           Require (E.Kind = No_Error);
                           Require
                             (for all I in P'Range =>
                                R.Accepts
                                  (P (I),
                                   (if Op /= Inv
                                    then Long_Float (A (I))
                                    elsif I = 0
                                    then 1.0
                                    else 0.0),
                                   64.0,
                                   4.0));
                        end if;
                     end loop;
                  end loop;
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
         --  Given alternative algebras, when brackets run, then their identities hold.
         for S of Set loop
            declare
               A, B, C, V, W : Element (0 .. Dim (S) - 1);
            begin
               for I in A'Range loop
                  A (I) := Real (I - 2);
                  B (I) := Real (((I - 2)**2 + 3) mod 7 - 3);
                  C (I) := Real ((3 * (I - 2) + 1) rem 5 - 2);
               end loop;
               D.Commutator (S, A, B, V, E);
               Require (E.Kind = No_Error);
               D.Commutator (S, B, A, W, E);
               Require (E.Kind = No_Error);
               Require
                 (for all I in V'Range =>
                    R.Same_Bits (V (I), -W (I))
                    or else R.Within (Long_Float (abs (V (I) + W (I))), 0.0));
               Require
                 (Dim (S) > 2
                  or else (for all X of V =>
                             R.Within (Long_Float (abs X), 0.0)));
               for Repeat in Boolean loop
                  D.Associator (S, A, (if Repeat then A else B), B, V, E);
                  Require (E.Kind = No_Error);
                  Require
                    ((not Repeat and Dim (S) > 4)
                     or else (for all X of V =>
                                R.Within (Long_Float (abs X), 0.0)));
               end loop;
            end;
         end loop;
      end Brackets;
      procedure Checks is
         S   : constant Signature := Ricemath_Algebras.Signatures.Real;
         E   : Error;
         V   : Element (1 .. 9) := [others => 7.0];
         One : constant Element := [1.0];
      begin
         --  Given bad arguments, when called, then input errors precede output errors.
         for Op in Operation loop
            for Nan in Boolean loop
               declare
                  Bad : constant Element :=
                    (if Nan then [Real (Fixture.Parse_Float ("nan"))] else []);
               begin
                  for I in
                    1 .. (if Op = Inv then 1 elsif Op <= Comm then 2 else 3)
                  loop
                     Call
                       (Op,
                        S,
                        (if I = 1 then Bad else One),
                        (if I <= 2 then Bad else One),
                        Bad,
                        V (1 .. 0),
                        E);
                     Require (Matches (Bad_Name (Op, I), E));
                     Require
                       (not Nan
                        or else E.Reason.all
                                = "a coefficient is NaN or infinite");
                  end loop;
               end;
            end loop;
            Call (Op, S, One, One, One, V (1 .. 0), E);
            Require (Matches ("InvalidInput:out", E));
            Call (Op, S, One, One, One, V, E);
            Require (E.Kind = No_Error and then R.Same_Bits (V (2), 7.0));
         end loop;
         D.Inverse (Complex, [Real'Last / 4.0, Real'Last / 4.0], V, E);
         Require (E.Kind = No_Error and then V (1) > 0.0 and then V (2) < 0.0);
         D.Inverse (Split_Complex, [1.0, 1.0], V, E);
         Require
           (E.Kind = No_Value
            and then E.No_Value_Reason.all = "the norm is 0");
         D.Inverse (Complex, [0.0, 0.0], V, E);
         Require
           (E.Kind = No_Value
            and then E.No_Value_Reason.all = "the element is 0");
         for Op in Comm .. MM loop
            Call (Op, Complex, [Real'Last, 1.0], [2.0, 1.0], [2.0, 1.0], V, E);
            Require
              (E.Kind = No_Value
               and then E.No_Value_Reason.all = Overflow_Reason);
         end loop;
      end Checks;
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
   end Check_All;
   procedure Check32 is new Check_All (Float, D32);
   procedure Check64 is new Check_All (Long_Float, D64);
   overriding
   procedure Register_Tests (T : in out Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Check32'Access, "division f32 fixtures and units");
      Register_Routine (T, Check64'Access, "division f64 fixtures and units");
   end Register_Tests;
   overriding
   function Name (T : Test_Case) return AUnit.Message_String
   is (AUnit.Format ("Division"));
end Division_Tests;
