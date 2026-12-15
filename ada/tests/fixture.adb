with Ada.Characters.Handling;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with Ada.Unchecked_Conversion;

package body Fixture is

   function Image (N : Natural) return String
   is (Ada.Strings.Fixed.Trim (Natural'Image (N), Ada.Strings.Left));

   function Split (Line : String; Sep : Character) return Field_Vectors.Vector
   is
      Result : Field_Vectors.Vector;
      First  : Positive := Line'First;
   begin
      for I in Line'Range loop
         if Line (I) = Sep then
            Result.Append (Line (First .. I - 1));
            First := I + 1;
         end if;
      end loop;
      Result.Append (Line (First .. Line'Last));
      return Result;
   end Split;

   function Strip_CR (Line : String) return String
   is (if Line'Length > 0 and then Line (Line'Last) = ASCII.CR
       then Line (Line'First .. Line'Last - 1)
       else Line);

   function Read (Path : String) return Table is
      File   : Ada.Text_IO.File_Type;
      Result : Table;
      Number : Natural := 0;
      Fail   : constant String := "fixture " & Path;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         Number := Number + 1;
         declare
            Line : constant String := Strip_CR (Ada.Text_IO.Get_Line (File));
         begin
            if Line'Length > 0 and then Line (Line'First) = '#' then
               null;
            elsif Result.Columns.Is_Empty then
               if Line'Length = 0 then
                  Ada.Text_IO.Close (File);
                  raise Fixture_Error with Fail & ": missing header";
               end if;
               Result.Columns := Split (Line, ASCII.HT);
            else
               declare
                  Row : constant Field_Vectors.Vector :=
                    Split (Line, ASCII.HT);
               begin
                  if Natural (Row.Length) /= Natural (Result.Columns.Length)
                  then
                     Ada.Text_IO.Close (File);
                     raise Fixture_Error
                       with
                         Fail
                         & " line "
                         & Image (Number)
                         & ": got "
                         & Image (Natural (Row.Length))
                         & " fields, want "
                         & Image (Natural (Result.Columns.Length));
                  end if;
                  Result.Rows.Append (Row);
               end;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      if Result.Columns.Is_Empty then
         raise Fixture_Error with Fail & ": missing header";
      end if;
      return Result;
   end Read;

   function Col (T : Table; Name : String) return Natural is
   begin
      for I in 1 .. Natural (T.Columns.Length) loop
         if T.Columns (I) = Name then
            return I;
         end if;
      end loop;
      return 0;
   end Col;

   function Bits_To_Long_Float
     (Bits : Interfaces.Unsigned_64) return Long_Float
   is
      function Convert is new
        Ada.Unchecked_Conversion (Interfaces.Unsigned_64, Long_Float);
   begin
      return Convert (Bits);
   end Bits_To_Long_Float;

   function Parse_Float (Field : String) return Long_Float is
      Lower : constant String := Ada.Characters.Handling.To_Lower (Field);
   begin
      if Lower = "nan" then
         return Bits_To_Long_Float (16#7FF8_0000_0000_0000#);
      elsif Lower = "inf" or else Lower = "+inf" then
         return Bits_To_Long_Float (16#7FF0_0000_0000_0000#);
      elsif Lower = "-inf" then
         return Bits_To_Long_Float (16#FFF0_0000_0000_0000#);
      end if;
      return Long_Float'Value (Field);
   exception
      when Constraint_Error =>
         raise Fixture_Error with "fixture float """ & Field & """";
   end Parse_Float;

end Fixture;
