with AUnit.Test_Cases;

package Uncertain_Division_Tests
  with
    SPARK_Mode => Off
    --  The tests use error text access values.
is
   type Test_Case is new AUnit.Test_Cases.Test_Case with null record;
   overriding
   procedure Register_Tests (T : in out Test_Case);
   overriding
   function Name (T : Test_Case) return AUnit.Message_String;
end Uncertain_Division_Tests;
