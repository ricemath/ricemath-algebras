with Algebras_Tests;
with Fixture_Tests;
with Cd_Tests;
with Division_Tests;
with Exact_Tests;
with Exact_Division_Tests;
with Uncertain_Division_Tests;
with Rotation_Tests;
with Interval_Tests;
with Integral_Tests;
with Symmetry_Tests;
with Large_Tests;

package body Algebras_Suite is

   Result : aliased AUnit.Test_Suites.Test_Suite;
   Cases  : aliased Algebras_Tests.Test_Case;
   Fixed  : aliased Fixture_Tests.Test_Case;
   Cdc    : aliased Cd_Tests.Test_Case;

   Divs : aliased Division_Tests.Test_Case;
   Exct : aliased Exact_Tests.Test_Case;
   Exdv : aliased Exact_Division_Tests.Test_Case;
   Udiv : aliased Uncertain_Division_Tests.Test_Case;
   Rots : aliased Rotation_Tests.Test_Case;
   Ivls : aliased Interval_Tests.Test_Case;
   Ints : aliased Integral_Tests.Test_Case;
   Symm : aliased Symmetry_Tests.Test_Case;
   Lrgs : aliased Large_Tests.Test_Case;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
   begin
      Result.Add_Test (Cases'Access);
      Result.Add_Test (Fixed'Access);
      Result.Add_Test (Cdc'Access);
      Result.Add_Test (Divs'Access);
      Result.Add_Test (Exct'Access);
      Result.Add_Test (Exdv'Access);
      Result.Add_Test (Udiv'Access);
      Result.Add_Test (Rots'Access);
      Result.Add_Test (Ivls'Access);
      Result.Add_Test (Ints'Access);
      Result.Add_Test (Symm'Access);
      Result.Add_Test (Lrgs'Access);
      return Result'Access;
   end Suite;

end Algebras_Suite;
