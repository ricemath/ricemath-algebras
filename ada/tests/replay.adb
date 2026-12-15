with Ada.Strings.Fixed;
with AUnit.Assertions; use AUnit.Assertions;
with Ada.Unchecked_Conversion;
with Interfaces;

package body Replay is

   type Bits_Type is array (1 .. Real'Size / 8) of Interfaces.Unsigned_8;

   function To_Bits is new Ada.Unchecked_Conversion (Real, Bits_Type);

   function Same_Bits (A, B : Real) return Boolean
   is (To_Bits (A) = To_Bits (B));

   function Within (Err, Bound : Long_Float) return Boolean
   is (Err <= Bound);
   --  A comparison with NaN is false.

   function Bound_Of (K, Scale : Long_Float) return Long_Float
   is (K * Long_Float (Real'Epsilon) * Scale);

   function Accepts (Got : Real; Want, K, Scale : Long_Float) return Boolean is
      function Long_Bits is new
        Ada.Unchecked_Conversion (Long_Float, Interfaces.Unsigned_64);
      use type Interfaces.Unsigned_64;
      Wide : constant Long_Float := Long_Float (Got);
   begin
      if Long_Bits (Wide) = Long_Bits (Want) then
         return True;
      end if;
      if Got /= Got or else Want /= Want then
         return False;
      end if;
      if Got > Real'Last
        or else Got < -Real'Last
        or else Want > Long_Float'Last
        or else Want < -Long_Float'Last
      then
         return False;
      end if;
      return Within (abs (Wide - Want), Bound_Of (K, Scale));
   end Accepts;

   function Signature_Of
     (S : String) return Ricemath_Algebras.Signatures.Signature
   is
      Sig : Ricemath_Algebras.Signatures.Signature := ([others => 0], 0);
   begin
      for P of
        Fixture.Split (S (Ada.Strings.Fixed.Index (S, ":") + 1 .. S'Last), ',')
      loop
         if P /= "" then
            Sig.Levels := Sig.Levels + 1;
            Sig.Gammas (Sig.Levels) := Integer'Value (P);
         end if;
      end loop;
      return Sig;
   end Signature_Of;
   function Matches
     (S : String; E : Ricemath_Algebras.Errors.Error) return Boolean
   is
      use Ricemath_Algebras.Errors;
   begin
      return
        (if S = "-"
         then E.Kind = No_Error
         elsif S = "NoValue"
         then E.Kind = No_Value
         else
           E.Kind = Invalid_Input and then S = "InvalidInput:" & E.Name.all);
   end Matches;
   function Values (S : String) return Element is
      Parts : constant Fixture.Field_Vectors.Vector := Fixture.Split (S, ';');
      V     : Element (1 .. Natural (Parts.Length));
   begin
      for I in V'Range loop
         V (I) := Real (Fixture.Parse_Float (Parts (I)));
      end loop;
      return V;
   end Values;
   procedure Fixtures
     (Path : String; Expected : Natural; Exact : Boolean := False)
   is
      use Ricemath_Algebras.Errors;
      use Ricemath_Algebras.Signatures;
      Table : constant Fixture.Table := Fixture.Read (Path);
      Seen  : Natural := 0;
      procedure Check_Row (Row : Fixture.Field_Vectors.Vector);
      procedure Check_Row (Row : Fixture.Field_Vectors.Vector) is
         function F (Name : String) return String
         is (Row (Fixture.Col (Table, Name)));
         function Num (Name : String; I : Positive := 1) return Long_Float
         is (Fixture.Parse_Float (Fixture.Split (F (Name), ';') (I)));
         Sig : constant Signature := Signature_Of (F ("sig"));
         V   : Element (1 .. 65) := [others => 99.0];
         N   : Natural := Dim (Sig);
         E   : Error;
      begin
         Evaluate
           (F ("function"), Sig, Fixture.Split (F ("args"), '|'), V, N, E);
         Assert (Matches (F ("error"), E), F ("case") & " error");
         if E.Kind /= No_Error then
            return;
         end if;
         Assert (Same_Bits (V (N + 1), 99.0), F ("case") & " tail");
         for I in 1 .. N loop
            declare
               O : constant Long_Float := Num ("o", I);
               B : constant Long_Float :=
                 (if Exact
                  then 0.0
                  else Bound_Of (Num ("k"), Num ("scale", I)));
            begin
               Assert
                 (Within (abs (Long_Float (V (I)) - O), B), F ("case") & " O");
               if F ("x") /= "-" then
                  Assert
                    (Within
                       (abs (Long_Float (V (I)) - Num ("x", I)),
                        B + abs (Num ("x", I) - O)),
                     F ("case") & " X");
               end if;
            end;
         end loop;
      end Check_Row;
   begin
      for Row of Table.Rows loop
         if Selected (Row (Fixture.Col (Table, "function")))
           and then (not Exact
                     or else Row (Fixture.Col (Table, "error")) /= "NoValue")
         then
            Check_Row (Row);
            Seen := Seen + 1;
         end if;
      end loop;
      Assert (Seen = Expected, Path & " row count");
   end Fixtures;
end Replay;
