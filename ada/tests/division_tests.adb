with Cd_Tests;
with AUnit.Assertions;             use AUnit.Assertions;
with Fixture;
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
      subtype Element is D.Element;
      function Values (Text : String) return Element;
      function Values (Text : String) return Element is
         Parts : constant Fixture.Field_Vectors.Vector :=
           Fixture.Split (Text, ';');
         V     : Element (1 .. Natural (Parts.Length));
      begin
         for I in V'Range loop
            V (I) := Real (Fixture.Parse_Float (Parts (I)));
         end loop;
         return V;
      end Values;
      procedure Evaluate
        (Name : String;
         Sig  : Signature;
         Args : Fixture.Field_Vectors.Vector;
         V    : in out Element;
         E    : out Error);
      procedure Evaluate
        (Name : String;
         Sig  : Signature;
         Args : Fixture.Field_Vectors.Vector;
         V    : in out Element;
         E    : out Error)
      is
         A : constant Element := Values (Args (1));
         B : constant Element :=
           (if Args.Last_Index >= 2 then Values (Args (2)) else A);
         C : constant Element :=
           (if Args.Last_Index >= 3 then Values (Args (3)) else A);
      begin
         if Name = "inverse" then
            D.Inverse (Sig, A, V, E);
         elsif Name = "div_right" then
            D.Div_Right (Sig, A, B, V, E);
         elsif Name = "div_left" then
            D.Div_Left (Sig, A, B, V, E);
         elsif Name = "commutator" then
            D.Commutator (Sig, A, B, V, E);
         elsif Name = "associator" then
            D.Associator (Sig, A, B, C, V, E);
         elsif Name = "moufang_left" then
            D.Moufang_Left (Sig, A, B, C, V, E);
         elsif Name = "moufang_right" then
            D.Moufang_Right (Sig, A, B, C, V, E);
         else
            D.Moufang_Middle (Sig, A, B, C, V, E);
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
