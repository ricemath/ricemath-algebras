with AUnit.Assertions;             use AUnit.Assertions;
with Fixture;
with Replay;
with Ricemath_Algebras.Cd;
with Ricemath_Algebras.Errors;     use Ricemath_Algebras.Errors;
with Ricemath_Algebras.Signatures; use Ricemath_Algebras.Signatures;

package body Cd_Tests is
   package C32 is new Ricemath_Algebras.Cd (Float);
   package C64 is new Ricemath_Algebras.Cd (Long_Float);
   generic
      type Real is digits <>;
      with package C is new Ricemath_Algebras.Cd (Real);
   procedure Check_All (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Check_All (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      package R is new Replay (Real);
      function Matches (S : String; E : Error) return Boolean
      renames R.Matches;
      function Values is new R.Values (C.Element);
      Float_Rows : Boolean := True;
      function Selected (Name : String) return Boolean
      is (Name = "basis_product"
          or else (Float_Rows and then Name in "mul" | "conj" | "norm"));
      procedure Evaluate
        (Name : String;
         Sig  : Signature;
         Args : Fixture.Field_Vectors.Vector;
         V    : in out C.Element;
         N    : in out Natural;
         E    : out Error);
      procedure Evaluate
        (Name : String;
         Sig  : Signature;
         Args : Fixture.Field_Vectors.Vector;
         V    : in out C.Element;
         N    : in out Natural;
         E    : out Error)
      is
         S : Integer;
         K : Natural;
      begin
         if Name = "basis_product" then
            C.Basis_Product
              (Sig,
               Integer'Value (Args (1)),
               Integer'Value (Args (2)),
               S,
               K,
               E);
            V (1 .. 2) := [Real (S), Real (K)];
            N := 2;
         elsif Name = "mul" then
            C.Mul (Sig, Values (Args (1)), Values (Args (2)), V, E);
         elsif Name = "conj" then
            C.Conj (Sig, Values (Args (1)), V, E);
         else
            C.Norm (Sig, Values (Args (1)), V (1), E);
            N := 1;
         end if;
      end Evaluate;
      procedure Replay_File is new R.Fixtures (C.Element, Selected, Evaluate);
      procedure Units;
      procedure Units is
         O : Signature renames Octonion;
         E : Error;
         V : C.Element (1 .. 5) := [others => 99.0];
         N : Real;
      begin
         for I in 1 .. 7 loop
            Assert (C.Sign (O, I, I) = -1, "square");
            Assert (C.Sign (O, 0, I) = 1, "left unit");
            Assert (C.Sign (O, I, 0) = 1, "right unit");
            for J in 1 .. 7 loop
               Assert
                 (I = J or else C.Sign (O, I, J) = -C.Sign (O, J, I),
                  "anticommute");
            end loop;
         end loop;
         C.Norm (Dual, [3.0, Real'Last], N, E);
         Assert (R.Same_Bits (N, 9.0), "zero weight");
         C.Mul (Complex, [0.0, 1.0], [0.0, 1.0], V, E);
         Assert
           (R.Same_Bits (V (1), -1.0) and then R.Same_Bits (V (2), 0.0),
            "f32 bits");
         C.Mul (Quaternion, [1.0, 2.0, 3.0], [1.0, 2.0, 3.0], V (1 .. 1), E);
         Assert (Matches ("InvalidInput:a", E), "argument order");
         C.Conj (Complex, [1.0, 2.0], V (1 .. 1), E);
         Assert (Matches ("InvalidInput:out", E), "conj short output");
         C.Mul (Complex, [1.0, 2.0], [1.0, 2.0], V (1 .. 1), E);
         Assert (Matches ("InvalidInput:out", E), "mul short output");
      end Units;
   begin
      --  Given CD fixtures, when replayed, then values and errors pass.
      Replay_File
        ((if Real'Digits = Float'Digits
          then "tests/fixtures/values_f32.tsv"
          else "tests/fixtures/values.tsv"),
         247);
      Float_Rows := False;
      Replay_File ("tests/fixtures/exact.tsv", 311, True);
      Units;
   end Check_All;
   procedure Check_F32 is new Check_All (Float, C32);
   procedure Check_F64 is new Check_All (Long_Float, C64);
   overriding
   procedure Register_Tests (T : in out Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Check_F32'Access, "cd f32 fixtures and units");
      Register_Routine (T, Check_F64'Access, "cd f64 fixtures and units");
   end Register_Tests;
   overriding
   function Name (T : Test_Case) return AUnit.Message_String
   is (AUnit.Format ("Cd"));
end Cd_Tests;
