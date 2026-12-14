with AUnit.Reporter.Text;
with AUnit.Run;
with Algebras_Suite;
with Ada.Command_Line;

procedure Run_Tests is
   function Runner is new
     AUnit.Run.Test_Runner_With_Status (Algebras_Suite.Suite);
   Reporter : AUnit.Reporter.Text.Text_Reporter;
   Status   : AUnit.Status;
   use type AUnit.Status;
begin
   Status := Runner (Reporter);
   if Status /= AUnit.Success then
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end if;
end Run_Tests;
