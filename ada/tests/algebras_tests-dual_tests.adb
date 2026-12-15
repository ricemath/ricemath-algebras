--  Replay all dual rows and port the Rust forward derivative properties.
with Ada.Characters.Handling;
with AUnit.Test_Cases;
with AUnit.Assertions;
with Fixture;
with Replay;
with Ricemath_Algebras.Dual;
with Ricemath_Algebras.Errors;

separate (Algebras_Tests)
procedure Dual_Tests (T : in out AUnit.Test_Cases.Test_Case'Class) is
   pragma Unreferenced (T);
   generic
      type Real is digits <>;
      with package D is new Ricemath_Algebras.Dual (Real);
   procedure Run;
   procedure Run is
      package R is new Replay (Real);
      use D;
      type Op is
        (Sin,
         Cos,
         Tan,
         Sinh,
         Cosh,
         Tanh,
         Atan,
         Sqrt,
         Powf,
         Asin,
         Acos,
         Asinh,
         Acosh,
         Atanh,
         Exp_M1,
         Ln_1p);
      type Real_Array is array (Positive range <>) of Real;
      type Counts is array (Op) of Natural;
      function Call (F : Op; X : Pair; P : Real := 2.0) return Result;
      function Call (F : Op; X : Pair; P : Real := 2.0) return Result is
      begin
         case F is
            when Sin    =>
               return Dual_Sin (X);

            when Cos    =>
               return Dual_Cos (X);

            when Tan    =>
               return Dual_Tan (X);

            when Sinh   =>
               return Dual_Sinh (X);

            when Cosh   =>
               return Dual_Cosh (X);

            when Tanh   =>
               return Dual_Tanh (X);

            when Atan   =>
               return Dual_Atan (X);

            when Sqrt   =>
               return Dual_Sqrt (X);

            when Powf   =>
               return Dual_Powf (X, P);

            when Asin   =>
               return Dual_Asin (X);

            when Acos   =>
               return Dual_Acos (X);

            when Asinh  =>
               return Dual_Asinh (X);

            when Acosh  =>
               return Dual_Acosh (X);

            when Atanh  =>
               return Dual_Atanh (X);

            when Exp_M1 =>
               return Dual_Exp_M1 (X);

            when Ln_1p  =>
               return Dual_Ln_1p (X);
         end case;
      end Call;
      function Value (Y : Result) return Pair;
      function Value (Y : Result) return Pair is
      begin
         Assert (Y.Err.Kind = No_Error, Display (Y.Err));
         return Y.Item;
      end Value;
      procedure Near (A, B : Pair; K : Long_Float := 64.0);
      procedure Near (A, B : Pair; K : Long_Float := 64.0) is
      begin
         for I in A'Range loop
            Assert
              (R.Accepts
                 (A (I),
                  Long_Float (B (I)),
                  K,
                  Long_Float'Max (1.0, abs Long_Float (B (I)))),
               "dual property component" & I'Image);
         end loop;
      end Near;
      function Product (A, B : Pair) return Pair
      is ([A (1) * B (1), A (1) * B (2) + A (2) * B (1)]);
      function Load (Path : String; Inverse : Boolean) return Fixture.Table;
      function Load (Path : String; Inverse : Boolean) return Fixture.Table is
         File  : Ada.Text_IO.File_Type;
         Table : Fixture.Table;
      begin
         if not Inverse then
            return Fixture.Read (Path);
         end if;
         Table.Columns :=
           Fixture.Split
             ("function"
              & ASCII.HT
              & "case"
              & ASCII.HT
              & "sig"
              & ASCII.HT
              & "args"
              & ASCII.HT
              & "error"
              & ASCII.HT
              & "o"
              & ASCII.HT
              & "scale"
              & ASCII.HT
              & "k"
              & ASCII.HT
              & "x",
              ASCII.HT);
         Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
         while not Ada.Text_IO.End_Of_File (File) loop
            declare
               Line : constant String := Ada.Text_IO.Get_Line (File);
            begin
               if Line'Length > 0 and then Line (Line'First) /= '#' then
                  Table.Rows.Append (Fixture.Split (Line, ASCII.HT));
               end if;
            end;
         end loop;
         Ada.Text_IO.Close (File);
         return Table;
      end Load;
      procedure Rows (Path : String; Inverse : Boolean);
      procedure Rows (Path : String; Inverse : Boolean) is
         Table        : constant Fixture.Table := Load (Path, Inverse);
         Seen, Errors : Counts := [others => 0];
         procedure Check (Row : Fixture.Field_Vectors.Vector; F : Op);
         procedure Check (Row : Fixture.Field_Vectors.Vector; F : Op) is
            function Field (N : String) return String
            is (Row (Fixture.Col (Table, N)));
            function Number (N : String; I : Positive) return Long_Float
            is (Fixture.Parse_Float (Fixture.Split (Field (N), ';') (I)));
            Args : constant Fixture.Field_Vectors.Vector :=
              Fixture.Split (Field ("args"), '|');
            X    : constant Pair :=
              [Real (Fixture.Parse_Float (Fixture.Split (Args (1), ';') (1))),
               Real (Fixture.Parse_Float (Fixture.Split (Args (1), ';') (2)))];
            P    : constant Real :=
              (if F = Powf
               then Real (Fixture.Parse_Float (Args (2)))
               else 2.0);
            Y    : constant Result := Call (F, X, P);
            E    : constant String := Field ("error");
         begin
            Seen (F) := Seen (F) + 1;
            if E /= "-" then
               Errors (F) := Errors (F) + 1;
               Assert
                 ((E = "NoValue" and then Y.Err.Kind = No_Value)
                  or else (Y.Err.Kind = Invalid_Input
                           and then E = "InvalidInput:" & Y.Err.Name.all),
                  Field ("function") & " " & Field ("case") & " error");
               return;
            end if;
            Assert
              (Y.Err.Kind = No_Error, Field ("case") & ": " & Display (Y.Err));
            for I in 1 .. 2 loop
               for Column in 1 .. 2 loop
                  declare
                     N : constant String := (if Column = 1 then "o" else "x");
                  begin
                     if Field (N) /= "-" then
                        Assert
                          (R.Accepts
                             (Y.Item (I),
                              Number (N, I),
                              Number ("k", 1),
                              Number ("scale", I)),
                           Field ("function")
                           & " "
                           & Field ("case")
                           & " "
                           & N
                           & I'Image
                           & " got"
                           & Y.Item (I)'Image);
                     end if;
                  end;
               end loop;
            end loop;
         end Check;
      begin
         for Row of Table.Rows loop
            declare
               Name : constant String := Row (Fixture.Col (Table, "function"));
            begin
               for F in Op loop
                  if Name
                    = "dual_" & Ada.Characters.Handling.To_Lower (F'Image)
                  then
                     Check (Row, F);
                  end if;
               end loop;
            end;
         end loop;
         for F in Op loop
            if (F >= Asin) = Inverse then
               Assert
                 (Seen (F)
                  = (case F is
                       when Sinh                        => 9,
                       when Sqrt | Powf                 => 10,
                       when Asin | Acos | Asinh | Atanh => 31,
                       when Acosh | Exp_M1 | Ln_1p      => 28,
                       when others                      => 8),
                  F'Image & " row count");
               Assert
                 (Errors (F)
                  = (case F is
                       when Sinh                        => 2,
                       when Sqrt                        => 3,
                       when Powf | Asinh | Exp_M1       => 4,
                       when Asin | Acos | Acosh | Atanh => 10,
                       when Ln_1p                       => 7,
                       when others                      => 1),
                  F'Image & " error count");
            end if;
         end loop;
      end Rows;
      procedure Properties;
      procedure Properties is
         Samples : constant array (1 .. 5) of Pair :=
           [[0.5, 0.25], [1.0, -0.5], [2.0, 1.5], [0.25, 3.0], [4.0, -1.0]];
      begin
         --  Given positive dual inputs, identities preserve both coefficients.
         for X of Samples loop
            declare
               S    : constant Pair := Value (Dual_Sin (X));
               C    : constant Pair := Value (Dual_Cos (X));
               SS   : constant Pair := Product (S, S);
               CC   : constant Pair := Product (C, C);
               SH   : constant Pair := Value (Dual_Sinh (X));
               CH   : constant Pair := Value (Dual_Cosh (X));
               Root : constant Pair := Value (Dual_Sqrt (X));
            begin
               Near ([SS (1) + CC (1), SS (2) + CC (2)], [1.0, 0.0]);
               Near
                 (Value (Dual_Tanh (X)),
                  Product (SH, [1.0 / CH (1), -(CH (2) / (CH (1) * CH (1)))]));
               Near (Product (Root, Root), X);
               Near (Value (Dual_Powf (X, 2.0)), Product (X, X));
            end;
         end loop;
         for A of Real_Array'([-0.75, -1.0E-8, 0.0, 1.0E-8, 0.5, 0.75]) loop
            for B of Real_Array'([0.0, 1.0, -2.5]) loop
               declare
                  X : constant Pair := [A, B];
               begin
                  Near (Value (Dual_Sin (Value (Dual_Asin (X)))), X, 16.0);
                  Near (Value (Dual_Exp_M1 (Value (Dual_Ln_1p (X)))), X, 16.0);
               end;
            end loop;
         end loop;
         --  Given opposite inputs, odd values have even derivatives.
         for A of Real_Array'([0.0, 1.0E-8, 0.5, 0.75]) loop
            for F in Op'(Asin) .. Asinh loop
               if F /= Acos then
                  declare
                     P : constant Pair := Value (Call (F, [A, 1.0]));
                     N : constant Pair := Value (Call (F, [-A, 1.0]));
                  begin
                     Assert
                       (R.Same_Bits (P (1), -N (1))
                        and then R.Same_Bits (P (2), N (2)),
                        F'Image & " odd value and even derivative");
                  end;
               end if;
            end loop;
         end loop;
         for F in Asin .. Ln_1p loop
            declare
               Y : Result := Call (F, [0.5, 0.0]);
            begin
               if Y.Err.Kind /= No_Error then
                  Y := Call (F, [2.0, 0.0]);
               end if;
               Assert (abs Value (Y) (2) <= 0.0, "zero seed");
            end;
         end loop;
      end Properties;
      procedure Invalids;
      procedure Invalids is
      begin
         for F in Op loop
            for Bad of
              Real_Array'
                ([Real (Fixture.Parse_Float ("nan")),
                  Real (Fixture.Parse_Float ("inf")),
                  Real (Fixture.Parse_Float ("-inf"))])
            loop
               for I in 1 .. 2 loop
                  declare
                     X : Pair := [0.5, 1.0];
                     Y : Result;
                  begin
                     X (I) := Bad;
                     Y := Call (F, X);
                     Assert
                       (Y.Err.Kind = Invalid_Input
                        and then Y.Err.Name.all = "x",
                        "invalid x order");
                  end;
               end loop;
            end loop;
         end loop;
         for Z of Real_Array'([0.0, -0.0, -1.0]) loop
            Assert (Dual_Sqrt ([Z, 1.0]).Err.Kind = No_Value, "sqrt domain");
            Assert
              (Dual_Powf ([Z, 1.0], 2.0).Err.Kind = No_Value, "pow domain");
            declare
               Y : constant Result :=
                 Dual_Powf ([Z, 1.0], Real (Fixture.Parse_Float ("inf")));
            begin
               Assert
                 (Y.Err.Kind = Invalid_Input and then Y.Err.Name.all = "p",
                  "p before domain");
            end;
         end loop;
      end Invalids;
   begin
      --  Given fixture rows, replay checks bounds and error kind/input name.
      Rows
        ("tests/fixtures/"
         & (if Real'Digits = Float'Digits
            then "values_f32.tsv"
            else "values.tsv"),
         False);
      Rows
        ("tests/data/"
         & (if Real'Digits = Float'Digits
            then "dual_inverse_f32.tsv"
            else "dual_inverse.tsv"),
         True);
      Properties;
      Invalids;
   end Run;
   procedure Run32 is new Run (Float, Dual32);
   procedure Run64 is new Run (Long_Float, Dual64);
begin
   Run32;
   Run64;
end Dual_Tests;
