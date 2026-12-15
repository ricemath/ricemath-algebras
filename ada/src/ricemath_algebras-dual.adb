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
   function Checked (X : Real) return Real;
   function Add (X, Y : Real) return Real;
   function Sub (X, Y : Real) return Real;
   function Mul (X, Y : Real) return Real;
   function Quot (X, Y : Real) return Real;
   procedure Positive (X : Real);
   function Log1p (X : Real) return Real;
   function Expm1 (X : Real) return Real;
   function Circular_Root (A : Real) return Real;
   function Sech (A : Real) return Real;
   function Arc_Tangent (A, B : Real) return Pair;
   function Arc_Sinh (A, B : Real) return Pair;
   function Arc_Cosh (A, B : Real) return Pair;
   function Inverse_Function (Op : Operation; A, B : Real) return Pair;
   function Evaluate (Op : Operation; A, B, P : Real) return Pair;
   function Execute (Op : Operation; X : Pair; P : Real := 1.0) return Result;

   function Checked (X : Real) return Real is
   begin
      if not F.Is_Finite (X) then
         raise Arithmetic_Failure;
      end if;
      return X;
   end Checked;
   function Add (X, Y : Real) return Real
   is (Checked (X + Y));
   function Sub (X, Y : Real) return Real
   is (Checked (X - Y));
   function Mul (X, Y : Real) return Real
   is (Checked (X * Y));
   function Quot (X, Y : Real) return Real
   is (Checked (X / Y));
   procedure Positive (X : Real) is
   begin
      if X <= 0.0 then
         raise Domain_Failure;
      end if;
   end Positive;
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
   function Circular_Root (A : Real) return Real is
   begin
      Positive (Sub (1.0, abs A));
      return Checked (M.Sqrt (Mul (Sub (1.0, A), Add (1.0, A))));
   end Circular_Root;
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
   function Arc_Tangent (A, B : Real) return Pair is
      S, SQ, D : Real;
   begin
      if abs A <= 1.0 then
         D := Quot (1.0, Add (1.0, Mul (A, A)));
      else
         S := Quot (1.0, A);
         SQ := Mul (S, S);
         D := Quot (SQ, Add (1.0, SQ));
      end if;
      return [Checked (M.Arctan (A)), Mul (B, D)];
   end Arc_Tangent;
   function Arc_Sinh (A, B : Real) return Pair is
      T       : constant Real := abs A;
      H, S, V : Real;
   begin
      --  Scaled hypot(1,t) avoids an overflowing square.
      if T <= 1.0 then
         H := Checked (M.Sqrt (Add (1.0, Mul (T, T))));
      else
         S := Quot (1.0, T);
         H := Mul (T, Checked (M.Sqrt (Add (1.0, Mul (S, S)))));
      end if;
      if T > Quot (1.0, M.Sqrt (F.Epsilon)) then
         V := Add (Checked (M.Log (T)), Checked (M.Log (2.0)));
      else
         S := Quot (T, Add (1.0, H));
         V := Checked (Log1p (Add (T, Mul (T, S))));
      end if;
      if T <= 0.0 then
         V := A;
      elsif A < 0.0 then
         V := Checked (-V);
      end if;
      return [V, Quot (B, H)];
   end Arc_Sinh;
   function Arc_Cosh (A, B : Real) return Pair is
      U, S, R, V, D : Real;
   begin
      Positive (Sub (A, 1.0));
      if A > Quot (1.0, M.Sqrt (F.Epsilon)) then
         S := Quot (1.0, A);
         R := Circular_Root (S);
         V := Add (Checked (M.Log (A)), Checked (M.Log (2.0)));
         D := Quot (Quot (B, A), R);
      else
         U := Sub (A, 1.0);
         R := Mul (M.Sqrt (U), M.Sqrt (Add (A, 1.0)));
         V := Checked (Log1p (Add (U, R)));
         D := Quot (B, R);
      end if;
      return [V, D];
   end Arc_Cosh;
   function Inverse_Function (Op : Operation; A, B : Real) return Pair is
      R, D, T : Real;
   begin
      case Op is
         when Asin   =>
            R := Circular_Root (A);
            return
              [(if A = 0.0 then A else Checked (M.Arctan (A, R))),
               Quot (B, R)];

         when Acos   =>
            R := Circular_Root (A);
            return [Checked (M.Arctan (R, A)), Checked (-Quot (B, R))];

         when Asinh  =>
            return Arc_Sinh (A, B);

         when Acosh  =>
            return Arc_Cosh (A, B);

         when Atanh  =>
            T := abs A;
            Positive (Sub (1.0, T));
            D := Quot (Quot (B, Add (1.0, T)), Sub (1.0, T));
            return [Checked (M.Arctanh (A)), D];

         when Exp_M1 =>
            return [Checked (Expm1 (A)), Mul (B, Checked (M.Exp (A)))];

         when others =>
            D := Add (1.0, A);
            Positive (D);
            return [Checked (Log1p (A)), Quot (B, D)];
      end case;
   end Inverse_Function;
   function Evaluate (Op : Operation; A, B, P : Real) return Pair is
      T, H, V : Real;
   begin
      case Op is
         when Sin    =>
            return [M.Sin (A), Mul (B, M.Cos (A))];

         when Cos    =>
            return [M.Cos (A), Checked (-Mul (B, M.Sin (A)))];

         when Tan    =>
            T := Checked (M.Tan (A));
            return [T, Mul (B, Add (1.0, Mul (T, T)))];

         when Sinh   =>
            V := Checked (M.Sinh (A));
            return [V, Mul (B, Checked (M.Cosh (A)))];

         when Cosh   =>
            V := Checked (M.Cosh (A));
            return [V, Mul (B, Checked (M.Sinh (A)))];

         when Tanh   =>
            H := Sech (A);
            V := Checked (M.Tanh (A));
            return [V, Mul (B, Mul (H, H))];

         when Atan   =>
            return Arc_Tangent (A, B);

         when Sqrt   =>
            Positive (A);
            T := Checked (M.Sqrt (A));
            return [T, Quot (B, Mul (2.0, T))];

         when Powf   =>
            Positive (A);
            V := Checked (M."**" (A, P));
            return [V, Mul (B, Mul (P, Quot (V, A)))];

         when others =>
            return Inverse_Function (Op, A, B);
      end case;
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
      for V of Y loop
         if not F.Is_Finite (V) then
            return (Err => Overflow, others => <>);
         end if;
      end loop;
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
