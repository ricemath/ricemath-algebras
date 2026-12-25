with Ada.Strings.Fixed;
with AUnit.Assertions;
with Fixture;
with Ricemath_Algebras.Errors; use Ricemath_Algebras.Errors;
with Ricemath_Algebras.Integral;
with Ricemath_Algebras.Octonion_Symmetry_Float;
with Ricemath_Algebras.Octonion_Symmetry_Int;
with Ricemath_Algebras.Signatures;
with Ricemath_Algebras.Zero_Divisors;

package body Symmetry_Tests is

   use AUnit.Assertions;
   use type Ricemath_Algebras.Integral.Int_Array;
   package SI renames Ricemath_Algebras.Octonion_Symmetry_Int.Symmetry;
   package SF renames Ricemath_Algebras.Octonion_Symmetry_Float.Symmetry;
   package ZD renames Ricemath_Algebras.Zero_Divisors;
   package Sg renames Ricemath_Algebras.Signatures;
   subtype Int is Long_Long_Integer;

   function Ints (S : String) return Ricemath_Algebras.Integral.Int_Array;
   function Ints (S : String) return Ricemath_Algebras.Integral.Int_Array is
      F : constant Fixture.Field_Vectors.Vector := Fixture.Split (S, ';');
      R : Ricemath_Algebras.Integral.Int_Array (0 .. Natural (F.Length) - 1);
   begin
      for I in R'Range loop
         R (I) := Int'Value (F (I + 1));
      end loop;
      return R;
   end Ints;

   function Floats (S : String) return ZD.Float_Array;
   function Floats (S : String) return ZD.Float_Array is
      F : constant Fixture.Field_Vectors.Vector := Fixture.Split (S, ';');
      R : ZD.Float_Array (0 .. Natural (F.Length) - 1);
   begin
      for I in R'Range loop
         R (I) := Fixture.Parse_Float (F (I + 1));
      end loop;
      return R;
   end Floats;

   function Vec (S : String) return SI.Vector8;
   function Vec (S : String) return SI.Vector8 is
      A : constant ZD.Int_Array := Ints (S);
      R : SI.Vector8;
   begin
      for I in R'Range loop
         R (I) := A (I);
      end loop;
      return R;
   end Vec;

   function Mat (S : String) return SI.Matrix8;
   function Mat (S : String) return SI.Matrix8 is
      A : constant ZD.Int_Array := Ints (S);
      R : SI.Matrix8;
   begin
      for K in A'Range loop
         R (K / 8, K mod 8) := A (K);
      end loop;
      return R;
   end Mat;

   function FMat (M : SI.Matrix8) return SF.Matrix8;
   function FMat (M : SI.Matrix8) return SF.Matrix8 is
      R : SF.Matrix8;
   begin
      for I in 0 .. 7 loop
         for J in 0 .. 7 loop
            R (I, J) := Long_Float (M (I, J));
         end loop;
      end loop;
      return R;
   end FMat;

   function Trim (X : Int) return String
   is (Ada.Strings.Fixed.Trim (Int'Image (X), Ada.Strings.Left));

   function Text (M : SI.Matrix8) return String;
   function Text (M : SI.Matrix8) return String is
      R : String (1 .. 24 * 64);
      N : Natural := 0;
   begin
      for K in 0 .. 63 loop
         declare
            S : constant String := Trim (M (K / 8, K mod 8));
         begin
            if K > 0 then
               N := N + 1;
               R (N) := ';';
            end if;
            R (N + 1 .. N + S'Length) := S;
            N := N + S'Length;
         end;
      end loop;
      return R (1 .. N);
   end Text;

   procedure Test_Div_Rem (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Div_Rem (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Q, R : Ricemath_Algebras.Integral.Octonion;
      E    : Error;
   begin
      --  Given a and b of order 1, when divided, then q and r are as in
      --  docs/ada.md.
      Ricemath_Algebras.Integral.Octonion_Div_Rem_Right
        (1, [14, 2, 0, 0, 0, 0, 0, 0], [4, 2, 0, 0, 0, 2, 0, 0], Q, R, E);
      Assert (E.Kind = No_Error, "no error");
      Assert (Q = [6, -2, 0, 0, 0, -2, 0, 0], "quotient");
      Assert (R = [-2, 0, 0, 0, 0, -2, 0, 0], "remainder");
   end Test_Div_Rem;

   function Failure (E : Error) return String
   is (if E.Kind = Invalid_Input
       then "InvalidInput:" & E.Name.all
       else "NoValue");

   function Bool (B : Boolean) return String
   is (if B then "True" else "False");

   procedure Test_Replay (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Table : constant Fixture.Table :=
        Fixture.Read ("tests/fixtures/octonion_symmetry.tsv");
      Seen  : Natural := 0;
      Names : Fixture.Field_Vectors.Vector;
   begin
      --  Given the octonion symmetry fixtures, when each row is replayed,
      --  then the result text equals the fixture (floats within 1e-12).
      for Row of Table.Rows loop
         declare
            Fn    : constant String := Row (2);
            Parts : constant Fixture.Field_Vectors.Vector :=
              Fixture.Split (Row (3), '|');
            Got   : Boolean := False;
            Res   : String (1 .. 4096);
            Last  : Natural := 0;
            E     : Error;
            B     : Boolean;

            procedure Put (S : String);
            procedure Put (S : String) is
            begin
               Res (Last + 1 .. Last + S'Length) := S;
               Last := Last + S'Length;
            end Put;
         begin
            if Fn = "derivation_basis" then
               declare
                  Bs : SI.Basis14;
               begin
                  SI.Derivation_Basis (Bs, E);
                  for K in Bs'Range loop
                     if K > 1 then
                        Put ("|");
                     end if;
                     Put (Text (Bs (K)));
                  end loop;
               end;
            elsif Fn = "derivation_matrix" then
               declare
                  M : SI.Matrix8;
               begin
                  SI.Derivation_Matrix
                    (Vec (Parts (1)), Vec (Parts (2)), M, E);
                  Put (Text (M));
               end;
            elsif Fn = "is_derivation" then
               SI.Is_Derivation (Mat (Row (3)), B, E);
               Put (Bool (B));
            elsif Fn = "is_automorphism" then
               SI.Is_Automorphism (Mat (Row (3)), B, E);
               Put (Bool (B));
            elsif Fn = "automorphism_from_triple" then
               declare
                  M : SI.Matrix8;
               begin
                  SI.Automorphism_From_Triple
                    ([Vec (Parts (1)), Vec (Parts (2)), Vec (Parts (3))],
                     M,
                     E);
                  Put (if E.Kind = No_Error then Text (M) else Failure (E));
               end;
            elsif Fn = "automorphism_from_triple_float" then
               declare
                  M  : SF.Matrix8;
                  Im : SI.Matrix8;
                  U  : SF.Vector_Triple;
               begin
                  for K in 1 .. 3 loop
                     declare
                        F : constant ZD.Float_Array := Floats (Parts (K + 1));
                     begin
                        for I in 0 .. 7 loop
                           U (K) (I) := F (I);
                        end loop;
                     end;
                  end loop;
                  SF.Automorphism_From_Triple_Tol
                    (U, Fixture.Parse_Float (Parts (1)), M, E);
                  if E.Kind = No_Error then
                     for I in 0 .. 7 loop
                        for J in 0 .. 7 loop
                           Im (I, J) := Int (M (I, J));
                        end loop;
                     end loop;
                     Put (Text (Im));
                  else
                     Put (Failure (E));
                  end if;
               end;
            elsif Fn = "triality_matrices" then
               declare
                  R : SI.Matrix_Triple;
               begin
                  SI.Triality_Matrices (Vec (Parts (1)), R, E);
                  for K in R'Range loop
                     if K > 1 then
                        Put ("|");
                     end if;
                     Put (Text (R (K)));
                  end loop;
               end;
            elsif Fn = "triality_identity_holds" then
               SI.Triality_Identity_Holds
                 (Vec (Parts (1)), Vec (Parts (2)), Vec (Parts (3)), B, E);
               Put (Bool (B));
            elsif Fn = "derivation_defect" or else Fn = "automorphism_defect"
            then
               declare
                  D : Long_Float;
               begin
                  if Fn = "derivation_defect" then
                     SF.Derivation_Defect (FMat (Mat (Row (3))), D, E);
                  else
                     SF.Automorphism_Defect (FMat (Mat (Row (3))), D, E);
                  end if;
                  Assert
                    (abs (D - Fixture.Parse_Float (Row (4))) <= 1.0e-12,
                     "case " & Row (1) & " " & Fn);
                  Put (Row (4));
               end;
            elsif Fn = "exp_derivation" then
               declare
                  D    : SF.Matrix8 := FMat (Mat (Parts (1)));
                  M    : SF.Matrix8;
                  Dfct : Long_Float;
                  W    : constant ZD.Float_Array := Floats (Row (4));
               begin
                  for I in 0 .. 7 loop
                     for J in 0 .. 7 loop
                        D (I, J) := D (I, J) / 4.0;
                     end loop;
                  end loop;
                  SF.Exp_Derivation (D, M, Dfct, E);
                  Assert (Dfct <= 1.0e-12, "exp defect " & Row (1));
                  for K in 0 .. 63 loop
                     Assert
                       (abs (M (K / 8, K mod 8) - W (K)) <= 1.0e-12,
                        "case " & Row (1) & " entry" & K'Image);
                  end loop;
                  Put (Row (4));
               end;
            elsif Fn = "fn" then
               Put ("fn");
            else
               Put ("unknown function " & Fn);
            end if;
            Assert
              (E.Kind = No_Error
               or else Fn = "automorphism_from_triple"
               or else Fn = "automorphism_from_triple_float",
               "case " & Row (1) & " unexpected error");
            Assert
              (Res (1 .. Last) = Row (4),
               "case "
               & Row (1)
               & " "
               & Fn
               & ": got "
               & Res (1 .. Last)
               & " want "
               & Row (4));
            for Name of Names loop
               if Name = Fn then
                  Got := True;
               end if;
            end loop;
            if not Got then
               Names.Append (Fn);
               Seen := Seen + 1;
            end if;
         end;
      end loop;
      Assert (Seen = 11, "functions replayed:" & Seen'Image);
   end Test_Replay;

   procedure Test_Overflow (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Overflow (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Big : constant Int := 2**62;
      M   : SI.Matrix8;
      E   : Error;
      A   : SI.Vector8 := [others => 0];
      B   : SI.Vector8 := [others => 0];
   begin
      --  Given coefficients of 2**62, when multiplied, then No_Value.
      A (1) := Big;
      B (2) := Big;
      SI.Derivation_Matrix (A, B, M, E);
      Assert (E.Kind = No_Value, "overflow is an error");
   end Test_Overflow;

   procedure Test_Angles (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Angles (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Table : constant Fixture.Table :=
        Fixture.Read ("tests/fixtures/annihilator_angles.tsv");
      E     : Error;
      Zero  : constant ZD.Float_Array (0 .. 15) := [others => 0.0];
      Out_A : ZD.Float_Array (0 .. 3);
   begin
      --  Given the annihilator angle fixtures, when replayed, then each
      --  angle is within 1e-10 of the fixture.
      for Row of Table.Rows loop
         declare
            W : constant ZD.Float_Array := Floats (Row (4));
         begin
            ZD.Annihilator_Angles
              (Floats (Row (2)), Floats (Row (3)), Out_A, E);
            Assert (E.Kind = No_Error, "case " & Row (1));
            for K in 0 .. 3 loop
               Assert
                 (abs (Out_A (K) - W (K)) <= 1.0e-10,
                  "case " & Row (1) & " angle" & K'Image);
            end loop;
         end;
      end loop;
      ZD.Annihilator_Angles (Zero, Zero, Out_A, E);
      Assert (E.Kind = Invalid_Input, "zero is not a zero divisor");
      ZD.Annihilator_Angles (Zero, Zero, Out_A (0 .. 2), E);
      Assert (E.Kind = Invalid_Input, "short out");
   end Test_Angles;

   procedure Test_Any_Dim (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Any_Dim (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      E, P : Natural;
      Err  : Error;
      Sig  : constant Sg.Signature := Sg.Sedenion;
   begin
      --  Given standard algebras of 16, 32 and 64 elements, then the
      --  two-term counts are 84/42, 588/294 and 3036/1518.
      ZD.Two_Term_Zero_Divisor_Count (4, E, P, Err);
      Assert (E = 84 and then P = 42, "dim 16");
      ZD.Two_Term_Zero_Divisor_Count (5, E, P, Err);
      Assert (E = 588 and then P = 294, "dim 32");
      ZD.Two_Term_Zero_Divisor_Count (6, E, P, Err);
      Assert (E = 3036 and then P = 1518, "dim 64");
      ZD.Two_Term_Zero_Divisor_Count (7, E, P, Err);
      Assert (Err.Kind = Invalid_Input, "levels above 6");
      declare
         Planes : ZD.Plane_List (0 .. 293);
         N      : Natural;
      begin
         ZD.Two_Term_Zero_Divisor_Planes (5, Planes, N, Err);
         Assert (N = 294 and then Err.Kind = No_Error, "planes of dim 32");
      end;
      --  Given e1 + e10 in the sedenions, then it is a zero divisor with an
      --  annihilator of dimension 4, and 1 is not.
      declare
         V    : ZD.Int_Array (0 .. 15) := [others => 0];
         W    : ZD.Int_Array (0 .. 255);
         Outv : ZD.Int_Array (0 .. 255);
         B    : Boolean;
         Cnt  : Natural;
      begin
         V (1) := 1;
         V (10) := 1;
         ZD.Is_Zero_Divisor_In (Sig, ZD.Left, V, W, B, Err);
         Assert (B and then Err.Kind = No_Error, "e1 + e10");
         ZD.Annihilator_In (Sig, ZD.Left, V, W, Outv, Cnt, Err);
         Assert (Cnt = 4, "annihilator dimension");
         V := [0 => 1, others => 0];
         ZD.Is_Zero_Divisor_In (Sig, ZD.Left, V, W, B, Err);
         Assert (not B, "one is not a zero divisor");
         ZD.Is_Zero_Divisor_In (Sig, ZD.Left, V (0 .. 14), W, B, Err);
         Assert (Err.Kind = Invalid_Input, "short v");
      end;
      --  Given dimension 32, a two-term element is found by the exact test.
      declare
         Sig32 : constant Sg.Signature :=
           (Gammas => [-1, -1, -1, -1, -1, 0], Levels => 5);
         V     : ZD.Int_Array (0 .. 31) := [others => 0];
         W     : ZD.Int_Array (0 .. 1023);
         B     : Boolean;
         Pl    : ZD.Plane_List (0 .. 293);
         N     : Natural;
         Found : Boolean := False;
      begin
         ZD.Two_Term_Zero_Divisor_Planes (5, Pl, N, Err);
         V (Pl (0) (1)) := 1;
         V (Pl (0) (2)) := 1;
         ZD.Is_Zero_Divisor_In (Sig32, ZD.Left, V, W, B, Err);
         if B then
            Found := True;
         else
            V (Pl (0) (2)) := -1;
            ZD.Is_Zero_Divisor_In (Sig32, ZD.Left, V, W, B, Err);
            Found := B;
         end if;
         Assert (Found, "a plane of dim 32 holds a zero divisor");
      end;
   end Test_Any_Dim;

   overriding
   procedure Register_Tests (T : in out Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Test_Replay'Access, "symmetry fixtures replay");
      Register_Routine (T, Test_Overflow'Access, "symmetry overflow");
      Register_Routine
        (T, Test_Div_Rem'Access, "octonion division with remainder");
      Register_Routine (T, Test_Angles'Access, "annihilator angles replay");
      Register_Routine (T, Test_Any_Dim'Access, "zero divisors any dimension");
   end Register_Tests;

   overriding
   function Name (T : Test_Case) return AUnit.Message_String
   is (AUnit.Format ("Symmetry"));

end Symmetry_Tests;
