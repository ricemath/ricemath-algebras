with Algebras_Tests;
with Fixture_Tests;
with Cd_Tests;
with Division_Tests;

package body Algebras_Suite is

   Result : aliased AUnit.Test_Suites.Test_Suite;
   Cases  : aliased Algebras_Tests.Test_Case;
   Fixed  : aliased Fixture_Tests.Test_Case;
   Cdc    : aliased Cd_Tests.Test_Case;

   Divs   : aliased Division_Tests.Test_Case;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
   begin
      Result.Add_Test (Cases'Access);
      Result.Add_Test (Fixed'Access);
      Result.Add_Test (Cdc'Access);
      Result.Add_Test (Divs'Access);
      return Result'Access;
   end Suite;

end Algebras_Suite;
