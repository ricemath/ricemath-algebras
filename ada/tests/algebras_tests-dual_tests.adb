--  Given dual fixtures and identities, both precisions preserve bounds and errors.
with Ada.Strings.Fixed;
with AUnit.Test_Cases;
with Fixture;
with Replay;
with Ricemath_Algebras.Dual;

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
      function Call (Name : String; X : Pair; P : Real) return Result
      is (if Name = "dual_sin"
          then Dual_Sin (X)
          elsif Name = "dual_cos"
          then Dual_Cos (X)
          elsif Name = "dual_tan"
          then Dual_Tan (X)
          elsif Name = "dual_sinh"
          then Dual_Sinh (X)
          elsif Name = "dual_cosh"
          then Dual_Cosh (X)
          elsif Name = "dual_tanh"
          then Dual_Tanh (X)
          elsif Name = "dual_atan"
          then Dual_Atan (X)
          elsif Name = "dual_sqrt"
          then Dual_Sqrt (X)
          elsif Name = "dual_powf"
          then Dual_Powf (X, P)
          elsif Name = "dual_asin"
          then Dual_Asin (X)
          elsif Name = "dual_acos"
          then Dual_Acos (X)
          elsif Name = "dual_asinh"
          then Dual_Asinh (X)
          elsif Name = "dual_acosh"
          then Dual_Acosh (X)
          elsif Name = "dual_atanh"
          then Dual_Atanh (X)
          elsif Name = "dual_exp_m1"
          then Dual_Exp_M1 (X)
          elsif Name = "dual_ln_1p"
          then Dual_Ln_1P (X)
          else raise Program_Error);
      function Value (Y : Result) return Pair;
      function Value (Y : Result) return Pair is
      begin
         Assert (Y.Err.Kind = No_Error, Display (Y.Err));
         return Y.Item;
      end Value;
      function Product (A, B : Pair) return Pair
      is ([A (1) * B (1), A (1) * B (2) + A (2) * B (1)]);
      procedure Near (A, B : Pair);
      procedure Near (A, B : Pair) is
      begin
         for I in A'Range loop
            Assert
              (R.Accepts
                 (A (I),
                  Long_Float (B (I)),
                  64.0,
                  Long_Float'Max (1.0, abs Long_Float (B (I)))),
               "identity");
         end loop;
      end Near;
      procedure Rows (Path : String; Inverse : Boolean);
      procedure Rows (Path : String; Inverse : Boolean) is
         Table        : Fixture.Table := Fixture.Read (Path);
         Seen, Errors : Natural := 0;
         procedure Check (Row : Fixture.Field_Vectors.Vector);
         procedure Check (Row : Fixture.Field_Vectors.Vector) is
            function Number (S : String; I : Positive) return Long_Float
            is (Fixture.Parse_Float (Fixture.Split (S, ';') (I)));
            Args : constant Fixture.Field_Vectors.Vector :=
              Fixture.Split (Row (4), '|');
            X    : constant Pair :=
              [Real (Number (Args (1), 1)), Real (Number (Args (1), 2))];
            Y    : constant Result :=
              Call
                (Row (1),
                 X,
                 (if Args.Last_Index = 2
                  then Real (Number (Args (2), 1))
                  else 2.0));
         begin
            Seen := Seen + 1;
            if Row (5) /= "-" then
               Errors := Errors + 1;
               Assert
                 ((Row (5) = "NoValue" and then Y.Err.Kind = No_Value)
                  or else (Y.Err.Kind = Invalid_Input
                           and then Row (5)
                                    = "InvalidInput:" & Y.Err.Name.all),
                  Row (1) & ":" & Row (2) & " error");
            else
               for I in 1 .. 2 loop
                  for N in 6 .. 9 loop
                     if N in 6 | 9 and then Row (N) /= "-" then
                        Assert
                          (R.Accepts
                             (Value (Y) (I),
                              Number (Row (N), I),
                              Number (Row (8), 1),
                              Number (Row (7), I)),
                           Row (1) & ":" & Row (2) & I'Image);
                     end if;
                  end loop;
               end loop;
            end if;
         end Check;
      begin
         --  The inverse fixture has a commented header; Read consumes its first row.
         if Inverse then
            Table.Rows.Prepend (Table.Columns);
         end if;
         for Row of Table.Rows loop
            if Ada.Strings.Fixed.Index (Row (1), "dual_") = 1 then
               Check (Row);
            end if;
         end loop;
         Assert
           (Seen = (if Inverse then 208 else 77)
            and then Errors = (if Inverse then 55 else 15),
            "fixture counts");
      end Rows;
      Samples                    : constant array (1 .. 5) of Pair :=
        [[0.5, 0.25], [1.0, -0.5], [2.0, 1.5], [0.25, 3.0], [4.0, -1.0]];
      S, C, SS, CC, SH, CH, Root : Pair;
      Y                          : Result;
      Inf                        : constant Real :=
        Real (Fixture.Parse_Float ("inf"));
   begin
      Rows
        ("tests/fixtures/values"
         & (if Real'Digits = Float'Digits then "_f32" else "")
         & ".tsv",
         False);
      Rows
        ("tests/data/dual_inverse"
         & (if Real'Digits = Float'Digits then "_f32" else "")
         & ".tsv",
         True);
      --  Given positive inputs, forward derivatives satisfy the Rust identities.
      for X of Samples loop
         S := Value (Dual_Sin (X));
         C := Value (Dual_Cos (X));
         SS := Product (S, S);
         CC := Product (C, C);
         SH := Value (Dual_Sinh (X));
         CH := Value (Dual_Cosh (X));
         Root := Value (Dual_Sqrt (X));
         Near ([SS (1) + CC (1), SS (2) + CC (2)], [1.0, 0.0]);
         Near
           (Value (Dual_Tanh (X)),
            Product (SH, [1.0 / CH (1), -(CH (2) / (CH (1) * CH (1)))]));
         Near (Product (Root, Root), X);
         Near (Value (Dual_Powf (X, 2.0)), Product (X, X));
      end loop;
      Assert (Dual_Sqrt ([0.0, 1.0]).Err.Kind = No_Value, "sqrt zero");
      Y := Dual_Powf ([0.0, 1.0], Inf);
      Assert
        (Y.Err.Kind = Invalid_Input and then Y.Err.Name.all = "p",
         "p before domain");
      Y := Dual_Powf ([Inf, 1.0], Inf);
      Assert
        (Y.Err.Kind = Invalid_Input and then Y.Err.Name.all = "x",
         "x before p");
   end Run;
   procedure Run32 is new Run (Float, Dual32);
   procedure Run64 is new Run (Long_Float, Dual64);
begin
   Run32;
   Run64;
end Dual_Tests;
