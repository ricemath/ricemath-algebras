--  Reader for the .tsv fixture files of tests/fixtures/.
--  Same rules as tests/common/ and the Go reader: lines that start with
--  '#' are comments, the first other line holds the column names, and every
--  row has as many fields as the header.

with Ada.Containers.Indefinite_Vectors;
with Ada.Containers.Vectors;
with Interfaces;

package Fixture
  with
    SPARK_Mode => Off
    --  The reader uses access values and float representations.
is

   Fixture_Error : exception;
   --  The message names the file and the line.

   package Field_Vectors is new
     Ada.Containers.Indefinite_Vectors (Positive, String);
   package Row_Vectors is new
     Ada.Containers.Vectors
       (Positive,
        Field_Vectors.Vector,
        Field_Vectors."=");

   type Table is record
      Columns : Field_Vectors.Vector;
      Rows    : Row_Vectors.Vector;
   end record;

   function Read (Path : String) return Table;
   --  Raises Fixture_Error on a missing header or a row of a wrong width.

   function Col (T : Table; Name : String) return Natural;
   --  The index of the column, or 0 when it is absent.

   function Split (Line : String; Sep : Character) return Field_Vectors.Vector;

   function Is_Absent (Field : String) return Boolean
   is (Field = "-");
   --  An empty field of the fixture is written "-".

   function Bits_To_Long_Float
     (Bits : Interfaces.Unsigned_64) return Long_Float;
   --  The Long_Float with the given 64 bits.

   function Parse_Float (Field : String) return Long_Float;
   --  Decimal text, "nan", "inf", "-inf" and "+inf".
   --  Raises Fixture_Error on other text.

end Fixture;
