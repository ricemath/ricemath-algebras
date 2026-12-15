with Ada.Strings.Fixed;

separate (Algebras_Tests)
procedure Exp_Matrix_Tests (T : in out AUnit.Test_Cases.Test_Case'Class) is
   pragma Unreferenced (T);
   package R is new Replay (Real);
   subtype Vec is EL.Element;
   use type MX.Pair;
   function Values (S : String) return Vec;
   function Values (S : String) return Vec is
      Parts : constant Fixture.Field_Vectors.Vector := Fixture.Split (S, ';');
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
        Fixture.Split (S (Ada.Strings.Fixed.Index (S, ":") + 1 .. S'Last), ',')
      loop
         if P /= "" then
            Sig.Levels := Sig.Levels + 1;
            Sig.Gammas (Sig.Levels) := Integer'Value (P);
         end if;
      end loop;
      return Sig;
   end Sig_Of;
   type Unary is
     access procedure (S : Signature; A : Vec; O : in out Vec; E : out Error);
   type Op is (Exp, Ln, Sin, Cos, Sinh, Cosh);
   Calls  : constant array (Op) of Unary :=
     [EL.Exp'Access,
      EL.Ln'Access,
      EL.Sin'Access,
      EL.Cos'Access,
      EL.Sinh'Access,
      EL.Cosh'Access];
   type Integer_Array is array (Positive range <>) of Integer;
   function Number (S : String; I : Positive := 1) return Long_Float
   is (Fixture.Parse_Float (Fixture.Split (S, ';') (I)));
   procedure Evaluate
     (Row : Fixture.Field_Vectors.Vector;
      V   : in out Vec;
      N   : out Natural;
      E   : out Error);
   procedure Evaluate
     (Row : Fixture.Field_Vectors.Vector;
      V   : in out Vec;
      N   : out Natural;
      E   : out Error)
   is
      F     : constant String := Row (1);
      S     : constant Signature := Sig_Of (Row (3));
      Args  : constant Fixture.Field_Vectors.Vector :=
        Fixture.Split (Row (4), '|');
      B     : Boolean;
      Pairs : MX.Pair_List (1 .. 4) := [others => [others => 99]];
      Count : Natural;
   begin
      N := Dim (S);
      if F = "two_term_zero_divisors" then
         MX.Two_Term_Zero_Divisors (S, Pairs, Count);
         Assert
           ((for all I in Count + 1 .. Pairs'Last =>
               Pairs (I) = MX.Pair'[others => 99]),
            "unused pair slots");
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
              (S, MX.Element (Values (Args (1))), MX.Element (V (1 .. N)), E);
         else
            MX.Right_Mul_Matrix
              (S, MX.Element (Values (Args (1))), MX.Element (V (1 .. N)), E);
         end if;
      else
         if F = "powf" then
            EL.Powf
              (S, Values (Args (1)), Values (Args (2)) (1), V (1 .. N), E);
         else
            Calls (Op'Value (F)).all
              (S,
               Values (Args (1)),
               V (1 .. (if Row (2) = "out" then 1 else N)),
               E);
         end if;
      end if;
   end Evaluate;
   procedure Check (Row : Fixture.Field_Vectors.Vector);
   procedure Check (Row : Fixture.Field_Vectors.Vector) is
      F : constant String := Row (1);
      V : Vec (1 .. 4096) := [others => 9.0];
      N : Natural;
      E : Error;
   begin
      Evaluate (Row, V, N, E);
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
         for Col of Integer_Array'([6, Row.Last_Index]) loop
            if Row (Col) /= "-" then
               Assert
                 (R.Within
                    (abs (Long_Float (V (I)) - Number (Row (Col), I)),
                     (if Row.Last_Index = 7
                      then 0.0
                      else
                        R.Bound_Of (Number (Row (8)), Number (Row (7), I)))),
                  F & ":" & Row (2) & I'Image);
            end if;
         end loop;
      end loop;
   end Check;
   procedure Rows (Path : String; Expected : Natural);
   procedure Rows (Path : String; Expected : Natural) is
      Table : constant Fixture.Table := Fixture.Read (Path);
      Seen  : Natural := 0;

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
            --  Exact NoValue rows test i64 overflow, not float overflow.
            if not (Row.Last_Index = 7 and then Row (5) = "NoValue") then
               Seen := Seen + 1;
               Check (Row);
            end if;
         end if;
      end loop;
      Assert (Seen = Expected, Path & " counts" & Seen'Image);
   end Rows;
   procedure Properties;
   procedure Properties is
      V, L, Back, Square : Vec (0 .. 7) := [others => 0.0];
      Mat                : MX.Element (0 .. 64) := [others => 99.0];
      E                  : Error;
      Samples            : constant array (1 .. 5) of Signature :=
        [Complex, Quaternion, Split_Complex, Dual, Octonion];
      N                  : Positive;
   begin
      --  Given positive inputs, exp(ln(a)) and powf(a,2) agree with a and a*a.
      for S of Samples loop
         Mat := [others => 99.0];
         N := Dim (S);
         V := [others => 0.1];
         V (0) := 2.0;
         EL.Ln (S, V (0 .. N - 1), L, E);
         Assert (E.Kind = No_Error, "ln identity");
         EL.Exp (S, L (0 .. N - 1), Back, E);
         for I in 0 .. N - 1 loop
            Assert
              (R.Accepts (Back (I), Long_Float (V (I)), 256.0, 1.0), "exp ln");
         end loop;
         EL.Powf (S, V (0 .. N - 1), 2.0, Back, E);
         EL.C.Mul (S, V (0 .. N - 1), V (0 .. N - 1), Square, E);
         for I in 0 .. N - 1 loop
            Assert
              (R.Accepts (Back (I), Long_Float (Square (I)), 256.0, 4.0),
               "power");
         end loop;
         MX.Left_Mul_Matrix (S, MX.Element (V (0 .. N - 1)), Mat, E);
         for K in 0 .. N - 1 loop
            L (K) := 0.0;
            for J in 0 .. N - 1 loop
               L (K) := L (K) + Mat (K * N + J) * V (J);
            end loop;
            Assert
              (R.Accepts (L (K), Long_Float (Square (K)), 32.0, 4.0),
               "matrix action");
         end loop;
         Assert (R.Same_Bits (Mat (N * N), 99.0), "matrix tail");
      end loop;
      EL.Powf
        (Complex, [1.0], Real (Fixture.Parse_Float ("nan")), Back (1 .. 0), E);
      Assert (E.Kind = Invalid_Input and then E.Name.all = "a", "a before p");
      EL.Powf
        (Complex,
         [1.0, 0.0],
         Real (Fixture.Parse_Float ("nan")),
         Back (1 .. 0),
         E);
      Assert
        (E.Kind = Invalid_Input and then E.Name.all = "p", "p before out");
      EL.Powf (Complex, [1.0, 0.0], 1.0, Back (1 .. 0), E);
      Assert
        (E.Kind = Invalid_Input and then E.Name.all = "out",
         "out before domain");
      EL.Ln (Split_Octonion, Vec'(0 .. 7 => 1.0), Back, E);
      Assert (E.Kind = No_Value, "hyperbolic null boundary");
   end Properties;
   function Dot (A, B : MX.Element) return Real;
   function Dot (A, B : MX.Element) return Real is
      Sum : Real := 0.0;
   begin
      for I in A'Range loop
         Sum := Sum + A (I) * B (B'First + I - A'First);
      end loop;
      return Sum;
   end Dot;
   procedure Cross_Properties;
   procedure Cross_Properties is
      U      : constant MX.Element := [1.0, -2.0, 3.0, 0.0, 2.0, 1.0, -1.0];
      V      : constant MX.Element := [2.0, 1.0, -1.0, 3.0, 0.0, -2.0, 1.0];
      UV, VU : MX.Element (1 .. 7);
      E      : Error;
   begin
      MX.Cross7 (U, V, UV, E);
      MX.Cross7 (V, U, VU, E);
      for I in UV'Range loop
         Assert
           (R.Accepts (UV (I), Long_Float (-VU (I)), 0.0, 1.0), "alternating");
      end loop;
      Assert (R.Same_Bits (Dot (UV, U), 0.0), "orthogonal u");
      Assert (R.Same_Bits (Dot (UV, V), 0.0), "orthogonal v");
      Assert
        (R.Same_Bits (Dot (UV, UV), Dot (U, U) * Dot (V, V) - Dot (U, V)**2),
         "Lagrange norm");
   end Cross_Properties;
   Suffix : constant String :=
     (if Real'Digits = Float'Digits then "_f32.tsv" else ".tsv");
begin
   --  Given all float rows, when replayed, then O/X bounds and errors pass.
   Rows
     ("tests/fixtures/values" & Suffix,
      (if Real'Digits = Float'Digits then 253 else 256));
   Rows ("tests/data/element_trig" & Suffix, 37);
   Rows ("tests/data/zero_divisors.tsv", 28);
   Rows ("tests/fixtures/exact.tsv", 46);
   Properties;
   Cross_Properties;
end Exp_Matrix_Tests;
