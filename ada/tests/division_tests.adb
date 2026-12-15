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
      function Values is new R.Values (Element);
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
         A      : constant Element := Values (Args (1));
         B      : constant Element :=
           (if Args.Last_Index >= 2 then Values (Args (2)) else A);
         C      : constant Element :=
           (if Args.Last_Index >= 3 then Values (Args (3)) else A);
         P      : Element (1 .. Dim (Sig));
         Status : Error;
      begin
         if Name = "inverse" then
            D.Inverse (Sig, A, V, E);
            if E.Kind = No_Error then
               for Left in Boolean loop
                  D.C.Mul
                    (Sig,
                     (if Left then A else V (1 .. Dim (Sig))),
                     (if Left then V (1 .. Dim (Sig)) else A),
                     P,
                     Status);
                  Assert (Status.Kind = No_Error, "inverse product");
                  Assert
                    ((for all I in P'Range =>
                        R.Accepts
                          (P (I), (if I = 1 then 1.0 else 0.0), 128.0, 1.0)),
                     "inverse identity");
               end loop;
            end if;
         elsif Name = "div_right" then
            D.Div_Right (Sig, A, B, V, E);
         elsif Name = "div_left" then
            D.Div_Left (Sig, A, B, V, E);
         elsif Name = "commutator" then
            D.Commutator (Sig, A, B, V, E);
         elsif Name = "associator" then
            D.Associator (Sig, A, B, C, V, E);
         elsif Name = "moufang_left" then
            D.Moufang_Left (Sig, A, B, C, V, E);
         elsif Name = "moufang_right" then
            D.Moufang_Right (Sig, A, B, C, V, E);
         else
            D.Moufang_Middle (Sig, A, B, C, V, E);
         end if;
      end Evaluate;
      procedure Replay_File is new R.Fixtures (Element, Selected, Evaluate);
   begin
      --  Given division fixtures, when replayed, then values/errors pass.
      Replay_File
        ((if Real'Digits = Float'Digits
          then "tests/fixtures/values_f32.tsv"
          else "tests/fixtures/values.tsv"),
         (if Real'Digits = Float'Digits then 337 else 345));
      Replay_File ("tests/fixtures/exact.tsv", 78, True);
      Replay_File ("tests/data/moufang.tsv", 33, True);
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
