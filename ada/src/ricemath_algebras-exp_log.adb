with Ada.Numerics;
with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Algebras.Real_Types;

package body Ricemath_Algebras.Exp_Log is
   package M is new Ada.Numerics.Generic_Elementary_Functions (Real);
   package F is new Ricemath_Algebras.Real_Types (Real);
   Arithmetic_Failure : exception;
   Name_A             : aliased constant String := "a";
   Name_P             : aliased constant String := "p";
   Name_Out           : aliased constant String := "out";
   Bad_P              : aliased constant String := "must be finite";
   Bad_Out            : aliased constant String :=
     "must hold at least the dimension of the signature";
   Zero_Text          : aliased constant String := "zero has no logarithm";
   Cone_Text          : aliased constant String :=
     "outside the logarithm cone";
   Null_Text          : aliased constant String :=
     "a null vector requires a positive real part";
   Ln2_C64            : constant Long_Float := 0.69314718055994530942;
   type Code is (Ex, Lo, Si, Co, Sh, Ch);
   function Checked (X : Real) return Real
   is (if F.Is_Finite (X) then X else raise Arithmetic_Failure);
   function Add (X, Y : Real) return Real
   is (Checked (X + Y));
   function Mul (X, Y : Real) return Real
   is (Checked (X * Y));
   function Quot (X, Y : Real) return Real
   is (Checked (X / Y));
   function Check_Out (Sig : Signature; O : Element) return Error
   is (if O'Length < Dim (Sig)
       then Invalid (Name_Out'Access, Bad_Out'Access)
       else (Kind => No_Error));
   function Maximum (A : Element) return Real;
   function Maximum (A : Element) return Real is
      V : Real := 0.0;
   begin
      for X of A loop
         V := Real'Max (V, abs X);
      end loop;
      return V;
   end Maximum;
   function Vector_Norm
     (Sig : Signature; A : Element; Power : Integer) return Real;
   function Vector_Norm
     (Sig : Signature; A : Element; Power : Integer) return Real
   is
      Q, U, Square, Term : Real := 0.0;
   begin
      for I in 1 .. A'Length - 1 loop
         U := Checked (F.Scale2 (A (A'First + I), -Power));
         Square := Mul (U, U);
         Term := Mul (Real (C.Weight (Sig, I)), Square);
         Q := Add (Q, Term);
      end loop;
      return Q;
   end Vector_Norm;
   function Positive_Norm
     (Sig : Signature; A : Element; Power : Integer) return Boolean;
   function Positive_Norm
     (Sig : Signature; A : Element; Power : Integer) return Boolean
   is
      Positive_Sum, Negative_Sum, U, Square : Real := 0.0;
   begin
      for I in 0 .. A'Length - 1 loop
         U := Checked (F.Scale2 (A (A'First + I), -Power));
         Square := Mul (U, U);
         case C.Weight (Sig, I) is
            when 1      =>
               Positive_Sum := Add (Positive_Sum, Square);

            when -1     =>
               Negative_Sum := Add (Negative_Sum, Square);

            when others =>
               null;
         end case;
      end loop;
      return Positive_Sum > Negative_Sum;
   end Positive_Norm;
   procedure Factors
     (Sig : Signature; A : Element; Hyper : Boolean; First, Second : out Real);
   procedure Factors
     (Sig : Signature; A : Element; Hyper : Boolean; First, Second : out Real)
   is
      V     : constant Real := Maximum (A (A'First + 1 .. A'Last));
      Q, T  : Real;
      Power : Integer;
   begin
      First := 1.0;
      Second := 1.0;
      if V = 0.0 then
         return;
      end if;
      Power := F.Exponent (V);
      Q := Vector_Norm (Sig, A, Power);
      if Q = 0.0 then
         return;
      end if;
      T := Checked (F.Scale2 (Checked (M.Sqrt (abs Q)), Power));
      if (Q > 0.0) = Hyper then
         First := Checked (M.Cos (T));
         Second := Quot (M.Sin (T), T);
      else
         First := Checked (M.Cosh (T));
         Second := Quot (Checked (M.Sinh (T)), T);
      end if;
   end Factors;
   procedure Log_Parts
     (Sig           : Signature;
      A             : Element;
      First, Second : out Real;
      Power         : out Integer;
      E             : out Error);
   procedure Log_Parts
     (Sig           : Signature;
      A             : Element;
      First, Second : out Real;
      Power         : out Integer;
      E             : out Error)
   is
      V                           : constant Real := Maximum (A);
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
      Q := Vector_Norm (Sig, A, Power);
      Shift := Mul (Real (Power), Real (Ln2_C64));
      if Q > 0.0 then
         T := Checked (M.Sqrt (Q));
         First := Mul (0.5, Checked (M.Log (Add (Mul (R, R), Q))));
         Second := Quot (M.Arctan (T, R), T);
      elsif Q < 0.0 then
         T := Checked (M.Sqrt (Checked (-Q)));
         if R <= T or else not Positive_Norm (Sig, A, Power) then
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
   procedure Apply
     (Op  : Code;
      Sig : Signature;
      A   : Element;
      O   : in out Element;
      E   : out Error);
   procedure Apply
     (Op  : Code;
      Sig : Signature;
      A   : Element;
      O   : in out Element;
      E   : out Error)
   is
      First, Derivative, FC, FS, SR, CR, X : Real;
      Power                                : Integer := 0;
   begin
      E := C.Check (Sig, Name_A'Access, A);
      if E.Kind = No_Error then
         E := Check_Out (Sig, O);
      end if;
      if E.Kind /= No_Error then
         return;
      end if;
      if Op = Lo then
         Log_Parts (Sig, A, First, FS, Power, E);
         if E.Kind /= No_Error then
            return;
         end if;
         Derivative := 1.0;
      elsif Op = Ex then
         Factors (Sig, A, True, FC, FS);
         Derivative := Checked (M.Exp (A (A'First)));
         First := Mul (Derivative, FC);
      else
         if Op in Sh | Ch then
            SR := Checked (M.Sinh (A (A'First)));
            CR := Checked (M.Cosh (A (A'First)));
         else
            SR := Checked (M.Sin (A (A'First)));
            CR := Checked (M.Cos (A (A'First)));
         end if;
         First := (if Op in Si | Sh then SR else CR);
         Derivative :=
           (if Op in Si | Sh then CR elsif Op = Co then Checked (-SR) else SR);
         Factors (Sig, A, Op in Sh | Ch, FC, FS);
         First := Mul (First, FC);
      end if;
      O (O'First) := First;
      for I in 1 .. A'Length - 1 loop
         X := A (A'First + I);
         if Op = Lo then
            X := Checked (F.Scale2 (X, -Power));
         end if;
         X := Mul (FS, X);
         if Op /= Lo then
            X := Mul (Derivative, X);
         end if;
         O (O'First + I) := X;
      end loop;
   exception
      when Arithmetic_Failure | Constraint_Error | Ada.Numerics.Argument_Error
      =>
         E := Overflow;
   end Apply;
   procedure Exp
     (Sig : Signature; A : Element; O : in out Element; E : out Error) is
   begin
      Apply (Ex, Sig, A, O, E);
   end Exp;
   procedure Ln
     (Sig : Signature; A : Element; O : in out Element; E : out Error) is
   begin
      Apply (Lo, Sig, A, O, E);
   end Ln;
   procedure Sin
     (Sig : Signature; A : Element; O : in out Element; E : out Error) is
   begin
      Apply (Si, Sig, A, O, E);
   end Sin;
   procedure Cos
     (Sig : Signature; A : Element; O : in out Element; E : out Error) is
   begin
      Apply (Co, Sig, A, O, E);
   end Cos;
   procedure Sinh
     (Sig : Signature; A : Element; O : in out Element; E : out Error) is
   begin
      Apply (Sh, Sig, A, O, E);
   end Sinh;
   procedure Cosh
     (Sig : Signature; A : Element; O : in out Element; E : out Error) is
   begin
      Apply (Ch, Sig, A, O, E);
   end Cosh;
   procedure Powf
     (Sig : Signature;
      A   : Element;
      P   : Real;
      O   : in out Element;
      E   : out Error)
   is
      V : Element (0 .. Dim (Sig) - 1);
   begin
      E := C.Check (Sig, Name_A'Access, A);
      if E.Kind /= No_Error then
         return;
      end if;
      if not F.Is_Finite (P) then
         E := Invalid (Name_P'Access, Bad_P'Access);
         return;
      end if;
      E := Check_Out (Sig, O);
      if E.Kind /= No_Error then
         return;
      end if;
      Ln (Sig, A, V, E);
      if E.Kind /= No_Error then
         return;
      end if;
      for X of V loop
         X := Mul (P, X);
      end loop;
      Exp (Sig, V, O, E);
   exception
      when Arithmetic_Failure | Constraint_Error =>
         E := Overflow;
   end Powf;
end Ricemath_Algebras.Exp_Log;
