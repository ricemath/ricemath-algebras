with Ada.Exceptions;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with AUnit.Assertions;
with Fixture;
with Replay;

package body Fixture_Tests is

   use AUnit.Assertions;

   package Replay_Long is new Replay (Long_Float);
   package Replay_Short is new Replay (Float);

   --  The gate runs from the repository root.
   Dir : constant String := "tests/fixtures/";

   procedure Check_Count (Name : String; Want : Natural);

   procedure Check_Count (Name : String; Want : Natural) is
      Table : constant Fixture.Table := Fixture.Read (Dir & Name);
   begin
      Assert (Natural (Table.Rows.Length) = Want, Name & ": row count");
      Assert (Fixture.Col (Table, "function") = 1, Name & ": column");
      Assert (Fixture.Col (Table, "no such column") = 0, Name & ": absent");
   end Check_Count;

   procedure Test_Row_Counts (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      --  The counts of the Go reader (go/internal/fixture) for the same files.
      Check_Count ("exact.tsv", 1387);
      Check_Count ("values.tsv", 982);
      Check_Count ("values_f32.tsv", 971);
   end Test_Row_Counts;

   procedure Test_Bad_Row (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Path : constant String := "target/ada/tests/bad_row.tsv";
      File : Ada.Text_IO.File_Type;
      Seen : Boolean := False;
   begin
      Ada.Text_IO.Create (File, Ada.Text_IO.Out_File, Path);
      Ada.Text_IO.Put_Line (File, "# comment");
      Ada.Text_IO.Put_Line (File, "a" & ASCII.HT & "b");
      Ada.Text_IO.Put_Line (File, "1" & ASCII.HT & "2");
      Ada.Text_IO.Put_Line (File, "3");
      Ada.Text_IO.Close (File);
      declare
         Unused : Fixture.Table;
      begin
         Unused := Fixture.Read (Path);
      exception
         when E : Fixture.Fixture_Error =>
            Seen := True;
            Assert
              (Ada.Strings.Fixed.Index
                 (Ada.Exceptions.Exception_Message (E), "line 4: got 1")
               > 0,
               "the error names the line");
      end;
      Assert (Seen, "a bad row raises an error");
   end Test_Bad_Row;

   procedure Test_Floats (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Inf : constant Long_Float := Fixture.Parse_Float ("inf");
      Nan : constant Long_Float := Fixture.Parse_Float ("nan");
   begin
      Assert
        (Replay_Long.Same_Bits (Fixture.Parse_Float ("-1.5"), -1.5),
         "decimal");
      Assert (Inf > Long_Float'Last, "inf");
      Assert (Fixture.Parse_Float ("-inf") < -Long_Float'Last, "-inf");
      Assert (Nan /= Nan, "nan");
      Assert (Fixture.Is_Absent ("-"), "absent field");
      Assert (Natural (Fixture.Split ("a;b;;c", ';').Length) = 4, "split");
      begin
         Assert
           (Replay_Long.Same_Bits (Fixture.Parse_Float ("x1"), 0.0),
            "unreachable");
      exception
         when Fixture.Fixture_Error =>
            null;
      end;
   end Test_Floats;

   procedure Test_Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Nan : constant Long_Float := Fixture.Parse_Float ("nan");
   begin
      Assert (Replay_Long.Accepts (1.0, 1.0, 0.0, 1.0), "equal bits");
      Assert (Replay_Long.Accepts (Nan, Nan, 0.0, 1.0), "NaN with NaN");
      Assert (not Replay_Long.Accepts (Nan, 1.0, 1.0E6, 1.0), "NaN fails");
      Assert
        (Replay_Long.Accepts (1.0 + Long_Float'Epsilon, 1.0, 2.0, 1.0),
         "inside the bound");
      Assert
        (not Replay_Long.Accepts
               (1.0 + 4.0 * Long_Float'Epsilon, 1.0, 2.0, 1.0),
         "outside the bound");
      Assert
        (not Replay_Short.Accepts (1.0, 1.0 + 2.0**(-25), 0.0, 1.0),
         "the Float oracle stays binary64");
      Assert (not Replay_Short.Accepts (1.0, 1.0 + 1.0E-3, 4.0, 1.0), "Float");
   end Test_Replay;

   overriding
   procedure Register_Tests (T : in out Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Test_Row_Counts'Access, "Fixture row counts");
      Register_Routine (T, Test_Bad_Row'Access, "Bad row names the line");
      Register_Routine (T, Test_Floats'Access, "Fixture floats");
      Register_Routine (T, Test_Replay'Access, "Replay comparison");
   end Register_Tests;

   overriding
   function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Fixture");
   end Name;

end Fixture_Tests;
