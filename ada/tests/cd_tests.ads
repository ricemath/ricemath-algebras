with AUnit.Test_Cases;

package Cd_Tests
  with
    SPARK_Mode => Off
    --  The tests use access values and float arithmetic.
is

   type Test_Case is new AUnit.Test_Cases.Test_Case with null record;

   procedure Test_Replay_F64 (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Replay_F32 (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Replay_Basis (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Quaternion_Units
     (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Octonion_Units
     (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Products (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Errors (T : in out AUnit.Test_Cases.Test_Case'Class);

   overriding
   procedure Register_Tests (T : in out Test_Case);
   overriding
   function Name (T : Test_Case) return AUnit.Message_String;

end Cd_Tests;
