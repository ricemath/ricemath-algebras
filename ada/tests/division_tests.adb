with Cd_Tests;
with Ricemath_Algebras.Division;
with Ricemath_Algebras.Errors;     use Ricemath_Algebras.Errors;
with Ricemath_Algebras.Signatures; use Ricemath_Algebras.Signatures;

package body Division_Tests is
   package D32 is new Ricemath_Algebras.Division (Float);
   package D64 is new Ricemath_Algebras.Division (Long_Float);
   generic
      type Real is digits <>;
      with package D is new Ricemath_Algebras.Division (Real);
   procedure Check_All (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Check_All (T : in out AUnit.Test_Cases.Test_Case'Class) is
      subtype Vec is D.Element;
      subtype Sig is Signature;
      procedure Evaluate
        (F : String; S : Sig; A, B, C : Vec; V : in out Vec; E : out Error);
      procedure Evaluate
        (F : String; S : Sig; A, B, C : Vec; V : in out Vec; E : out Error) is
      begin
         if F = "inverse" then
            D.Inverse (S, A, V, E);
         elsif F = "div_right" then
            D.Div_Right (S, A, B, V, E);
         elsif F = "div_left" then
            D.Div_Left (S, A, B, V, E);
         elsif F = "commutator" then
            D.Commutator (S, A, B, V, E);
         elsif F = "associator" then
            D.Associator (S, A, B, C, V, E);
         elsif F = "moufang_left" then
            D.Moufang_Left (S, A, B, C, V, E);
         elsif F = "moufang_right" then
            D.Moufang_Right (S, A, B, C, V, E);
         else
            D.Moufang_Middle (S, A, B, C, V, E);
         end if;
      end Evaluate;
      procedure Run is new Cd_Tests.Run (Real, D.C, Evaluate, True);
   begin
      --  Given division rows, when replayed, then values and errors pass.
      Run (T);
   end Check_All;
   procedure Check32 is new Check_All (Float, D32);
   procedure Check64 is new Check_All (Long_Float, D64);
   overriding
   procedure Register_Tests (T : in out Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Check32'Access, "division f32 fixtures and units");
      Register_Routine (T, Check64'Access, "division f64 fixtures and units");
   end Register_Tests;
   overriding
   function Name (T : Test_Case) return AUnit.Message_String
   is (AUnit.Format ("Division"));
end Division_Tests;
