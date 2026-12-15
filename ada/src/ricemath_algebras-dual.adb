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
   type Operation is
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
      Next : Real;
   begin
      if abs X >= 0.5 then
         return Sub (Checked (M.Exp (X)), 1.0);
      end if;
      for N in 2 .. 24 loop
         Term := Mul (Term, Quot (X, Real (N)));
         Next := Add (Sum, Term);
         exit when Next = Sum;
         Sum := Next;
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
      if (Op in Sqrt | Powf and then A <= 0.0)
        or else (Op in Asin | Acos | Atanh and then Sub (1.0, T) <= 0.0)
        or else (Op = Acosh and then Sub (A, 1.0) <= 0.0)
        or else (Op = Ln_1p and then Add (1.0, A) <= 0.0)
      then
         raise Domain_Failure;
      end if;
      --  Elementary values use Ada math; derivatives retain Rust operation order.
      V :=
        Checked
          ((case Op is
              when Sin    => M.Sin (A),
              when Cos    => M.Cos (A),
              when Tan    => M.Tan (A),
              when Sinh   => M.Sinh (A),
              when Cosh   => M.Cosh (A),
              when Tanh   => M.Tanh (A),
              when Atan   => M.Arctan (A),
              when Sqrt   => M.Sqrt (A),
              when Powf   => M."**" (A, P),
              when Asin   => M.Arcsin (A),
              when Acos   => M.Arccos (A),
              when Asinh  => M.Arcsinh (A),
              when Acosh  => M.Arccosh (A),
              when Atanh  => M.Arctanh (A),
              when Exp_M1 => Expm1 (A),
              when Ln_1p  => Log1p (A)));
      case Op is
         when Atan   =>
            S := (if T <= 1.0 then A else Quot (1.0, A));
            R := Mul (S, S);
            D := Mul (B, Quot ((if T <= 1.0 then 1.0 else R), Add (1.0, R)));

         when Asinh  =>
            S := (if T <= 1.0 then T else Quot (1.0, T));
            R := Checked (M.Sqrt (Add (1.0, Mul (S, S))));
            D := Quot (B, (if T <= 1.0 then R else Mul (T, R)));

         when Acosh  =>
            if A > Quot (1.0, M.Sqrt (F.Epsilon)) then
               S := Quot (1.0, A);
               R := Checked (M.Sqrt (Mul (Sub (1.0, S), Add (1.0, S))));
               D := Quot (Quot (B, A), R);
            else
               R := Mul (M.Sqrt (Sub (A, 1.0)), M.Sqrt (Add (A, 1.0)));
               D := Quot (B, R);
            end if;

         when others =>
            S :=
              (if Op in Asin | Acos
               then Checked (M.Sqrt (Mul (Sub (1.0, A), Add (1.0, A))))
               elsif Op = Tanh
               then Sech (A)
               else 1.0);
            D :=
              (case Op is
                 when Sin    => Mul (B, M.Cos (A)),
                 when Cos    => Checked (-Mul (B, M.Sin (A))),
                 when Tan    => Mul (B, Add (1.0, Mul (V, V))),
                 when Sinh   => Mul (B, Checked (M.Cosh (A))),
                 when Cosh   => Mul (B, Checked (M.Sinh (A))),
                 when Tanh   => Mul (B, Mul (S, S)),
                 when Sqrt   => Quot (B, Mul (2.0, V)),
                 when Powf   => Mul (B, Mul (P, Quot (V, A))),
                 when Asin   => Quot (B, S),
                 when Acos   => Checked (-Quot (B, S)),
                 when Atanh  => Quot (Quot (B, Add (1.0, T)), Sub (1.0, T)),
                 when Exp_M1 => Mul (B, Checked (M.Exp (A))),
                 when others => Quot (B, Add (1.0, A)));
      end case;
      return [V, D];
   end Evaluate;
   function Execute (Op : Operation; X : Pair; P : Real := 1.0) return Result
   is
      Y : Pair;
   begin
      if not F.Is_Finite (X (1)) or else not F.Is_Finite (X (2)) then
         return (Err => Invalid (Name_X'Access, Bad_X'Access), others => <>);
      end if;
      if Op = Powf and then not F.Is_Finite (P) then
         return (Err => Invalid (Name_P'Access, Bad_P'Access), others => <>);
      end if;
      Y := Evaluate (Op, X (1), X (2), P);
      return (Item => Y, Err => (Kind => No_Error));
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
   is (Execute (Sinh, X));
   function Dual_Cosh (X : Pair) return Result
   is (Execute (Cosh, X));
   function Dual_Tanh (X : Pair) return Result
   is (Execute (Tanh, X));
   function Dual_Atan (X : Pair) return Result
   is (Execute (Atan, X));
   function Dual_Sqrt (X : Pair) return Result
   is (Execute (Sqrt, X));
   function Dual_Powf (X : Pair; P : Real) return Result
   is (Execute (Powf, X, P));
   function Dual_Asin (X : Pair) return Result
   is (Execute (Asin, X));
   function Dual_Acos (X : Pair) return Result
   is (Execute (Acos, X));
   function Dual_Asinh (X : Pair) return Result
   is (Execute (Asinh, X));
   function Dual_Acosh (X : Pair) return Result
   is (Execute (Acosh, X));
   function Dual_Atanh (X : Pair) return Result
   is (Execute (Atanh, X));
   function Dual_Exp_M1 (X : Pair) return Result
   is (Execute (Exp_M1, X));
   function Dual_Ln_1p (X : Pair) return Result
   is (Execute (Ln_1p, X));
end Ricemath_Algebras.Dual;
