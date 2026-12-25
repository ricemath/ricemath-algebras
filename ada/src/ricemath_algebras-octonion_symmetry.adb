with Interfaces;
with Ricemath_Algebras.Cd;
with Ricemath_Algebras.Signatures;

package body Ricemath_Algebras.Octonion_Symmetry
  with
    SPARK_Mode => Off
    --  The body has the same mode as its spec.
is
   use type Interfaces.Unsigned_32;

   function Xr (A, B : Natural) return Natural
   is (Natural (Interfaces.Unsigned_32 (A) xor Interfaces.Unsigned_32 (B)));

   package C is new Ricemath_Algebras.Cd (Long_Float);

   S_M       : aliased constant String := "m";
   S_U       : aliased constant String := "u";
   S_Tol     : aliased constant String := "tol";
   S_Fin     : aliased constant String := "a coefficient is not finite";
   S_Triple  : aliased constant String :=
     "not a basic triple of unit imaginary octonions";
   S_Tol_Why : aliased constant String := "must be finite and not negative";
   S_Zero    : aliased constant String := "a word of the generators is zero";

   function Chk (X : Num) return Num;
   function Chk (X : Num) return Num is
   begin
      if not Valid (X) then
         raise Constraint_Error;
      end if;
      return X;
   end Chk;

   function Add (A, B : Num) return Num
   is (Chk (A + B));
   function Sub (A, B : Num) return Num
   is (Chk (A - B));
   function Mul (A, B : Num) return Num
   is (Chk (A * B));

   function Unit (K : Natural) return Vector8;
   function Unit (K : Natural) return Vector8 is
      R : Vector8 := [others => Zero];
   begin
      R (K) := One;
      return R;
   end Unit;

   function Omul (Lft, Rgt : Vector8) return Vector8;
   function Omul (Lft, Rgt : Vector8) return Vector8 is
      R : Vector8 := [others => Zero];
      K : Natural;
   begin
      for I in 0 .. 7 loop
         for J in 0 .. 7 loop
            K := Xr (I, J);
            declare
               T : constant Num := Mul (Lft (I), Rgt (J));
            begin
               if C.Sign (Signatures.Octonion, I, J) >= 0 then
                  R (K) := Add (R (K), T);
               else
                  R (K) := Sub (R (K), T);
               end if;
            end;
         end loop;
      end loop;
      return R;
   end Omul;

   function Vsub (A, B : Vector8) return Vector8;
   function Vsub (A, B : Vector8) return Vector8 is
      R : Vector8;
   begin
      for I in 0 .. 7 loop
         R (I) := Sub (A (I), B (I));
      end loop;
      return R;
   end Vsub;

   function Dot (A, B : Vector8) return Num;
   function Dot (A, B : Vector8) return Num is
      S : Num := Zero;
   begin
      for I in 0 .. 7 loop
         S := Add (S, Mul (A (I), B (I)));
      end loop;
      return S;
   end Dot;

   function Row (M : Matrix8; I : Natural) return Vector8;
   function Row (M : Matrix8; I : Natural) return Vector8 is
      R : Vector8;
   begin
      for J in 0 .. 7 loop
         R (J) := M (I, J);
      end loop;
      return R;
   end Row;

   function Apply (M : Matrix8; X : Vector8) return Vector8;
   function Apply (M : Matrix8; X : Vector8) return Vector8 is
      R : Vector8;
   begin
      for I in 0 .. 7 loop
         R (I) := Dot (Row (M, I), X);
      end loop;
      return R;
   end Apply;

   function Matmul (A, B : Matrix8) return Matrix8;
   function Matmul (A, B : Matrix8) return Matrix8 is
      R : Matrix8;
      S : Num;
   begin
      for I in 0 .. 7 loop
         for J in 0 .. 7 loop
            S := Zero;
            for K in 0 .. 7 loop
               S := Add (S, Mul (A (I, K), B (K, J)));
            end loop;
            R (I, J) := S;
         end loop;
      end loop;
      return R;
   end Matmul;

   procedure Derivation_Matrix
     (A, B : Vector8; Result : out Matrix8; Err : out Error)
   is
      Three : constant Num := Add (Add (One, One), One);
      AB    : Vector8;
      C1    : Vector8;
   begin
      Err := (Kind => No_Error);
      Result := [others => [others => Zero]];
      AB := Omul (A, B);
      C1 := Vsub (AB, Omul (Lft => B, Rgt => A));
      for J in 0 .. 7 loop
         declare
            X  : constant Vector8 := Unit (J);
            T1 : constant Vector8 := Vsub (Omul (C1, X), Omul (X, C1));
            T2 : constant Vector8 :=
              Vsub (Omul (AB, X), Omul (A, Omul (B, X)));
         begin
            for I in 0 .. 7 loop
               Result (I, J) := Sub (T1 (I), Mul (Three, T2 (I)));
            end loop;
         end;
      end loop;
   exception
      when Constraint_Error =>
         Err := Overflow;
   end Derivation_Matrix;

   function Valid_Matrix (M : Matrix8) return Boolean;
   function Valid_Matrix (M : Matrix8) return Boolean is
   begin
      for I in 0 .. 7 loop
         for J in 0 .. 7 loop
            if not Valid (M (I, J)) then
               return False;
            end if;
         end loop;
      end loop;
      return True;
   end Valid_Matrix;

   function Rule_Gap
     (M : Matrix8; I, J : Natural; Auto : Boolean) return Vector8;
   function Rule_Gap
     (M : Matrix8; I, J : Natural; Auto : Boolean) return Vector8
   is
      Ei  : constant Vector8 := Unit (I);
      Ej  : constant Vector8 := Unit (J);
      Mi  : constant Vector8 := Apply (M, Ei);
      Mj  : constant Vector8 := Apply (M, Ej);
      Lhs : constant Vector8 := Apply (M, Omul (Ei, Ej));
      Rhs : Vector8;
   begin
      if Auto then
         Rhs := Omul (Mi, Mj);
      else
         declare
            P : constant Vector8 := Omul (Mi, Ej);
            Q : constant Vector8 := Omul (Ei, Mj);
         begin
            for K in 0 .. 7 loop
               Rhs (K) := Add (P (K), Q (K));
            end loop;
         end;
      end if;
      return Vsub (Lhs, Rhs);
   end Rule_Gap;

   procedure All_Gaps
     (M : Matrix8; Auto : Boolean; Result : out Boolean; Err : out Error);
   procedure All_Gaps
     (M : Matrix8; Auto : Boolean; Result : out Boolean; Err : out Error) is
   begin
      Result := False;
      Err := (Kind => No_Error);
      if not Valid_Matrix (M) then
         Err :=
           Invalid
             (Text'(S_M'Unrestricted_Access),
              Text'(S_Fin'Unrestricted_Access));
         return;
      end if;
      for I in 0 .. 7 loop
         for J in 0 .. 7 loop
            declare
               G : constant Vector8 := Rule_Gap (M, I, J, Auto);
            begin
               for K in 0 .. 7 loop
                  if G (K) /= Zero then
                     return;
                  end if;
               end loop;
            end;
         end loop;
      end loop;
      Result := True;
   exception
      when Constraint_Error =>
         Result := False;
         Err := Overflow;
   end All_Gaps;

   procedure Largest_Gap
     (M : Matrix8; Auto : Boolean; Result : out Num; Err : out Error);
   procedure Largest_Gap
     (M : Matrix8; Auto : Boolean; Result : out Num; Err : out Error)
   is
      Worst : Num := Zero;
   begin
      Result := Zero;
      Err := (Kind => No_Error);
      if not Valid_Matrix (M) then
         Err :=
           Invalid
             (Text'(S_M'Unrestricted_Access),
              Text'(S_Fin'Unrestricted_Access));
         return;
      end if;
      for I in 0 .. 7 loop
         for J in 0 .. 7 loop
            declare
               G : constant Vector8 := Rule_Gap (M, I, J, Auto);
            begin
               for K in 0 .. 7 loop
                  if Worst < abs G (K) then
                     Worst := abs G (K);
                  end if;
               end loop;
            end;
         end loop;
      end loop;
      Result := Worst;
   exception
      when Constraint_Error =>
         Err := Overflow;
   end Largest_Gap;

   procedure Is_Derivation (M : Matrix8; Result : out Boolean; Err : out Error)
   is
   begin
      All_Gaps (M, False, Result, Err);
   end Is_Derivation;

   procedure Is_Automorphism
     (M : Matrix8; Result : out Boolean; Err : out Error) is
   begin
      All_Gaps (M, True, Result, Err);
   end Is_Automorphism;

   procedure Derivation_Defect (M : Matrix8; Result : out Num; Err : out Error)
   is
   begin
      Largest_Gap (M, False, Result, Err);
   end Derivation_Defect;

   procedure Automorphism_Defect
     (M : Matrix8; Result : out Num; Err : out Error) is
   begin
      Largest_Gap (M, True, Result, Err);
   end Automorphism_Defect;

   procedure Derivation_Basis (Result : out Basis14; Err : out Error) is
      Pairs : constant array (1 .. 14, 1 .. 2) of Natural :=
        [[1, 2],
         [1, 3],
         [1, 4],
         [1, 5],
         [1, 6],
         [1, 7],
         [2, 3],
         [2, 4],
         [2, 5],
         [2, 6],
         [2, 7],
         [4, 5],
         [4, 6],
         [4, 7]];
   begin
      Err := (Kind => No_Error);
      Result := [others => [others => [others => Zero]]];
      for K in 1 .. 14 loop
         Derivation_Matrix
           (Unit (Pairs (K, 1)), Unit (Pairs (K, 2)), Result (K), Err);
         exit when Err.Kind /= No_Error;
      end loop;
   end Derivation_Basis;

   function Word (K : Natural; G : Vector_Triple) return Vector8;
   function Word (K : Natural; G : Vector_Triple) return Vector8 is
   begin
      case K is
         when 0      =>
            return G (1);

         when 1      =>
            return G (2);

         when 2      =>
            return Omul (G (1), G (2));

         when 3      =>
            return G (3);

         when 4      =>
            return Omul (G (1), G (3));

         when 5      =>
            return Omul (G (2), G (3));

         when others =>
            return Omul (Omul (G (1), G (2)), G (3));
      end case;
   end Word;

   function Triple_Matrix (U : Vector_Triple) return Matrix8;
   function Triple_Matrix (U : Vector_Triple) return Matrix8 is
      Base : constant Vector_Triple := [Unit (1), Unit (2), Unit (4)];
      R    : Matrix8 := [others => [others => Zero]];
   begin
      R (0, 0) := One;
      for K in 0 .. 6 loop
         declare
            Src   : constant Vector8 := Word (K, Base);
            Image : constant Vector8 := Word (K, U);
            Idx   : Integer := -1;
         begin
            for I in 0 .. 7 loop
               if Src (I) /= Zero then
                  Idx := I;
                  exit;
               end if;
            end loop;
            if Idx < 0 then
               raise Program_Error with S_Zero;
            end if;
            for Rw in 0 .. 7 loop
               R (Rw, Idx) :=
                 (if Src (Idx) /= One then Chk (-Image (Rw)) else Image (Rw));
            end loop;
         end;
      end loop;
      return R;
   end Triple_Matrix;

   procedure Triple_Impl
     (U      : Vector_Triple;
      Tol    : Num;
      Strict : Boolean;
      Result : out Matrix8;
      Err    : out Error);
   procedure Triple_Impl
     (U      : Vector_Triple;
      Tol    : Num;
      Strict : Boolean;
      Result : out Matrix8;
      Err    : out Error)
   is
      Gaps : array (1 .. 10) of Num;
      Bad  : Boolean := False;
   begin
      Err := (Kind => No_Error);
      Result := [others => [others => Zero]];
      if not Strict and then not (Valid (Tol) and then not (Tol < Zero)) then
         Err :=
           Invalid
             (Text'(S_Tol'Unrestricted_Access),
              Text'(S_Tol_Why'Unrestricted_Access));
         return;
      end if;
      for K in 1 .. 3 loop
         for I in 0 .. 7 loop
            if not Valid (U (K) (I)) then
               Err :=
                 Invalid
                   (Text'(S_U'Unrestricted_Access),
                    Text'(S_Fin'Unrestricted_Access));
               return;
            end if;
         end loop;
      end loop;
      Gaps :=
        [U (1) (0),
         U (2) (0),
         U (3) (0),
         Dot (U (1), U (2)),
         Dot (U (1), U (3)),
         Dot (U (2), U (3)),
         Sub (Dot (U (1), U (1)), One),
         Sub (Dot (U (2), U (2)), One),
         Sub (Dot (U (3), U (3)), One),
         Dot (U (3), Omul (U (1), U (2)))];
      for G of Gaps loop
         if (if Strict then G /= Zero else Tol < abs G) then
            Bad := True;
         end if;
      end loop;
      if Bad then
         Err :=
           Invalid
             (Text'(S_U'Unrestricted_Access),
              Text'(S_Triple'Unrestricted_Access));
         return;
      end if;
      Result := Triple_Matrix (U);
   exception
      when Constraint_Error =>
         Err := Overflow;
   end Triple_Impl;

   procedure Automorphism_From_Triple
     (U : Vector_Triple; Result : out Matrix8; Err : out Error) is
   begin
      Triple_Impl (U, Zero, True, Result, Err);
   end Automorphism_From_Triple;

   procedure Automorphism_From_Triple_Tol
     (U : Vector_Triple; Tol : Num; Result : out Matrix8; Err : out Error) is
   begin
      Triple_Impl (U, Tol, False, Result, Err);
   end Automorphism_From_Triple_Tol;

   procedure Exp_Derivation
     (D : Matrix8; Result : out Matrix8; Defect : out Num; Err : out Error)
   is
      Half  : constant Num := One / Two;
      Norm  : Num := Zero;
      Steps : Natural := 0;
      A     : Matrix8 := D;
      Sum   : Matrix8;
      Term  : Matrix8;
      Ident : Matrix8 := [others => [others => Zero]];
   begin
      Result := [others => [others => Zero]];
      Defect := Zero;
      Err := (Kind => No_Error);
      if not Valid_Matrix (D) then
         Err :=
           Invalid
             (Text'(S_M'Unrestricted_Access),
              Text'(S_Fin'Unrestricted_Access));
         return;
      end if;
      for I in 0 .. 7 loop
         declare
            S : Num := Zero;
         begin
            for J in 0 .. 7 loop
               S := Add (S, abs D (I, J));
            end loop;
            if Norm < S then
               Norm := S;
            end if;
         end;
      end loop;
      while Half < Norm and then Steps < 2000 loop
         Norm := Norm * Half;
         Steps := Steps + 1;
      end loop;
      for I in 0 .. 7 loop
         for J in 0 .. 7 loop
            for S in 1 .. Steps loop
               A (I, J) := A (I, J) * Half;
            end loop;
         end loop;
         Ident (I, I) := One;
      end loop;
      Sum := Ident;
      Term := Ident;
      for K in 1 .. 24 loop
         Term := Matmul (Term, A);
         declare
            Inv : constant Num := One / From_Natural (K);
         begin
            for I in 0 .. 7 loop
               for J in 0 .. 7 loop
                  Term (I, J) := Mul (Term (I, J), Inv);
                  Sum (I, J) := Add (Sum (I, J), Term (I, J));
               end loop;
            end loop;
         end;
      end loop;
      for S in 1 .. Steps loop
         Sum := Matmul (Sum, Sum);
      end loop;
      Largest_Gap (Sum, True, Defect, Err);
      Result := Sum;
   exception
      when Constraint_Error =>
         Err := Overflow;
   end Exp_Derivation;

   procedure Triality_Matrices
     (U : Vector8; Result : out Matrix_Triple; Err : out Error)
   is
      L : Matrix8 := [others => [others => Zero]];
      R : Matrix8 := [others => [others => Zero]];
   begin
      Err := (Kind => No_Error);
      Result := [others => [others => [others => Zero]]];
      for J in 0 .. 7 loop
         declare
            E  : constant Vector8 := Unit (J);
            Lc : constant Vector8 := Omul (U, E);
            Rc : constant Vector8 := Omul (E, U);
         begin
            for I in 0 .. 7 loop
               L (I, J) := Lc (I);
               R (I, J) := Rc (I);
            end loop;
         end;
      end loop;
      Result (1) := L;
      Result (2) := R;
      Result (3) := Matmul (L, R);
   exception
      when Constraint_Error =>
         Err := Overflow;
   end Triality_Matrices;

   procedure Triality_Identity_Holds
     (U, X, Y : Vector8; Result : out Boolean; Err : out Error)
   is
      Lhs : Vector8;
      Rhs : Vector8;
   begin
      Err := (Kind => No_Error);
      Result := False;
      Lhs := Omul (Omul (U, Omul (X, Y)), U);
      Rhs := Omul (Omul (U, X), Omul (Y, U));
      Result := (for all K in 0 .. 7 => Lhs (K) = Rhs (K));
   exception
      when Constraint_Error =>
         Err := Overflow;
   end Triality_Identity_Holds;

end Ricemath_Algebras.Octonion_Symmetry;
