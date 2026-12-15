with AUnit.Assertions;             use AUnit.Assertions;
with Fixture;
with Replay;
with Ricemath_Algebras.Division;
with Ricemath_Algebras.Errors;     use Ricemath_Algebras.Errors;
with Ricemath_Algebras.Signatures; use Ricemath_Algebras.Signatures;

package body Division_Tests is
   package D32 is new Ricemath_Algebras.Division (Float);
   package D64 is new Ricemath_Algebras.Division (Long_Float);
   generic
      type Real is digits <>;
      with package D is new Ricemath_Algebras.Division (Real);
   procedure Check_All (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Check_All (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      package R is new Replay (Real);
      subtype Element is D.Element;
      type Operation is (Inv, Right_Q, Left_Q, Comm, Assoc, ML, MR, MM);
      function Matches (S : String; E : Error) return Boolean
      renames R.Matches;
      function Values is new R.Values (Element);
      Input_Names : constant String := "abcxyz";
      function Bad_Name (Op : Operation; I : Positive) return String
      is ("InvalidInput:"
          & Input_Names (I + (if Op in ML .. MM then 3 else 0)));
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
      function Selected (Name : String) return Boolean
      is (Name
          in "inverse"
           | "div_right"
           | "div_left"
           | "commutator"
           | "associator"
           | "moufang_left"
           | "moufang_right"
           | "moufang_middle");
      procedure Evaluate
        (Name : String;
         Sig  : Signature;
         Args : Fixture.Field_Vectors.Vector;
         V    : in out Element;
         N    : in out Natural;
         E    : out Error);
      procedure Evaluate
        (Name : String;
         Sig  : Signature;
         Args : Fixture.Field_Vectors.Vector;
         V    : in out Element;
         N    : in out Natural;
         E    : out Error)
      is
         pragma Unreferenced (N);
         Op : constant Operation :=
           (if Name = "inverse"
            then Inv
            elsif Name = "div_right"
            then Right_Q
            elsif Name = "div_left"
            then Left_Q
            elsif Name = "commutator"
            then Comm
            elsif Name = "associator"
            then Assoc
            elsif Name = "moufang_left"
            then ML
            elsif Name = "moufang_right"
            then MR
            else MM);
         A  : constant Element := Values (Args (1));
      begin
         Call
           (Op,
            Sig,
            A,
            (if Args.Last_Index >= 2 then Values (Args (2)) else A),
            (if Args.Last_Index >= 3 then Values (Args (3)) else A),
            V,
            E);
      end Evaluate;
      procedure Replay_File is new R.Fixtures (Element, Selected, Evaluate);
      procedure Identities is
         type Sigs is array (Positive range <>) of Signature;
         Set : constant Sigs :=
           [Quaternion, Octonion, Split_Quaternion, Sedenion];
         E   : Error;
      begin
         --  Given nonzero inputs, when divided, then products recover them.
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
         --  Given alternative algebras, when brackets run, then identities hold.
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
         --  Given bad inputs, when called, then input errors come first.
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
      Replay_File ("tests/fixtures/exact.tsv", 78, True);
      Replay_File ("tests/data/moufang.tsv", 33, True);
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
