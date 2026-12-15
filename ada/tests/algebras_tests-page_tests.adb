with Algebras_Example;

separate (Algebras_Tests)
procedure Page_Tests (T : in out AUnit.Test_Cases.Test_Case'Class) is
   pragma Unreferenced (T);
   use Ada.Text_IO;
   Doc, Actual : File_Type;
   Line        : Natural := 0;
   function Next return String;
   procedure Check_Block (Marker, Path : String);
   function Next return String is
   begin
      Line := Line + 1;
      return Get_Line (Doc);
   end Next;
   procedure Check_Block (Marker, Path : String) is
   begin
      Open (Doc, In_File, "docs/ada.md");
      Line := 0;
      while not End_Of_File (Doc) loop
         exit when Next = Marker;
      end loop;
      Assert (not End_Of_File (Doc), "missing " & Marker);
      Open (Actual, In_File, Path);
      while not End_Of_File (Actual) loop
         declare
            Expected : constant String := Next;
            Got      : constant String := Get_Line (Actual);
         begin
            Assert (Expected = Got, "docs/ada.md: line" & Line'Image);
         end;
      end loop;
      Assert (Next = "```", "docs/ada.md: line" & Line'Image);
      Close (Actual);
      Close (Doc);
   end Check_Block;
begin
   --  Given the page, when the example runs, then code and output match.
   Check_Block ("```ada", "ada/examples/algebras_example.adb");
   Create (Actual, Out_File, "target/ada/example-output.txt");
   Set_Output (Actual);
   Algebras_Example;
   Set_Output (Standard_Output);
   Close (Actual);
   Check_Block ("```text", "target/ada/example-output.txt");
exception
   when others =>
      Set_Output (Standard_Output);
      if Is_Open (Actual) then
         Close (Actual);
      end if;
      if Is_Open (Doc) then
         Close (Doc);
      end if;
      raise;
end Page_Tests;
