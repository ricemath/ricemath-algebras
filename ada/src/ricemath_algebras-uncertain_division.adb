with Ricemath_Algebras.Division;
with Ricemath_Algebras.Matrix;

package body Ricemath_Algebras.Uncertain_Division is
   package D is new Ricemath_Algebras.Division (Real);
   package M is new Ricemath_Algebras.Matrix (Real);

   Name_A     : aliased constant String := "a";
   Name_B     : aliased constant String := "b";
   Name_O     : aliased constant String := "out";
   Name_Cov   : aliased constant String := "cov";
   Name_Steps : aliased constant String := "steps";
   Name_In    : aliased constant String := "inputs";
   Why_Size   : aliased constant String := "must hold Dim * Dim values";
   Why_Cov    : aliased constant String :=
     "must be finite, symmetric and positive";
   Why_Range  : aliased constant String := "input number out of range";
   Why_Code   : aliased constant String := "unknown step code";
   Why_Stack  : aliased constant String := "too few elements on the stack";
   Why_One    : aliased constant String :=
     "the expression must leave exactly one element";
   Why_Count  : aliased constant String :=
     "inputs and covs must hold input_count elements";
   Why_Sum    : aliased constant String := "overflow in a sum";

   function Finite (X : Real) return Boolean
   is (abs X <= Real'Last);

   function Gemm
     (A : Element; R, K : Natural; B : Element; W : Natural; Scale : Real)
      return Element;
   --  Scale * A (R x K) * B (K x W), row-major, both from index 0 up.
   function Gemm
     (A : Element; R, K : Natural; B : Element; W : Natural; Scale : Real)
      return Element
   is
      O : Element (0 .. R * W - 1) := [others => 0.0];
   begin
      for I in 0 .. R - 1 loop
         for L in 0 .. K - 1 loop
            declare
               X : constant Real := Scale * A (A'First + I * K + L);
            begin
               for J in 0 .. W - 1 loop
                  O (I * W + J) := O (I * W + J) + X * B (B'First + L * W + J);
               end loop;
            end;
         end loop;
      end loop;
      return O;
   end Gemm;

   function Sandwich (J : Element; N : Natural; C : Element) return Element;
   --  J C J^T for J (N x N).
   function Sandwich (J : Element; N : Natural; C : Element) return Element is
      JT : Element (0 .. N * N - 1);
   begin
      for I in 0 .. N - 1 loop
         for K in 0 .. N - 1 loop
            JT (K * N + I) := J (J'First + I * N + K);
         end loop;
      end loop;
      return Gemm (Gemm (J, N, N, C, N, 1.0), N, N, JT, N, 1.0);
   end Sandwich;

   function Check_Cov (N : Natural; C : Element) return Error;
   function Check_Cov (N : Natural; C : Element) return Error is
      F : constant Natural := C'First;
   begin
      if C'Length /= N * N then
         return Invalid (Name_Cov'Access, Why_Size'Access);
      end if;
      for X of C loop
         if not Finite (X) then
            return Invalid (Name_Cov'Access, Why_Cov'Access);
         end if;
      end loop;
      for I in 0 .. N - 1 loop
         if C (F + I * N + I) < 0.0 then
            return Invalid (Name_Cov'Access, Why_Cov'Access);
         end if;
         for J in 0 .. I - 1 loop
            declare
               Dij : constant Real := C (F + I * N + J);
               Dji : constant Real := C (F + J * N + I);
            begin
               if abs (Dij - Dji) > 1.0e-9 * (abs Dij + abs Dji)
                 or else Dij * Dij
                         > C (F + I * N + I)
                           * C (F + J * N + J)
                           * (1.0 + 1.0e-9)
               then
                  return Invalid (Name_Cov'Access, Why_Cov'Access);
               end if;
            end;
         end loop;
      end loop;
      return (Kind => No_Error);
   end Check_Cov;

   --  -R(inv) L(inv), the Jacobian of the inverse at A.
   procedure Inverse_Jacobian
     (Sig : Signature; A : Element; J : out Element; E : out Error);
   procedure Inverse_Jacobian
     (Sig : Signature; A : Element; J : out Element; E : out Error)
   is
      N   : constant Natural := Dim (Sig);
      Inv : D.Element (0 .. N - 1) := [others => 0.0];
      L   : M.Element (0 .. N * N - 1) := [others => 0.0];
      R   : M.Element (0 .. N * N - 1) := [others => 0.0];
   begin
      J := [others => 0.0];
      D.Inverse (Sig, D.Element (A), Inv, E);
      if E.Kind /= No_Error then
         return;
      end if;
      M.Left_Mul_Matrix (Sig, M.Element (Inv), L, E);
      if E.Kind /= No_Error then
         return;
      end if;
      M.Right_Mul_Matrix (Sig, M.Element (Inv), R, E);
      if E.Kind /= No_Error then
         return;
      end if;
      J := Gemm (Element (R), N, N, Element (L), N, -1.0);
   end Inverse_Jacobian;

   procedure Quotient
     (Sig      : Signature;
      A, Cov_A : Element;
      B, Cov_B : Element;
      Right    : Boolean;
      O, Cov   : in out Element;
      E        : out Error);
   procedure Quotient
     (Sig      : Signature;
      A, Cov_A : Element;
      B, Cov_B : Element;
      Right    : Boolean;
      O, Cov   : in out Element;
      E        : out Error)
   is
      N  : constant Natural := Dim (Sig);
      Q  : D.Element (0 .. N - 1) := [others => 0.0];
      Ca : constant Element (0 .. N * N - 1) := Cov_A (Cov_A'Range);
   begin
      E := D.C.Check (Sig, Name_A'Access, D.Element (A));
      if E.Kind = No_Error then
         E := D.C.Check (Sig, Name_B'Access, D.Element (B));
      end if;
      if E.Kind = No_Error then
         E := Check_Cov (N, Cov_A);
      end if;
      if E.Kind = No_Error then
         E := Check_Cov (N, Cov_B);
      end if;
      if E.Kind = No_Error and then O'Length /= N then
         E := Invalid (Name_O'Access, Why_Size'Access);
      end if;
      if E.Kind = No_Error and then Cov'Length < N * N then
         E := Invalid (Name_Cov'Access, Why_Size'Access);
      end if;
      if E.Kind /= No_Error then
         return;
      end if;
      if Right then
         D.Div_Right (Sig, D.Element (A), D.Element (B), Q, E);
      else
         D.Div_Left (Sig, D.Element (A), D.Element (B), Q, E);
      end if;
      if E.Kind /= No_Error then
         return;
      end if;
      declare
         Inv : D.Element (0 .. N - 1) := [others => 0.0];
         Mm  : M.Element (0 .. N * N - 1) := [others => 0.0];
         Ma  : M.Element (0 .. N * N - 1) := [others => 0.0];
         Ji  : Element (0 .. N * N - 1);
      begin
         D.Inverse (Sig, D.Element (B), Inv, E);
         if E.Kind /= No_Error then
            return;
         end if;
         --  right: d/da = R(inv), d/db = L(a) J_inv.
         --  left:  d/da = L(inv), d/db = R(a) J_inv.
         if Right then
            M.Right_Mul_Matrix (Sig, M.Element (Inv), Mm, E);
            if E.Kind = No_Error then
               M.Left_Mul_Matrix (Sig, M.Element (A), Ma, E);
            end if;
         else
            M.Left_Mul_Matrix (Sig, M.Element (Inv), Mm, E);
            if E.Kind = No_Error then
               M.Right_Mul_Matrix (Sig, M.Element (A), Ma, E);
            end if;
         end if;
         if E.Kind = No_Error then
            Inverse_Jacobian (Sig, B, Ji, E);
         end if;
         if E.Kind /= No_Error then
            return;
         end if;
         declare
            C1 : constant Element := Sandwich (Element (Mm), N, Ca);
            Jb : constant Element := Gemm (Element (Ma), N, N, Ji, N, 1.0);
            C2 : constant Element := Sandwich (Jb, N, Cov_B);
         begin
            for I in 0 .. N - 1 loop
               O (O'First + I) := Q (I);
            end loop;
            for I in 0 .. N * N - 1 loop
               Cov (Cov'First + I) := C1 (I) + C2 (I);
            end loop;
         end;
      end;
   end Quotient;

   procedure Div_Right_U
     (Sig      : Signature;
      A, Cov_A : Element;
      B, Cov_B : Element;
      O, Cov   : in out Element;
      E        : out Error) is
   begin
      Quotient (Sig, A, Cov_A, B, Cov_B, True, O, Cov, E);
   end Div_Right_U;

   procedure Div_Left_U
     (Sig      : Signature;
      A, Cov_A : Element;
      B, Cov_B : Element;
      O, Cov   : in out Element;
      E        : out Error) is
   begin
      Quotient (Sig, A, Cov_A, B, Cov_B, False, O, Cov, E);
   end Div_Left_U;

   --  The stack depth that Steps need, or an error.
   procedure Check_Steps
     (Steps  : Step_Array;
      Inputs : Natural;
      Depth  : out Natural;
      E      : out Error);
   procedure Check_Steps
     (Steps : Step_Array; Inputs : Natural; Depth : out Natural; E : out Error)
   is
      Cur   : Natural := 0;
      Arity : Natural;
   begin
      Depth := 0;
      E := (Kind => No_Error);
      for S of Steps loop
         Arity := 0;
         if S >= 0 then
            if S >= Inputs then
               E := Invalid (Name_Steps'Access, Why_Range'Access);
               return;
            end if;
         elsif S in Step_Mul | Step_Add | Step_Sub then
            Arity := 2;
         elsif S in Step_Neg | Step_Conj | Step_Inv then
            Arity := 1;
         else
            E := Invalid (Name_Steps'Access, Why_Code'Access);
            return;
         end if;
         if Cur < Arity then
            E := Invalid (Name_Steps'Access, Why_Stack'Access);
            return;
         end if;
         Cur := Cur - Arity + 1;
         Depth := Natural'Max (Depth, Cur);
      end loop;
      if Cur /= 1 then
         E := Invalid (Name_Steps'Access, Why_One'Access);
      end if;
   end Check_Steps;

   procedure Check_Inputs
     (Sig         : Signature;
      Steps       : Step_Array;
      Inputs      : Element;
      Covs        : Element;
      Input_Count : Natural;
      O, Cov      : Element;
      Depth       : out Natural;
      E           : out Error);
   procedure Check_Inputs
     (Sig         : Signature;
      Steps       : Step_Array;
      Inputs      : Element;
      Covs        : Element;
      Input_Count : Natural;
      O, Cov      : Element;
      Depth       : out Natural;
      E           : out Error)
   is
      N : constant Natural := Dim (Sig);
   begin
      Check_Steps (Steps, Input_Count, Depth, E);
      if E.Kind = No_Error
        and then (Inputs'Length /= Input_Count * N
                  or else Covs'Length /= Input_Count * N * N)
      then
         E := Invalid (Name_In'Access, Why_Count'Access);
      end if;
      if E.Kind = No_Error and then O'Length /= N then
         E := Invalid (Name_O'Access, Why_Size'Access);
      end if;
      if E.Kind = No_Error and then Cov'Length < N * N then
         E := Invalid (Name_Cov'Access, Why_Size'Access);
      end if;
      for K in 0 .. Input_Count - 1 loop
         exit when E.Kind /= No_Error;
         E :=
           D.C.Check
             (Sig,
              Name_In'Access,
              D.Element
                (Inputs
                   (Inputs'First + K * N .. Inputs'First + K * N + N - 1)));
         if E.Kind = No_Error then
            E :=
              Check_Cov
                (N,
                 Covs
                   (Covs'First
                    + K * N * N
                    .. Covs'First + (K + 1) * N * N - 1));
         end if;
      end loop;
   end Check_Inputs;

   function Negate_All (X : Element) return Element;
   function Negate_All (X : Element) return Element is
      R : Element := X;
   begin
      for Q of R loop
         Q := -Q;
      end loop;
      return R;
   end Negate_All;

   function Conjugate_Value (X : Element) return Element;
   function Conjugate_Value (X : Element) return Element is
      R : Element := X;
   begin
      for I in R'First + 1 .. R'Last loop
         R (I) := -R (I);
      end loop;
      return R;
   end Conjugate_Value;

   function Conjugate_Jacobian
     (X : Element; N, Width : Natural) return Element;
   function Conjugate_Jacobian
     (X : Element; N, Width : Natural) return Element
   is
      R : Element := X;
   begin
      for I in 1 .. N - 1 loop
         for C in 0 .. Width - 1 loop
            R (I * Width + C) := -R (I * Width + C);
         end loop;
      end loop;
      return R;
   end Conjugate_Jacobian;

   function Output_Covariance
     (Jr : Element; Covs : Element; N, Width, Input_Count : Natural)
      return Element;
   function Output_Covariance
     (Jr : Element; Covs : Element; N, Width, Input_Count : Natural)
      return Element
   is
      Cv : Element (0 .. N * N - 1) := [others => 0.0];
   begin
      for K in 0 .. Input_Count - 1 loop
         declare
            Jm : Element (0 .. N * N - 1);
         begin
            for R in 0 .. N - 1 loop
               for C in 0 .. N - 1 loop
                  Jm (R * N + C) := Jr (R * Width + K * N + C);
               end loop;
            end loop;
            declare
               S : constant Element :=
                 Sandwich
                   (Jm,
                    N,
                    Covs
                      (Covs'First
                       + K * N * N
                       .. Covs'First + (K + 1) * N * N - 1));
            begin
               for Q in Cv'Range loop
                  Cv (Q) := Cv (Q) + S (Q - Cv'First);
               end loop;
            end;
         end;
      end loop;
      return Cv;
   end Output_Covariance;

   procedure Copy_Out (Dest : in out Element; Src : Element; Count : Natural);
   procedure Copy_Out (Dest : in out Element; Src : Element; Count : Natural) is
   begin
      for I in 0 .. Count - 1 loop
         Dest (Dest'First + I) := Src (Src'First + I);
      end loop;
   end Copy_Out;

   procedure Evaluate_U
     (Sig         : Signature;
      Steps       : Step_Array;
      Inputs      : Element;
      Covs        : Element;
      Input_Count : Natural;
      O, Cov      : in out Element;
      E           : out Error)
   is
      N     : constant Natural := Dim (Sig);
      Width : constant Natural := Input_Count * N;
      Depth : Natural;
   begin
      Check_Inputs (Sig, Steps, Inputs, Covs, Input_Count, O, Cov, Depth, E);
      if E.Kind /= No_Error then
         return;
      end if;
      declare
         Vals : Element (0 .. Depth * N - 1) := [others => 0.0];
         Jacs : Element (0 .. Depth * N * Width - 1) := [others => 0.0];
         Top  : Integer := -1;

         function V (S : Natural) return Element;
         function V (S : Natural) return Element is
            R : constant Element (0 .. N - 1) := Vals (S * N .. S * N + N - 1);
         begin
            return R;
         end V;
         function J (S : Natural) return Element;
         function J (S : Natural) return Element is
            R : constant Element (0 .. N * Width - 1) :=
              Jacs (S * N * Width .. (S + 1) * N * Width - 1);
         begin
            return R;
         end J;
         procedure Put_J (S : Natural; X : Element);
         procedure Put_J (S : Natural; X : Element) is
         begin
            Jacs (S * N * Width .. (S + 1) * N * Width - 1) := X;
         end Put_J;
         procedure Put_V (S : Natural; X : Element);
         procedure Put_V (S : Natural; X : Element) is
         begin
            Vals (S * N .. S * N + N - 1) := X;
         end Put_V;
      begin
         for Code of Steps loop
            if Code >= 0 then
               Top := Top + 1;
               Put_V
                 (Top,
                  Inputs
                    (Inputs'First
                     + Code * N
                     .. Inputs'First + Code * N + N - 1));
               declare
                  Id : Element (0 .. N * Width - 1) := [others => 0.0];
               begin
                  for R in 0 .. N - 1 loop
                     Id (R * Width + Code * N + R) := 1.0;
                  end loop;
                  Put_J (Top, Id);
               end;
            elsif Code in Step_Mul | Step_Add | Step_Sub then
               declare
                  Va : constant Element := V (Top - 1);
                  Vb : constant Element := V (Top);
                  Ja : constant Element := J (Top - 1);
                  Jb : constant Element := J (Top);
                  R  : D.Element (0 .. N - 1) := [others => 0.0];
                  Nj : Element (0 .. N * Width - 1);
                  Sg : constant Real :=
                    (if Code = Step_Sub then -1.0 else 1.0);
               begin
                  if Code = Step_Mul then
                     D.C.Mul (Sig, D.Element (Va), D.Element (Vb), R, E);
                     if E.Kind /= No_Error then
                        return;
                     end if;
                     declare
                        Mr : M.Element (0 .. N * N - 1) := [others => 0.0];
                        Ml : M.Element (0 .. N * N - 1) := [others => 0.0];
                     begin
                        M.Right_Mul_Matrix (Sig, M.Element (Vb), Mr, E);
                        if E.Kind = No_Error then
                           M.Left_Mul_Matrix (Sig, M.Element (Va), Ml, E);
                        end if;
                        if E.Kind /= No_Error then
                           return;
                        end if;
                        Nj := Gemm (Element (Mr), N, N, Ja, Width, 1.0);
                        declare
                           Nb : constant Element :=
                             Gemm (Element (Ml), N, N, Jb, Width, 1.0);
                        begin
                           for I in Nj'Range loop
                              Nj (I) := Nj (I) + Nb (I);
                           end loop;
                        end;
                     end;
                  else
                     for I in 0 .. N - 1 loop
                        R (I) := Va (I) + Sg * Vb (I);
                        if not Finite (R (I)) then
                           E := No_Value_Error (Why_Sum'Access);
                           return;
                        end if;
                     end loop;
                     for I in Nj'Range loop
                        Nj (I) := Ja (I) + Sg * Jb (I);
                     end loop;
                  end if;
                  Top := Top - 1;
                  Put_V (Top, Element (R));
                  Put_J (Top, Nj);
               end;
            elsif Code = Step_Neg then
               Put_V (Top, Negate_All (V (Top)));
               Put_J (Top, Negate_All (J (Top)));
            elsif Code = Step_Conj then
               Put_V (Top, Conjugate_Value (V (Top)));
               Put_J (Top, Conjugate_Jacobian (J (Top), N, Width));
            else
               declare
                  Nv : constant Element := V (Top);
                  Jm : Element (0 .. N * N - 1);
                  R  : D.Element (0 .. N - 1) := [others => 0.0];
               begin
                  Inverse_Jacobian (Sig, Nv, Jm, E);
                  if E.Kind = No_Error then
                     D.Inverse (Sig, D.Element (Nv), R, E);
                  end if;
                  if E.Kind /= No_Error then
                     return;
                  end if;
                  Put_V (Top, Element (R));
                  Put_J (Top, Gemm (Jm, N, N, J (Top), Width, 1.0));
               end;
            end if;
         end loop;
         Copy_Out (O, Vals, N);
         declare
            Cv : constant Element :=
              Output_Covariance (J (0), Covs, N, Width, Input_Count);
         begin
            Copy_Out (Cov, Cv, N * N);
         end;
      end;
   end Evaluate_U;
end Ricemath_Algebras.Uncertain_Division;
