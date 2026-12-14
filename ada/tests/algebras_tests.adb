with AUnit.Assertions;
with AUnit.Test_Cases;
with Ricemath_Algebras;            use Ricemath_Algebras;
with Ricemath_Algebras.Errors;     use Ricemath_Algebras.Errors;
with Ricemath_Algebras.Signatures; use Ricemath_Algebras.Signatures;
with Ricemath_Algebras.Float_Types;
with Ricemath_Algebras.Long_Float_Types;

package body Algebras_Tests is

   use AUnit.Assertions;

   --  The version of Cargo.toml (also checked by the gate).
   Cargo_Version : constant String := "0.1.1";

   procedure Test_Version (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert (Version = Cargo_Version, "Version differs from Cargo.toml");
   end Test_Version;

   Name_Gammas  : aliased constant String := "gammas";
   Reason_Count : aliased constant String := "at most MAX_LEVELS (6) values";
   Reason_Value : aliased constant String := "each value must be -1, 0 or 1";
   Name_Levels  : aliased constant String := "levels";
   Reason_Level : aliased constant String := "at most MAX_LEVELS (6)";

   procedure Test_Error_Texts (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert
        (Display (Invalid (Name_Gammas'Access, Reason_Count'Access))
         = "invalid input gammas: at most MAX_LEVELS (6) values",
         "invalid input text, count");
      Assert
        (Display (Invalid (Name_Gammas'Access, Reason_Value'Access))
         = "invalid input gammas: each value must be -1, 0 or 1",
         "invalid input text, value");
      Assert
        (Display (Invalid (Name_Levels'Access, Reason_Level'Access))
         = "invalid input levels: at most MAX_LEVELS (6)",
         "invalid input text, levels");
      Assert
        (Display (Overflow) = "no value: the result or an intermediate "
         & "value does not fit the scalar type",
         "no value text");
   end Test_Error_Texts;

   procedure Test_Constants (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert (Max_Levels = 6 and then Max_Dim = 64, "MAX_LEVELS, MAX_DIM");
      Assert (Dim (Real) = 1 and then Dim (Complex) = 2
              and then Dim (Quaternion) = 4 and then Dim (Octonion) = 8
              and then Dim (Sedenion) = 16 and then Dim (Dual) = 2,
              "dimensions");
      Assert (Split_Complex.Gammas (1) = 1, "split complex gamma");
      Assert (Split_Quaternion.Gammas (1 .. 2) = (-1, 1), "split quaternion");
      Assert (Split_Octonion.Gammas (1 .. 3) = (-1, -1, 1), "split octonion");
      Assert (Sedenion.Gammas (1 .. 4) = (-1, -1, -1, -1), "sedenion");
      Assert (Dual.Gammas (1) = 0 and then Dual.Levels = 1, "dual");
   end Test_Constants;

   procedure Test_Float (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert (Ricemath_Algebras.Float_Types.From_C64 (0.5) = 0.5,
              "Float, exact constant");
      Assert (Ricemath_Algebras.Long_Float_Types.From_C64 (0.1) = 0.1,
              "Long_Float, same bits");
      Assert (Ricemath_Algebras.Float_Types.From_C64 (0.1) = Float (0.1),
              "Float rounds a Long_Float once");
   end Test_Float;

   overriding procedure Register_Tests (T : in out Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Test_Version'Access, "Version equals Cargo.toml");
      Register_Routine (T, Test_Error_Texts'Access, "Error texts");
      Register_Routine (T, Test_Constants'Access, "Public constants");
      Register_Routine (T, Test_Float'Access, "Float and Long_Float");
   end Register_Tests;

   overriding function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Algebras");
   end Name;

end Algebras_Tests;
