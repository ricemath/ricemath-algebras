with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Algebras.Real_Types;

package body Ricemath_Algebras.Dual is
   package M is new Ada.Numerics.Generic_Elementary_Functions (Real);
   package F is new Ricemath_Algebras.Real_Types (Real);
   Arithmetic_Failure, Domain_Failure : exception;
   Name_X                             : aliased constant String := "x";
   Name_P                             : aliased constant String := "p";
   Bad_X                              : aliased constant String :=
     "a coefficient is NaN or infinite";
   Bad_P                              : aliased constant String :=
     "must be finite";
   Domain_Text                        : aliased constant String :=
     "the derivative does not exist or the power is not real";
   type Operation is (Sin, Cos, Tan, Sh, Ch, Th, At, Sq, Pow, Asn, Acs, Ash, Ach, Ath, Em1, L1p);
   function Log1p (X : Real) return Real;
   function Expm1 (X : Real) return Real;
   function Sech (A : Real) return Real;
   function Evaluate (Op : Operation; A, B, P : Real) return Pair;
   function Execute (Op : Operation; X : Pair; P : Real := 1.0) return Result;
   function Checked (X : Real) return Real
   is (if F.Is_Finite (X) then X else raise Arithmetic_Failure);
   function Add (X, Y : Real) return Real
   is (Checked (X + Y));
   function Sub (X, Y : Real) return Real
   is (Checked (X - Y));
   function Mul (X, Y : Real) return Real
   is (Checked (X * Y));
   function Quot (X, Y : Real) return Real
   is (Checked (X / Y));
   --  Correct the rounding of 1+x before applying the elementary log.
   function Log1p (X : Real) return Real is
      Y : constant Real := Add (1.0, X);
   begin
      if Y = 1.0 then
         return X;
      end if;
      return Mul (Checked (M.Log (Y)), Quot (X, Sub (Y, 1.0)));
   end Log1p;
   --  The local series avoids cancellation in exp(x)-1 near zero.
   function Expm1 (X : Real) return Real is
      Term : Real := X;
      Sum  : Real := X;
   begin
      if abs X >= 0.5 then
         return Sub (Checked (M.Exp (X)), 1.0);
      end if;
      for N in 2 .. 24 loop
         Term := Mul (Term, Quot (X, Real (N)));
         Sum := Add (Sum, Term);
      end loop;
      return Sum;
   end Expm1;
   function Sech (A : Real) return Real is
      H : Real;
   begin
      H := M.Cosh (A);
      if not F.Is_Finite (H) then
         return 0.0;
      end if;
      return Quot (1.0, H);
   exception
      when Constraint_Error =>
         return 0.0;
   end Sech;
   function Evaluate (Op : Operation; A, B, P : Real) return Pair is
      V, D, S, T, R : Real;
   begin
      T := abs A;
      if (Op in Sq | Pow and then A <= 0.0)
        or else (Op in Asn | Acs | Ath and then Sub (1.0, T) <= 0.0)
        or else (Op = Ach and then Sub (A, 1.0) <= 0.0)
        or else (Op = L1p and then Add (1.0, A) <= 0.0)
      then
         raise Domain_Failure;
      end if;
      --  Ada gives values; derivatives keep the Rust operation order.
      V :=
        Checked
          ((case Op is
              when Sin    => M.Sin (A),
              when Cos    => M.Cos (A),
              when Tan    => M.Tan (A),
              when Sh   => M.Sinh (A),
              when Ch   => M.Cosh (A),
              when Th   => M.Tanh (A),
              when At   => M.Arctan (A),
              when Sq   => M.Sqrt (A),
              when Pow   => M."**" (A, P),
              when Asn   => M.Arcsin (A),
              when Acs   => M.Arccos (A),
              when Ash  => M.Arcsinh (A),
              when Ach  => M.Arccosh (A),
              when Ath  => M.Arctanh (A),
              when Em1 => Expm1 (A),
              when L1p  => Log1p (A)));
      case Op is
         when At   =>
            S := (if T <= 1.0 then A else Quot (1.0, A));
            R := Mul (S, S);
            D := Mul (B, Quot ((if T <= 1.0 then 1.0 else R), Add (1.0, R)));

         when Ash  =>
            S := (if T <= 1.0 then T else Quot (1.0, T));
            R := Checked (M.Sqrt (Add (1.0, Mul (S, S))));
            D := Quot (B, (if T <= 1.0 then R else Mul (T, R)));

         when Ach  =>
            if A > Quot (1.0, M.Sqrt (F.Epsilon)) then
               S := Quot (1.0, A);
               R := Checked (M.Sqrt (Mul (Sub (1.0, S), Add (1.0, S))));
               D := Quot (Quot (B, A), R);
               V := Add (Checked (M.Log (A)), Checked (M.Log (2.0)));
            else
               R := Mul (M.Sqrt (Sub (A, 1.0)), M.Sqrt (Add (A, 1.0)));
               D := Quot (B, R);
               V := Log1p (Add (Sub (A, 1.0), R));
            end if;

         when others =>
            S :=
              (if Op in Asn | Acs
               then Checked (M.Sqrt (Mul (Sub (1.0, A), Add (1.0, A))))
               elsif Op = Th
               then Sech (A)
               else 1.0);
            D :=
              (case Op is
                 when Sin    => Mul (B, M.Cos (A)),
                 when Cos    => Checked (-Mul (B, M.Sin (A))),
                 when Tan    => Mul (B, Add (1.0, Mul (V, V))),
                 when Sh   => Mul (B, Checked (M.Cosh (A))),
                 when Ch   => Mul (B, Checked (M.Sinh (A))),
                 when Th   => Mul (B, Mul (S, S)),
                 when Sq   => Quot (B, Mul (2.0, V)),
                 when Pow   => Mul (B, Mul (P, Quot (V, A))),
                 when Asn   => Quot (B, S),
                 when Acs   => Checked (-Quot (B, S)),
                 when Ath  => Quot (Quot (B, Add (1.0, T)), Sub (1.0, T)),
                 when Em1 => Mul (B, Checked (M.Exp (A))),
                 when others => Quot (B, Add (1.0, A)));
      end case;
      return [V, D];
   end Evaluate;
   function Execute (Op : Operation; X : Pair; P : Real := 1.0) return Result
   is
   begin
      if not F.Is_Finite (X (1)) or else not F.Is_Finite (X (2)) then
         return (Err => Invalid (Name_X'Access, Bad_X'Access), others => <>);
      end if;
      if Op = Pow and then not F.Is_Finite (P) then
         return (Err => Invalid (Name_P'Access, Bad_P'Access), others => <>);
      end if;
      return (Item => Evaluate (Op, X (1), X (2), P),
              Err => (Kind => No_Error));
   exception
      when Domain_Failure =>
         return (Err => No_Value_Error (Domain_Text'Access), others => <>);
      when Arithmetic_Failure | Constraint_Error =>
         return (Err => Overflow, others => <>);
   end Execute;
   function Dual_Sin (X : Pair) return Result
   is (Execute (Sin, X));
   function Dual_Cos (X : Pair) return Result
   is (Execute (Cos, X));
   function Dual_Tan (X : Pair) return Result
   is (Execute (Tan, X));
   function Dual_Sinh (X : Pair) return Result
   is (Execute (Sh, X));
   function Dual_Cosh (X : Pair) return Result
   is (Execute (Ch, X));
   function Dual_Tanh (X : Pair) return Result
   is (Execute (Th, X));
   function Dual_Atan (X : Pair) return Result
   is (Execute (At, X));
   function Dual_Sqrt (X : Pair) return Result
   is (Execute (Sq, X));
   function Dual_Powf (X : Pair; P : Real) return Result
   is (Execute (Pow, X, P));
   function Dual_Asin (X : Pair) return Result
   is (Execute (Asn, X));
   function Dual_Acos (X : Pair) return Result
   is (Execute (Acs, X));
   function Dual_Asinh (X : Pair) return Result
   is (Execute (Ash, X));
   function Dual_Acosh (X : Pair) return Result
   is (Execute (Ach, X));
   function Dual_Atanh (X : Pair) return Result
   is (Execute (Ath, X));
   function Dual_Exp_M1 (X : Pair) return Result
   is (Execute (Em1, X));
   function Dual_Ln_1p (X : Pair) return Result
   is (Execute (L1p, X));
end Ricemath_Algebras.Dual;
