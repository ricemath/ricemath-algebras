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
   type Code is (Ex, Lo, Si, Co, Sh, Ch);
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
   --  Scale first, then sum in basis order. Keep both norm sides for
   --  the logarithm cone check before signed cancellation.
   procedure Norm_Parts
     (Sg                    : Signature;
      A                     : Element;
      Power                 : Integer;
      Q, Positive, Negative : out Real);
   procedure Norm_Parts
     (Sg                    : Signature;
      A                     : Element;
      Power                 : Integer;
      Q, Positive, Negative : out Real)
   is
      U, Square : Real;
      W         : Integer;
   begin
      Q := 0.0;
      Positive := 0.0;
      Negative := 0.0;
      for I in 0 .. A'Length - 1 loop
         U := Checked (F.Scale2 (A (A'First + I), -Power));
         Square := Mul (U, U);
         W := C.Weight (Sg, I);
         if I /= 0 then
            Q := Add (Q, Mul (Real (W), Square));
         end if;
         if W > 0 then
            Positive := Add (Positive, Square);
         elsif W < 0 then
            Negative := Add (Negative, Square);
         end if;
      end loop;
   end Norm_Parts;
   function Max_Abs (A : Element) return Real;
   function Max_Abs (A : Element) return Real is
      V : Real := 0.0;
   begin
      for X of A loop
         V := Real'Max (V, abs X);
      end loop;
      return V;
   end Max_Abs;
   procedure Factors
     (Sg : Signature; A : Element; Hyper : Boolean; First, Second : out Real);
   procedure Factors
     (Sg : Signature; A : Element; Hyper : Boolean; First, Second : out Real)
   is
      V                        : constant Real :=
        Max_Abs (A (A'First + 1 .. A'Last));
      Q, T, Positive, Negative : Real;
      pragma Unreferenced (Positive, Negative);
      Power                    : Integer;
   begin
      First := 1.0;
      Second := 1.0;
      if V = 0.0 then
         return;
      end if;
      Power := F.Exponent (V);
      Norm_Parts
        (Sg,
         Element'(0 => 0.0) & A (A'First + 1 .. A'Last),
         Power,
         Q,
         Positive,
         Negative);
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
      V                                               : constant Real :=
        Max_Abs (A);
      R, Q, T, Shift, Minus, Plus, Positive, Negative : Real;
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
      Norm_Parts (Sg, A, Power, Q, Positive, Negative);
      Shift := Mul (Real (Power), Real (Ln2_C64));
      if Q > 0.0 then
         T := Checked (M.Sqrt (Q));
         First := Mul (0.5, Checked (M.Log (Add (Mul (R, R), Q))));
         Second := Quot (M.Arctan (T, R), T);
      elsif Q < 0.0 then
         T := Checked (M.Sqrt (Checked (-Q)));
         if R <= T or else Positive <= Negative then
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
     (Op : Code;
      Sg : Signature;
      A  : Element;
      O  : in out Element;
      E  : out Error);
   procedure Apply
     (Op : Code;
      Sg : Signature;
      A  : Element;
      O  : in out Element;
      E  : out Error)
   is
      First, Derivative, FC, FS, SR, CR, X : Real;
      Power                                : Integer := 0;
   begin
      E := C.Check (Sg, Name_A'Access, A);
      if E.Kind = No_Error then
         E := Check_Out (Sg, O);
      end if;
      if E.Kind /= No_Error then
         return;
      end if;
      if Op = Lo then
         Log_Parts (Sg, A, First, FS, Power, E);
         if E.Kind /= No_Error then
            return;
         end if;
         Derivative := 1.0;
      elsif Op = Ex then
         Factors (Sg, A, True, FC, FS);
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
         Factors (Sg, A, Op in Sh | Ch, FC, FS);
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
      when Failed | Constraint_Error | Ada.Numerics.Argument_Error =>
         E := Overflow;
   end Apply;
   procedure Exp
     (Sg : Signature; A : Element; O : in out Element; E : out Error) is
   begin
      Apply (Ex, Sg, A, O, E);
   end Exp;
   procedure Ln
     (Sg : Signature; A : Element; O : in out Element; E : out Error) is
   begin
      Apply (Lo, Sg, A, O, E);
   end Ln;
   procedure Sin
     (Sg : Signature; A : Element; O : in out Element; E : out Error) is
   begin
      Apply (Si, Sg, A, O, E);
   end Sin;
   procedure Cos
     (Sg : Signature; A : Element; O : in out Element; E : out Error) is
   begin
      Apply (Co, Sg, A, O, E);
   end Cos;
   procedure Sinh
     (Sg : Signature; A : Element; O : in out Element; E : out Error) is
   begin
      Apply (Sh, Sg, A, O, E);
   end Sinh;
   procedure Cosh
     (Sg : Signature; A : Element; O : in out Element; E : out Error) is
   begin
      Apply (Ch, Sg, A, O, E);
   end Cosh;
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
