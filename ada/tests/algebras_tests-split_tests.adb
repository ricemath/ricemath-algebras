with Ada.Strings.Fixed;
with AUnit.Test_Cases;
with Fixture;
with Replay;
with Ricemath_Algebras.Properties;
with Ricemath_Algebras.Split_Complex;
with Ricemath_Algebras.Split_Quaternion;

separate (Algebras_Tests)
procedure Split_Tests (T : in out AUnit.Test_Cases.Test_Case'Class) is
   pragma Unreferenced (T);
   package P renames Ricemath_Algebras.Properties;
   --  Given a fixture signature "m:g1,g2", return the signature.
   function Sig_Of (Text : String) return Signature;
   function Sig_Of (Text : String) return Signature is
      Parts : constant Fixture.Field_Vectors.Vector :=
        Fixture.Split (Text, ':');
      Sg    : Signature :=
        (Gammas => [others => 0], Levels => Natural'Value (Parts (1)));
   begin
      if Natural (Parts.Length) > 1 and then Parts (2) /= "" then
         declare
            G : constant Fixture.Field_Vectors.Vector :=
              Fixture.Split (Parts (2), ',');
         begin
            for I in 1 .. Natural (G.Length) loop
               Sg.Gammas (I) := Integer'Value (G (I));
            end loop;
         end;
      end if;
      return Sg;
   end Sig_Of;
   function Err_Ok (Want : String; E : Error) return Boolean
   is (if Want = "NoValue"
       then E.Kind = No_Value
       else
         E.Kind = Invalid_Input and then Want = "InvalidInput:" & E.Name.all);
   function Starts (S, Prefix : String) return Boolean
   is (Ada.Strings.Fixed.Index (S, Prefix) = 1);

   generic
      type Real is digits <>;
      with package C is new Ricemath_Algebras.Cd (Real);
      with package SC is new Ricemath_Algebras.Split_Complex (Real);
      with package SQ is new Ricemath_Algebras.Split_Quaternion (Real);
   procedure Regression;
   procedure Regression is separate;

   generic
      type Real is digits <>;
      with package SC is new Ricemath_Algebras.Split_Complex (Real);
      with package SQ is new Ricemath_Algebras.Split_Quaternion (Real);
   procedure Run;
   procedure Run is
      package R is new Replay (Real);
      function Num (S : String; I : Positive) return Long_Float
      is (Fixture.Parse_Float (Fixture.Split (S, ';') (I)));
      function Int (S : String; I : Positive) return Long_Long_Integer
      is (Long_Long_Integer'Value (Fixture.Split (S, ';') (I)));
      Seen : Natural := 0;

      procedure Floats (Row : Fixture.Field_Vectors.Vector; N : Positive);
      procedure Floats (Row : Fixture.Field_Vectors.Vector; N : Positive) is
         Name : constant String := Row (1);
         Args : constant Fixture.Field_Vectors.Vector :=
           Fixture.Split (Row (4), '|');
         Z    : SC.Pair;
         Q    : SQ.Quad;
         Got  : SC.Result;
         GotQ : SQ.Result;
         GotK : SQ.Kind_Result;
         Item : array (1 .. 4) of Real := [others => 0.0];
         Err  : Error;
      begin
         if N = 2 and then Name /= "split_from_polar" then
            Z := [Real (Num (Args (1), 1)), Real (Num (Args (1), 2))];
         end if;
         if Name = "split_polar" then
            Got := SC.Split_Polar (Z);
         elsif Name = "split_from_polar" then
            Got :=
              SC.Split_From_Polar
                (Real (Num (Args (1), 1)), Real (Num (Args (2), 1)));
            Z := [0.0, 0.0];
         elsif Name = "to_null_basis" then
            Got := SC.To_Null_Basis (Z);
         elsif Name = "from_null_basis" then
            Got := SC.From_Null_Basis (Z);
         else
            for I in 1 .. 4 loop
               Q (I) := Real (Num (Row (4), I));
            end loop;
            if Name = "split_quaternion_kind" then
               GotK := SQ.Kind (Q);
            else
               GotQ :=
                 (if Name = "split_quaternion_to_matrix"
                  then SQ.To_Matrix (Q)
                  else SQ.From_Matrix (Q));
            end if;
         end if;
         if Name = "split_quaternion_kind" then
            Err := GotK.Err;
            Item (1) := Real (GotK.Class);
         elsif N = 2 then
            Err := Got.Err;
            Item (1 .. 2) := [Got.Item (1), Got.Item (2)];
         else
            Err := GotQ.Err;
            Item :=
              [GotQ.Item (1), GotQ.Item (2), GotQ.Item (3), GotQ.Item (4)];
         end if;
         if Row (5) /= "-" then
            Assert (Err_Ok (Row (5), Err), Name & ":" & Row (2) & " error");
         else
            Assert (Err.Kind = No_Error, Name & ":" & Row (2) & Display (Err));
            for I in 1 .. N loop
               Assert
                 (R.Accepts
                    (Item (I),
                     Num (Row (6), I),
                     Num (Row (8), 1),
                     Num (Row (7), I)),
                  Name & ":" & Row (2) & I'Image);
            end loop;
         end if;
      end Floats;

      procedure Exact (Row : Fixture.Field_Vectors.Vector);
      procedure Exact (Row : Fixture.Field_Vectors.Vector) is
         Name : constant String := Row (1);
         Want : constant String := Row (6);
         V    : Boolean;
      begin
         Assert
           (Row (7) = "-" or else Row (7) = Want,
            Name & ":" & Row (2) & " exact route X");
         if Starts (Name, "is_") then
            declare
               Sg : constant Signature := Sig_Of (Row (3));
            begin
               V :=
                 (if Name = "is_commutative"
                  then P.Is_Commutative (Sg)
                  elsif Name = "is_associative"
                  then P.Is_Associative (Sg)
                  elsif Name = "is_alternative"
                  then P.Is_Alternative (Sg)
                  elsif Name = "is_flexible"
                  then P.Is_Flexible (Sg)
                  else P.Is_Composition (Sg));
               Assert ((if V then "1" else "0") = Want, Name & ":" & Row (2));
            end;
         elsif Name = "to_null_basis" then
            declare
               Y : constant SC.Int_Result :=
                 SC.To_Null_Basis ([Int (Row (4), 1), Int (Row (4), 2)]);
            begin
               if Row (5) /= "-" then
                  Assert (Err_Ok (Row (5), Y.Err), Name & " error");
               else
                  Assert (Y.Err.Kind = No_Error, Name & " succeeds");
                  Assert
                    (Y.Item (1) = Int (Want, 1)
                     and then Y.Item (2) = Int (Want, 2),
                     Row (2));
               end if;
            end;
         elsif Name = "split_quaternion_to_matrix" then
            declare
               Y : constant SQ.Int_Result :=
                 SQ.To_Matrix
                   ([Int (Row (4), 1),
                     Int (Row (4), 2),
                     Int (Row (4), 3),
                     Int (Row (4), 4)]);
            begin
               if Row (5) /= "-" then
                  Assert (Err_Ok (Row (5), Y.Err), Name & " error");
               else
                  Assert (Y.Err.Kind = No_Error, Name & " succeeds");
                  for I in 1 .. 4 loop
                     Assert (Y.Item (I) = Int (Want, I), Row (2));
                  end loop;
               end if;
            end;
         else
            declare
               Y : constant SQ.Kind_Result :=
                 SQ.Kind
                   (SQ.Int_Quad'
                      [Int (Row (4), 1),
                       Int (Row (4), 2),
                       Int (Row (4), 3),
                       Int (Row (4), 4)]);
            begin
               if Row (5) /= "-" then
                  Assert (Err_Ok (Row (5), Y.Err), Name & " error");
               else
                  Assert (Y.Err.Kind = No_Error, Name & " succeeds");
                  Assert
                    (Long_Long_Integer (Y.Class) = Int (Want, 1), Row (2));
               end if;
            end;
         end if;
      end Exact;

      procedure Rows (Path : String; Is_Exact : Boolean);
      procedure Rows (Path : String; Is_Exact : Boolean) is
         Table : constant Fixture.Table := Fixture.Read (Path);
      begin
         for Row of Table.Rows loop
            declare
               Name : constant String := Row (1);
            begin
               if Starts (Name, "is_") and then Is_Exact then
                  Exact (Row);
                  Seen := Seen + 1;
               elsif Name
                     in "to_null_basis"
                      | "split_quaternion_to_matrix"
                      | "split_quaternion_kind"
               then
                  if Is_Exact then
                     Exact (Row);
                     Seen := Seen + 1;
                  else
                     Floats
                       (Row,
                        (if Name = "to_null_basis"
                         then 2
                         elsif Name = "split_quaternion_kind"
                         then 1
                         else 4));
                     Seen := Seen + 1;
                  end if;
               elsif Name
                     in "split_polar" | "split_from_polar" | "from_null_basis"
               then
                  Floats (Row, 2);
                  Seen := Seen + 1;
               elsif Name = "split_quaternion_from_matrix" then
                  Floats (Row, 4);
                  Seen := Seen + 1;
               end if;
            end;
         end loop;
      end Rows;

      Suffix : constant String :=
        (if Real'Digits = Float'Digits then "_f32.tsv" else ".tsv");
      Y      : SC.Result;
   begin
      Rows ("tests/fixtures/exact.tsv", True);
      Rows ("tests/fixtures/values" & Suffix, False);
      Assert (Seen = 729, "fixture rows replayed:" & Seen'Image);
      --  The doc examples of the Rust modules.
      Y := SC.Split_Polar ([4.0, 0.0]);
      Assert (R.Same_Bits (Y.Item (1), 4.0), "polar rho");
      Assert (R.Same_Bits (Y.Item (2), 0.0), "polar phi");
      Assert
        (R.Same_Bits (SC.From_Null_Basis ([5.0, 1.0]).Item (1), 3.0),
         "from null 0");
      Assert
        (R.Same_Bits (SC.From_Null_Basis ([5.0, 1.0]).Item (2), 2.0),
         "from null 1");
      Assert
        (SC.To_Null_Basis ([3, 2]).Item (1) = 5
         and then SC.To_Null_Basis ([3, 2]).Item (2) = 1,
         "to null");
      Assert (R.Same_Bits (SC.Split_Sqrt ([4.0, 0.0]).Item (1), 2.0), "sqrt");
      Assert (R.Same_Bits (SC.Split_Sin ([0.0, 0.0]).Item (1), 0.0), "sin");
      Assert (R.Same_Bits (SC.Split_Cos ([0.0, 0.0]).Item (1), 1.0), "cos");
      Assert (SC.Split_Sqrt ([1.0, 2.0]).Err.Kind = No_Value, "sqrt sector");
      Assert (SC.Split_Polar ([1.0, 1.0]).Err.Kind = No_Value, "null line");
      Assert
        (SC.Split_From_Polar (-1.0, Real (Fixture.Parse_Float ("nan")))
           .Err
           .Name.all
         = "rho",
         "rho before phi");
   end Run;
   procedure Regression32 is new Regression (Float, Cd32, SC32, SQ32);
   procedure Regression64 is new Regression (Long_Float, Cd64, SC64, SQ64);
   procedure Run32 is new Run (Float, SC32, SQ32);
   procedure Run64 is new Run (Long_Float, SC64, SQ64);
   procedure Structural_Properties;
   procedure Structural_Properties is
      Sg                                 : Signature;
      Code                               : Natural;
      Associative, Alternative, Flexible : Boolean;
      type Signatures is array (Positive range <>) of Signature;
      Named                              : constant Signatures :=
        [Ricemath_Algebras.Signatures.Real,
         Complex,
         Dual,
         Quaternion,
         Octonion,
         Split_Complex,
         Split_Quaternion,
         Split_Octonion];
   begin
      --  Given every signature through four levels, the implications hold.
      for Levels in 0 .. 4 loop
         for Index in 0 .. 3**Levels - 1 loop
            Sg := ([others => 0], Levels);
            Code := Index;
            for I in 1 .. Levels loop
               Sg.Gammas (I) := Integer (Code rem 3) - 1;
               Code := Code / 3;
            end loop;
            Associative := P.Is_Associative (Sg);
            Alternative := P.Is_Alternative (Sg);
            Flexible := P.Is_Flexible (Sg);
            Assert
              (not Associative or else Alternative,
               "associative implies alternative");
            Assert
              (not Alternative or else Flexible,
               "alternative implies flexible");
            Assert (Flexible, "every small signature is flexible");
            if Levels >= 2 then
               Assert (not P.Is_Commutative (Sg), "two levels do not commute");
            end if;
         end loop;
      end loop;
      for S of Named loop
         Assert (P.Is_Composition (S), "named algebra composition");
      end loop;
      Sg := ([others => -1], 6);
      Assert (P.Is_Flexible (Sg), "maximum standard algebra flexible");
      Assert (not P.Is_Alternative (Sg), "maximum algebra not alternative");
   end Structural_Properties;
begin
   Run32;
   Run64;
   Regression32;
   Regression64;
   Structural_Properties;
   --  The expected properties of the standard algebras.
   Assert (P.Is_Associative (Quaternion), "quaternion associative");
   Assert (not P.Is_Commutative (Quaternion), "quaternion not commutative");
   Assert (not P.Is_Associative (Octonion), "octonion not associative");
   Assert (P.Is_Alternative (Octonion), "octonion alternative");
   Assert (P.Is_Composition (Split_Octonion), "split octonion composition");
   Assert (P.Is_Flexible (Sedenion), "sedenion flexible");
   Assert (not P.Is_Alternative (Sedenion), "sedenion not alternative");
   Assert (not P.Is_Composition (Sedenion), "sedenion no composition");
end Split_Tests;
