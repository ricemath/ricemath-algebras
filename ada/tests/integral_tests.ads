with AUnit.Test_Cases;

package Integral_Tests
  with
    SPARK_Mode => Off
    --  The tests use access values and exact fractions.
is
   type Test_Case is new AUnit.Test_Cases.Test_Case with null record;
   overriding
   procedure Register_Tests (T : in out Test_Case);
   overriding
   function Name (T : Test_Case) return AUnit.Message_String;
end Integral_Tests;
