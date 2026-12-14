with AUnit.Test_Cases;

package Algebras_Tests
  with
    SPARK_Mode => Off
    --  The tests use access values and float arithmetic.
is

   type Test_Case is new AUnit.Test_Cases.Test_Case with null record;

   --  One procedure for each test of the case.
   procedure Test_Version (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Error_Texts (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Constants (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Float_Helpers (T : in out AUnit.Test_Cases.Test_Case'Class);

   procedure Test_Float (T : in out AUnit.Test_Cases.Test_Case'Class);

   overriding
   procedure Register_Tests (T : in out Test_Case);
   overriding
   function Name (T : Test_Case) return AUnit.Message_String;

end Algebras_Tests;
