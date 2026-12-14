with AUnit.Test_Cases;

package Fixture_Tests
  with
    SPARK_Mode => Off
    --  The tests use access values and float arithmetic.
is

   type Test_Case is new AUnit.Test_Cases.Test_Case with null record;

   procedure Test_Row_Counts (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Bad_Row (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Floats (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Replay (T : in out AUnit.Test_Cases.Test_Case'Class);

   overriding
   procedure Register_Tests (T : in out Test_Case);
   overriding
   function Name (T : Test_Case) return AUnit.Message_String;

end Fixture_Tests;
