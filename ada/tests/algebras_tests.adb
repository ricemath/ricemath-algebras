with Ricemath_Algebras.Cd;
with Ricemath_Algebras.Exp_Log;
with Ricemath_Algebras.Matrix;
with Ricemath_Algebras.Dual;
with Ricemath_Algebras.Split_Complex;
with Ricemath_Algebras.Split_Quaternion;
with Ada.Text_IO;
with AUnit.Assertions;
with Replay;
with Fixture;
with Ricemath_Algebras;            use Ricemath_Algebras;
with Ricemath_Algebras.Errors;     use Ricemath_Algebras.Errors;
with Ricemath_Algebras.Signatures; use Ricemath_Algebras.Signatures;
with Ricemath_Algebras.Float_Types;
with Ricemath_Algebras.Long_Float_Types;

package body Algebras_Tests is

   use AUnit.Assertions;
   Dual             : Signature renames Ricemath_Algebras.Signatures.Dual;
   Split_Complex    : Signature renames
     Ricemath_Algebras.Signatures.Split_Complex;
   Split_Quaternion : Signature renames
     Ricemath_Algebras.Signatures.Split_Quaternion;
   package Dual32 is new Ricemath_Algebras.Dual (Float);
   package Dual64 is new Ricemath_Algebras.Dual (Long_Float);
   procedure Dual_Tests (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Dual_Tests (T : in out AUnit.Test_Cases.Test_Case'Class)
   is separate;

   package Cd32 is new Ricemath_Algebras.Cd (Float);
   package Cd64 is new Ricemath_Algebras.Cd (Long_Float);
   package SC32 is new Ricemath_Algebras.Split_Complex (Float);
   package SC64 is new Ricemath_Algebras.Split_Complex (Long_Float);
   package SQ32 is new Ricemath_Algebras.Split_Quaternion (Float);
   package SQ64 is new Ricemath_Algebras.Split_Quaternion (Long_Float);
   procedure Split_Tests (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Split_Tests (T : in out AUnit.Test_Cases.Test_Case'Class)
   is separate;

   package EL32 is new Ricemath_Algebras.Exp_Log (Float);
   package EL64 is new Ricemath_Algebras.Exp_Log (Long_Float);
   package MX32 is new Ricemath_Algebras.Matrix (Float);
   package MX64 is new Ricemath_Algebras.Matrix (Long_Float);
   generic
      type Real is digits <>;
      with package EL is new Ricemath_Algebras.Exp_Log (Real);
      with package MX is new Ricemath_Algebras.Matrix (Real);
   procedure Exp_Matrix_Tests (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Exp_Matrix_Tests (T : in out AUnit.Test_Cases.Test_Case'Class)
   is separate;
   procedure Exp_Matrix32 is new Exp_Matrix_Tests (Float, EL32, MX32);
   procedure Exp_Matrix64 is new Exp_Matrix_Tests (Long_Float, EL64, MX64);

   procedure Page_Tests (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Page_Tests (T : in out AUnit.Test_Cases.Test_Case'Class)
   is separate;

   function Cargo_Version return String;

   function Cargo_Version return String is
      --  The gate runs from the repository root.
      File : Ada.Text_IO.File_Type;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "Cargo.toml");
      loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if Line'Length > 11 and then Line (1 .. 11) = "version = """ then
               Ada.Text_IO.Close (File);
               return Line (12 .. Line'Last - 1);
            end if;
         end;
      end loop;
   end Cargo_Version;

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
        (Display (Overflow)
         = "no value: the result or an intermediate "
           & "value does not fit the scalar type",
         "no value text");
   end Test_Error_Texts;

   procedure Test_Constants (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      All_Standard : constant array (1 .. 5) of Signature :=
        [Real, Complex, Quaternion, Octonion, Sedenion];
   begin
      Assert (Integer'Image (Max_Levels) = " 6", "MAX_LEVELS");
      Assert (Integer'Image (Max_Dim) = " 64", "MAX_DIM");
      for S of All_Standard loop
         Assert (Dim (S) = 2**S.Levels, "dimension");
      end loop;
      Assert (Dim (Octonion) = 8, "octonion dimension");
      Assert (Dim (Dual) = 2, "dual dimension");
      Assert (Split_Complex.Gammas (1) = 1, "split complex gamma");
      Assert (Split_Quaternion.Gammas (1 .. 2) = [-1, 1], "split quat");
      Assert (Split_Octonion.Gammas (1 .. 3) = [-1, -1, 1], "split oct");
      Assert (Sedenion.Gammas (1 .. 4) = [-1, -1, -1, -1], "sedenion");
      Assert (Dual.Gammas (1) = 0 and then Dual.Levels = 1, "dual");
   end Test_Constants;

   procedure Test_Float (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert
        (Ricemath_Algebras.Float_Types.From_C64 (0.5) = 0.5,
         "Float, exact constant");
      Assert
        (Ricemath_Algebras.Long_Float_Types.From_C64 (0.1) = 0.1,
         "Long_Float, same bits");
      Assert
        (Ricemath_Algebras.Float_Types.From_C64 (0.1) = Float (0.1),
         "Float rounds a Long_Float once");
   end Test_Float;

   procedure Test_Float_Helpers (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      package F renames Ricemath_Algebras.Float_Types;
      package D renames Ricemath_Algebras.Long_Float_Types;
      package RF is new Replay (Float);
      package RD is new Replay (Long_Float);
      Inf : constant Long_Float := Fixture.Parse_Float ("inf");
      Nan : constant Long_Float := Fixture.Parse_Float ("nan");
   begin
      --  Given both float types, scaling and exponent use the Rust results.
      Assert (RF.Same_Bits (F.Scale2 (1.5, 3), 12.0), "Float scale2");
      Assert (RD.Same_Bits (D.Scale2 (1.5, 3), 12.0), "Long scale2");
      Assert (F.Exponent (12.0) = 3, "Float exponent");
      Assert (D.Exponent (12.0) = 3, "Long_Float exponent");
      Assert (F.Exponent (F.Min_Positive) = -126, "Float minimum");
      Assert (D.Exponent (D.Min_Positive) = -1022, "Long_Float minimum");
      Assert (F.Exponent (F.Scale2 (1.0, -149)) = -149, "Float subnormal");
      Assert
        (D.Exponent (D.Scale2 (1.0, -1074)) = -1074, "Long_Float subnormal");
      Assert
        (RF.Same_Bits (F.Scale2 (F.Min_Positive, 128), 4.0), "Float prescale");
      Assert
        (RD.Same_Bits (D.Scale2 (D.Min_Positive, 1024), 4.0), "Long prescale");
      Assert (RF.Same_Bits (F.Scale2 (-0.0, 2000), -0.0), "Float -zero");
      Assert (RD.Same_Bits (D.Scale2 (-0.0, -2000), -0.0), "Long -zero");
      Assert (RF.Same_Bits (F.Scale2 (1.0, -150), 0.0), "Float tie");
      Assert (RD.Same_Bits (D.Scale2 (1.0, -1075), 0.0), "Long tie");
      Assert (not F.Is_Finite (F.Scale2 (F.Max, 1)), "Float overflow");
      Assert (not D.Is_Finite (D.Scale2 (D.Max, 1)), "Long overflow");
      Assert (D.Exponent (0.0) = Integer'First, "zero exponent");
      Assert (D.Exponent (Inf) = Integer'Last, "infinite exponent");
      Assert (D.Exponent (Nan) = Integer'First, "NaN exponent");
      Assert (not D.Is_Finite (Nan), "NaN is not finite");
      Assert (not D.Is_Finite (Inf), "infinity is not finite");
      Assert (RF.Same_Bits (F.Abs_Value (-0.0), 0.0), "Float abs zero");
      Assert (RD.Same_Bits (D.Abs_Value (-0.0), 0.0), "Long abs zero");
      Assert (F.Is_Finite (F.Max), "Float finite");
      Assert (D.Is_Finite (D.Max), "Long_Float finite");
      Assert (RF.Same_Bits (F.Abs_Value (-2.0), 2.0), "Float abs");
      Assert (RD.Same_Bits (D.Abs_Value (-2.0), 2.0), "Long_Float abs");
      Assert (Integer'Image (F.Mantissa_Digits) = " 24", "Float digits");
      Assert (Integer'Image (D.Mantissa_Digits) = " 53", "Long digits");
   end Test_Float_Helpers;

   overriding
   procedure Register_Tests (T : in out Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Page_Tests'Access, "Ada page example");
      Register_Routine (T, Exp_Matrix32'Access, "exp and matrix f32");
      Register_Routine (T, Exp_Matrix64'Access, "exp and matrix f64");
      Register_Routine (T, Dual_Tests'Access, "dual fixtures and properties");
      Register_Routine (T, Split_Tests'Access, "split fixtures");
      Register_Routine (T, Test_Float_Helpers'Access, "Float helpers");
      Register_Routine (T, Test_Version'Access, "Version equals Cargo.toml");
      Register_Routine (T, Test_Error_Texts'Access, "Error texts");
      Register_Routine (T, Test_Constants'Access, "Public constants");
      Register_Routine (T, Test_Float'Access, "Float and Long_Float");
   end Register_Tests;

   overriding
   function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Algebras");
   end Name;

end Algebras_Tests;
