with Ada.Numerics;
with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Algebras.Real_Types;

package body Ricemath_Algebras.Exp_Log is
   package M is new Ada.Numerics.Generic_Elementary_Functions (Real);
   package F is new Ricemath_Algebras.Real_Types (Real);
   Failed    : exception;
   Name_A    : aliased constant String := "a";
   Name_P    : aliased constant String := "p";
   Name_Out  : aliased constant String := "out";
   Bad_P     : aliased constant String := "must be finite";
   Bad_Out   : aliased constant String :=
     "must hold at least the dimension of the signature";
   Zero_Text : aliased constant String := "zero has no logarithm";
   Cone_Text : aliased constant String := "outside the logarithm cone";
   Null_Text : aliased constant String :=
     "a null vector requires a positive real part";
   Ln2_C64   : constant Long_Float := 0.69314718055994530942;
   function Checked (X : Real) return Real
   is (if F.Is_Finite (X) then X else raise Failed);
   function Add (X, Y : Real) return Real
   is (Checked (X + Y));
   function Mul (X, Y : Real) return Real
   is (Checked (X * Y));
   function Quot (X, Y : Real) return Real
   is (Checked (X / Y));
   function Check_Out (Sg : Signature; O : Element) return Error
   is (if O'Length < Dim (Sg)
       then Invalid (Name_Out'Access, Bad_Out'Access)
       else (Kind => No_Error));
   function Max_Abs (A : Element) return Real;
   function Max_Abs (A : Element) return Real is
      V : Real := 0.0;
   begin
      for X of A loop
         V := Real'Max (V, abs X);
      end loop;
      return V;
   end Max_Abs;
   function Vector_Q
     (Sg : Signature; A : Element; Power : Integer) return Real;
   function Vector_Q (Sg : Signature; A : Element; Power : Integer) return Real
   is
      Q, U, Square, Term : Real := 0.0;
   begin
      for I in 1 .. A'Length - 1 loop
         U := Checked (F.Scale2 (A (A'First + I), -Power));
         Square := Mul (U, U);
         Term := Mul (Real (C.Weight (Sg, I)), Square);
         Q := Add (Q, Term);
      end loop;
      return Q;
   end Vector_Q;
   function Positive
     (Sg : Signature; A : Element; Power : Integer) return Boolean;
   function Positive
     (Sg : Signature; A : Element; Power : Integer) return Boolean
   is
      Sums : array (-1 .. 1) of Real := [others => 0.0];
      U    : Real;
      W    : Integer;
   begin
      for I in 0 .. A'Length - 1 loop
         U := Checked (F.Scale2 (A (A'First + I), -Power));
         W := C.Weight (Sg, I);
         if W /= 0 then
            Sums (W) := Add (Sums (W), Mul (U, U));
         end if;
      end loop;
      return Sums (1) > Sums (-1);
   end Positive;
   procedure Log_Parts
     (Sg            : Signature;
      A             : Element;
      First, Second : out Real;
      Power         : out Integer;
      E             : out Error);
   procedure Log_Parts
     (Sg            : Signature;
      A             : Element;
      First, Second : out Real;
      Power         : out Integer;
      E             : out Error)
   is
      V                           : constant Real := Max_Abs (A);
      R, Q, T, Shift, Minus, Plus : Real;
   begin
      E := (Kind => No_Error);
      First := 0.0;
      Second := 0.0;
      Power := 0;
      if V <= 0.0 then
         E := No_Value_Error (Zero_Text'Access);
         return;
      end if;
      Power := F.Exponent (V);
      R := Checked (F.Scale2 (A (A'First), -Power));
      Q := Vector_Q (Sg, A, Power);
      Shift := Mul (Real (Power), Real (Ln2_C64));
      if Q > 0.0 then
         T := Checked (M.Sqrt (Q));
         First := Mul (0.5, Checked (M.Log (Add (Mul (R, R), Q))));
         Second := Quot (M.Arctan (T, R), T);
      elsif Q < 0.0 then
         T := Checked (M.Sqrt (Checked (-Q)));
         if R <= T or else not Positive (Sg, A, Power) then
            E := No_Value_Error (Cone_Text'Access);
            return;
         end if;
         Minus := Checked (M.Log (Checked (R - T)));
         Plus := Checked (M.Log (Add (R, T)));
         First := Mul (0.5, Add (Minus, Plus));
         Second := Quot (Checked (M.Arctanh (Quot (T, R))), T);
      else
         if R <= 0.0 then
            E := No_Value_Error (Null_Text'Access);
            return;
         end if;
         First := Checked (M.Log (R));
         Second := Quot (1.0, R);
      end if;
      First := Add (First, Shift);
   end Log_Parts;
   procedure Exp
     (Sg : Signature; A : Element; O : in out Element; E : out Error)
   is
      V                        : Real;
      Q, T, FC, FS, Derivative : Real := 1.0;
      Power                    : Integer;
   begin
      E := C.Check (Sg, Name_A'Access, A);
      if E.Kind = No_Error then
         E := Check_Out (Sg, O);
      end if;
      if E.Kind /= No_Error then
         return;
      end if;
      V := Max_Abs (A (A'First + 1 .. A'Last));
      if V /= 0.0 then
         Power := F.Exponent (V);
         Q := Vector_Q (Sg, A, Power);
         if Q /= 0.0 then
            T := Checked (F.Scale2 (Checked (M.Sqrt (abs Q)), Power));
            FC := Checked ((if Q > 0.0 then M.Cos (T) else M.Cosh (T)));
            FS :=
              Quot (Checked ((if Q > 0.0 then M.Sin (T) else M.Sinh (T))), T);
         end if;
      end if;
      Derivative := Checked (M.Exp (A (A'First)));
      O (O'First) := Mul (Derivative, FC);
      for I in 1 .. A'Length - 1 loop
         O (O'First + I) := Mul (Derivative, Mul (FS, A (A'First + I)));
      end loop;
   exception
      when Failed | Constraint_Error | Ada.Numerics.Argument_Error =>
         E := Overflow;
   end Exp;
   procedure Ln
     (Sg : Signature; A : Element; O : in out Element; E : out Error)
   is
      First, FS : Real;
      Power     : Integer;
   begin
      E := C.Check (Sg, Name_A'Access, A);
      if E.Kind = No_Error then
         E := Check_Out (Sg, O);
      end if;
      if E.Kind /= No_Error then
         return;
      end if;
      Log_Parts (Sg, A, First, FS, Power, E);
      if E.Kind /= No_Error then
         return;
      end if;
      O (O'First) := First;
      for I in 1 .. A'Length - 1 loop
         O (O'First + I) :=
           Mul (FS, Checked (F.Scale2 (A (A'First + I), -Power)));
      end loop;
   exception
      when Failed | Constraint_Error | Ada.Numerics.Argument_Error =>
         E := Overflow;
   end Ln;
   procedure Powf
     (Sg : Signature; A : Element; P : Real; O : in out Element; E : out Error)
   is
      V : Element (0 .. Dim (Sg) - 1);
   begin
      E := C.Check (Sg, Name_A'Access, A);
      if E.Kind /= No_Error then
         return;
      end if;
      if not F.Is_Finite (P) then
         E := Invalid (Name_P'Access, Bad_P'Access);
         return;
      end if;
      E := Check_Out (Sg, O);
      if E.Kind /= No_Error then
         return;
      end if;
      Ln (Sg, A, V, E);
      if E.Kind /= No_Error then
         return;
      end if;
      for X of V loop
         X := Mul (P, X);
      end loop;
      Exp (Sg, V, O, E);
   exception
      when Failed | Constraint_Error =>
         E := Overflow;
   end Powf;
end Ricemath_Algebras.Exp_Log;
