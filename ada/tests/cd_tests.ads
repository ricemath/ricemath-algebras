with Ricemath_Algebras.Cd;
with Ricemath_Algebras.Errors;
with Ricemath_Algebras.Signatures;
with AUnit.Test_Cases;

package Cd_Tests
  with
    SPARK_Mode => Off
    --  The tests use access values and float arithmetic.
is
   type Test_Case is new AUnit.Test_Cases.Test_Case with null record;
   overriding
   procedure Register_Tests (T : in out Test_Case);
   overriding
   function Name (T : Test_Case) return AUnit.Message_String;
   generic
      type Real is digits <>;
      with package C is new Ricemath_Algebras.Cd (Real);
      with
        procedure Extra
          (Name        : String;
           Sig         : Ricemath_Algebras.Signatures.Signature;
           A, B, Third : C.Element;
           V           : in out C.Element;
           E           : out Ricemath_Algebras.Errors.Error) is null;
      Division_Mode : Boolean := False;
   procedure Run (T : in out AUnit.Test_Cases.Test_Case'Class);
end Cd_Tests;
