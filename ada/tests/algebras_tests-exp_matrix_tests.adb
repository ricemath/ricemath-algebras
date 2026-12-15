with Ada.Strings.Fixed;
with Ricemath_Algebras.Exp_Log;
with Ricemath_Algebras.Matrix;

separate (Algebras_Tests)
procedure Exp_Matrix_Tests (T : in out AUnit.Test_Cases.Test_Case'Class) is
   pragma Unreferenced (T);
   generic
      type Real is digits <>;
      with package EL is new Ricemath_Algebras.Exp_Log (Real);
      with package MX is new Ricemath_Algebras.Matrix (Real);
   procedure Run;
   procedure Run is
      package R is new Replay (Real);
      subtype Vec is EL.Element;
      function Values (S : String) return Vec;
      function Values (S : String) return Vec is
         Parts : constant Fixture.Field_Vectors.Vector :=
           Fixture.Split (S, ';');
         V     : Vec (1 .. Natural (Parts.Length));
      begin
         for I in V'Range loop
            V (I) := Real (Fixture.Parse_Float (Parts (I)));
         end loop;
         return V;
      end Values;
      function Sig_Of (S : String) return Signature;
      function Sig_Of (S : String) return Signature is
         Sig : Signature := ([others => 0], 0);
      begin
         if S = "-" then
            return Octonion;
         end if;
         for P of
           Fixture.Split
             (S (Ada.Strings.Fixed.Index (S, ":") + 1 .. S'Last), ',')
         loop
            if P /= "" then
               Sig.Levels := Sig.Levels + 1;
               Sig.Gammas (Sig.Levels) := Integer'Value (P);
            end if;
         end loop;
         return Sig;
      end Sig_Of;
      procedure Call
        (F : String;
         S : Signature;
         A : Vec;
         P : Real;
         V : in out Vec;
         E : out Error);
      procedure Call
        (F : String;
         S : Signature;
         A : Vec;
         P : Real;
         V : in out Vec;
         E : out Error) is
      begin
         if F = "exp" then
            EL.Exp (S, A, V, E);
         elsif F = "ln" then
            EL.Ln (S, A, V, E);
         elsif F = "powf" then
            EL.Powf (S, A, P, V, E);
         elsif F = "sin" then
            EL.Sin (S, A, V, E);
         elsif F = "cos" then
            EL.Cos (S, A, V, E);
         elsif F = "sinh" then
            EL.Sinh (S, A, V, E);
         else
            EL.Cosh (S, A, V, E);
         end if;
      end Call;
      procedure Rows (Path : String; Expected : Natural);
      procedure Rows (Path : String; Expected : Natural) is
         Table : constant Fixture.Table := Fixture.Read (Path);
         Seen  : Natural := 0;
         procedure Check (Row : Fixture.Field_Vectors.Vector);
         procedure Check (Row : Fixture.Field_Vectors.Vector) is
            F     : constant String := Row (1);
            S     : constant Signature := Sig_Of (Row (3));
            Args  : constant Fixture.Field_Vectors.Vector :=
              Fixture.Split (Row (4), '|');
            V     : Vec (1 .. 4096) := [others => 9.0];
            N     : Natural := Dim (S);
            E     : Error;
            B     : Boolean;
            Pairs : MX.Pair_List (1 .. 4);
            Count : Natural;
         begin
            if F = "two_term_zero_divisors" then
               MX.Two_Term_Zero_Divisors (S, Pairs, Count);
               V (1) := Real (Count);
               N := 1 + 6 * Natural'Min (Count, 4);
               for I in 1 .. Natural'Min (Count, 4) loop
                  for J in 1 .. 6 loop
                     V (1 + (I - 1) * 6 + J) := Real (Pairs (I) (J));
                  end loop;
               end loop;
            elsif F = "is_zero_divisor_pair" then
               MX.Is_Zero_Divisor_Pair
                 (S,
                  MX.Element (Values (Args (1))),
                  MX.Element (Values (Args (2))),
                  B,
                  E);
               V (1) := (if B then 1.0 else 0.0);
               N := 1;
            elsif F = "cross7" then
               MX.Cross7
                 (MX.Element (Values (Args (1))),
                  MX.Element (Values (Args (2))),
                  MX.Element (V (1 .. 7)),
                  E);
               N := 7;
            elsif F in "left_mul_matrix" | "right_mul_matrix" then
               N := N * N;
               if F = "left_mul_matrix" then
                  MX.Left_Mul_Matrix
                    (S,
                     MX.Element (Values (Args (1))),
                     MX.Element (V (1 .. N)),
                     E);
               else
                  MX.Right_Mul_Matrix
                    (S,
                     MX.Element (Values (Args (1))),
                     MX.Element (V (1 .. N)),
                     E);
               end if;
            else
               Call
                 (F,
                  S,
                  Values (Args (1)),
                  (if Args.Last_Index = 2 then Values (Args (2)) (1) else 1.0),
                  V (1 .. (if Row (2) = "out" then 1 else N)),
                  E);
            end if;
            Assert
              ((Row (5) = "-" and then E.Kind = No_Error)
               or else (Row (5) = "NoValue" and then E.Kind = No_Value)
               or else (E.Kind = Invalid_Input
                        and then Row (5) = "InvalidInput:" & E.Name.all),
               F & ":" & Row (2) & Display (E));
            if E.Kind /= No_Error then
               return;
            end if;
            for I in 1 .. N loop
               for Col in 6 .. Row.Last_Index loop
                  if Col = 6 or else Col = Row.Last_Index then
                     if Row (Col) /= "-" then
                        declare
                           Want  : constant Long_Float :=
                             Fixture.Parse_Float
                               (Fixture.Split (Row (Col), ';') (I));
                           Bound : constant Long_Float :=
                             (if Row.Last_Index = 7
                              then 0.0
                              else
                                R.Bound_Of
                                  (Fixture.Parse_Float (Row (8)),
                                   Fixture.Parse_Float
                                     (Fixture.Split (Row (7), ';') (I))));
                        begin
                           Assert
                             (R.Within
                                (abs (Long_Float (V (I)) - Want), Bound),
                              F & ":" & Row (2) & I'Image);
                        end;
                     end if;
                  end if;
               end loop;
            end loop;
         end Check;
      begin
         for Row of Table.Rows loop
            if Row (1)
               in "exp"
                | "ln"
                | "powf"
                | "sin"
                | "cos"
                | "sinh"
                | "cosh"
                | "left_mul_matrix"
                | "right_mul_matrix"
                | "cross7"
                | "two_term_zero_divisors"
                | "is_zero_divisor_pair"
            then
               Seen := Seen + 1;
               Check (Row);
            end if;
         end loop;
         Assert (Seen = Expected, Path & " counts" & Seen'Image);
      end Rows;
      Suffix : constant String :=
        (if Real'Digits = Float'Digits then "_f32.tsv" else ".tsv");
   begin
      --  Given all float rows, when replayed, then O/X bounds and errors pass.
      Rows
        ("tests/fixtures/values" & Suffix,
         (if Real'Digits = Float'Digits then 253 else 256));
      Rows ("tests/data/element_trig" & Suffix, 37);
      Rows ("tests/data/zero_divisors.tsv", 30);
   end Run;
   procedure Run32 is new Run (Float, EL32, MX32);
   procedure Run64 is new Run (Long_Float, EL64, MX64);
begin
   Run32;
   Run64;
end Exp_Matrix_Tests;
