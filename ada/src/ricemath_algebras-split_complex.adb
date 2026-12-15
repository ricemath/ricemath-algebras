with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Algebras.Real_Types;

package body Ricemath_Algebras.Split_Complex is
   package M is new Ada.Numerics.Generic_Elementary_Functions (Real);
   package F is new Ricemath_Algebras.Real_Types (Real);
   Arithmetic_Failure : exception;

   Name_Z      : aliased constant String := "z";
   Name_P      : aliased constant String := "p";
   Name_Rho    : aliased constant String := "rho";
   Name_Phi    : aliased constant String := "phi";
   Bad_Finite  : aliased constant String := "a coefficient is NaN or infinite";
   Bad_Rho     : aliased constant String := "must be finite and nonnegative";
   Bad_Phi     : aliased constant String := "must be finite";
   Sector_Text : aliased constant String := "z must lie in the right sector";
   Closed_Text : aliased constant String :=
     "z must lie in the closed right sector";

   function Checked (X : Real) return Real
   is (if F.Is_Finite (X) then X else raise Arithmetic_Failure);
   function Add (X, Y : Real) return Real
   is (Checked (X + Y));
   function Sub (X, Y : Real) return Real
   is (Checked (X - Y));
   function Mul (X, Y : Real) return Real
   is (Checked (X * Y));

   function Bad (Name : Text; Reason : Text) return Result
   is (Item => [others => 0.0], Err => Invalid (Name, Reason));
   function Failed (Reason : Text) return Result
   is (Item => [others => 0.0], Err => No_Value_Error (Reason));
   function Overflowed return Result
   is (Item => [others => 0.0], Err => Overflow);
   function Good (A, B : Real) return Result
   is (Item => [A, B], Err => (Kind => No_Error));
   function Finite (Z : Pair) return Boolean
   is (F.Is_Finite (Z (1)) and then F.Is_Finite (Z (2)));

   --  ln(1+x) as in Dual: log(y) x / (y - 1) with y = 1 + x.
   function Log1p (X : Real) return Real;
   function Log1p (X : Real) return Real is
      Y : constant Real := Add (1.0, X);
   begin
      --  Rounding in the polar quotient can give X = -1. Rust's
      --  logarithm is then nonfinite; report the same error value.
      if Y <= 0.0 then
         raise Arithmetic_Failure;
      end if;
      return
        (if Y = 1.0
         then X
         else Mul (Checked (M.Log (Y)), Checked (X / Sub (Y, 1.0))));
   end Log1p;

   function Split_Polar (Z : Pair) return Result is
      D, S, Rho, Ratio : Real;
   begin
      if not Finite (Z) then
         return Bad (Name_Z'Access, Bad_Finite'Access);
      elsif Z (1) <= abs Z (2) then
         return Failed (Sector_Text'Access);
      end if;
      D := Sub (Z (1), Z (2));
      S := Add (Z (1), Z (2));
      Rho := Mul (M.Sqrt (D), M.Sqrt (S));
      Ratio := Mul (2.0, Z (2)) / D;
      if not F.Is_Finite (Ratio) then
         return Overflowed;
      end if;
      return Good (Rho, Mul (0.5, Log1p (Ratio)));
   exception
      when Arithmetic_Failure | Constraint_Error =>
         return Overflowed;
   end Split_Polar;

   function Split_From_Polar (Rho, Phi : Real) return Result is
   begin
      if not F.Is_Finite (Rho) or else Rho < 0.0 then
         return Bad (Name_Rho'Access, Bad_Rho'Access);
      elsif not F.Is_Finite (Phi) then
         return Bad (Name_Phi'Access, Bad_Phi'Access);
      end if;
      return Good (Mul (Rho, M.Cosh (Phi)), Mul (Rho, M.Sinh (Phi)));
   exception
      when Arithmetic_Failure | Constraint_Error =>
         return Overflowed;
   end Split_From_Polar;

   function To_Null_Basis (Z : Pair) return Result is
   begin
      if not Finite (Z) then
         return Bad (Name_Z'Access, Bad_Finite'Access);
      end if;
      return Good (Add (Z (1), Z (2)), Sub (Z (1), Z (2)));
   exception
      when Arithmetic_Failure =>
         return Overflowed;
   end To_Null_Basis;

   function To_Null_Basis (Z : Int_Pair) return Int_Result is
      Hi : constant Long_Long_Integer := Long_Long_Integer'Last;
      Lo : constant Long_Long_Integer := Long_Long_Integer'First;
      A  : constant Long_Long_Integer := Z (1);
      B  : constant Long_Long_Integer := Z (2);
   begin
      --  Each test is made before the operation, so none can overflow.
      if (B > 0 and then A > Hi - B) or else (B < 0 and then A < Lo - B) then
         return (Item => [0, 0], Err => Overflow);
      elsif (B < 0 and then A > Hi + B) or else (B > 0 and then A < Lo + B)
      then
         return (Item => [0, 0], Err => Overflow);
      end if;
      return (Item => [A + B, A - B], Err => (Kind => No_Error));
   end To_Null_Basis;

   function From_Null_Basis (P : Pair) return Result is
      S, D : Real;
   begin
      if not Finite (P) then
         return Bad (Name_P'Access, Bad_Finite'Access);
      end if;
      S := Add (P (1), P (2));
      D := Sub (P (1), P (2));
      return Good (Mul (S, 0.5), Mul (D, 0.5));
   exception
      when Arithmetic_Failure =>
         return Overflowed;
   end From_Null_Basis;

   function Split_Sqrt (Z : Pair) return Result is
      S, D, R, Im : Real;
   begin
      if not Finite (Z) then
         return Bad (Name_Z'Access, Bad_Finite'Access);
      elsif Z (1) < abs Z (2) then
         return Failed (Closed_Text'Access);
      end if;
      S := Add (Z (1), Z (2));
      D := Sub (Z (1), Z (2));
      R := Add (M.Sqrt (S), M.Sqrt (D));
      if R <= 0.0 then
         return Good (0.0, 0.0);
      end if;
      Im := Z (2) / R;
      if not F.Is_Finite (Im) then
         return Overflowed;
      end if;
      return Good (Mul (R, 0.5), Im);
   exception
      when Arithmetic_Failure | Constraint_Error =>
         return Overflowed;
   end Split_Sqrt;

   function Split_Sin (Z : Pair) return Result is
   begin
      if not Finite (Z) then
         return Bad (Name_Z'Access, Bad_Finite'Access);
      end if;
      return
        Good
          (Mul (M.Sin (Z (1)), M.Cos (Z (2))),
           Mul (M.Cos (Z (1)), M.Sin (Z (2))));
   exception
      when Arithmetic_Failure | Constraint_Error =>
         return Overflowed;
   end Split_Sin;

   function Split_Cos (Z : Pair) return Result is
   begin
      if not Finite (Z) then
         return Bad (Name_Z'Access, Bad_Finite'Access);
      end if;
      return
        Good
          (Mul (M.Cos (Z (1)), M.Cos (Z (2))),
           -Mul (M.Sin (Z (1)), M.Sin (Z (2))));
   exception
      when Arithmetic_Failure | Constraint_Error =>
         return Overflowed;
   end Split_Cos;
end Ricemath_Algebras.Split_Complex;
