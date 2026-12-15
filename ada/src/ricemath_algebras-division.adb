with Ricemath_Algebras.Real_Types;

package body Ricemath_Algebras.Division is
   package RT is new Ricemath_Algebras.Real_Types (Real);
   Name_A      : aliased constant String := "a";
   Name_B      : aliased constant String := "b";
   Name_C      : aliased constant String := "c";
   Name_X      : aliased constant String := "x";
   Name_Y      : aliased constant String := "y";
   Name_Z      : aliased constant String := "z";
   Zero_Reason : aliased constant String := "the element is 0";
   Norm_Reason : aliased constant String := "the norm is 0";
   function Check (Sig : Signature; Name : Text; A : Element) return Error;
   function Check (Sig : Signature; Name : Text; A : Element) return Error is
      Copy : Element (0 .. Dim (Sig) - 1);
      E    : Error;
   begin
      C.Conj (Sig, A, Copy, E);
      return (if E.Kind = Invalid_Input then Invalid (Name, E.Reason) else E);
   end Check;
   function Check_Out (Sig : Signature; V : Element) return Error;
   function Check_Out (Sig : Signature; V : Element) return Error is
      Copy : Element (V'Range);
      E    : Error;
   begin
      C.Conj (Sig, Element'(0 .. Dim (Sig) - 1 => 0.0), Copy, E);
      return E;
   end Check_Out;
   procedure Quotient
     (Sig  : Signature;
      A, B : Element;
      Left : Boolean;
      O    : in out Element;
      E    : out Error);
   type Defect_Kind is (Comm, Assoc, ML, MR, MM);
   procedure Defect
     (Op          : Defect_Kind;
      Sig         : Signature;
      A, B, Third : Element;
      O           : in out Element;
      E           : out Error);
   procedure Inverse
     (Sig : Signature; A : Element; O : in out Element; E : out Error)
   is
      M     : Real := 0.0;
      N     : Real;
      Power : Integer;
      Y     : Element (0 .. Dim (Sig) - 1);
   begin
      E := Check (Sig, Name_A'Access, A);
      if E.Kind = No_Error then
         E := Check_Out (Sig, O);
      end if;
      if E.Kind /= No_Error then
         return;
      end if;
      for V of A loop
         M := Real'Max (M, RT.Abs_Value (V));
      end loop;
      if M = 0.0 then
         E := No_Value_Error (Zero_Reason'Access);
         return;
      end if;
      Power := -RT.Exponent (M);
      for I in Y'Range loop
         Y (I) := RT.Scale2 (A (A'First + I), Power);
      end loop;
      C.Norm (Sig, Y, N, E);
      if E.Kind /= No_Error then
         return;
      elsif N = 0.0 then
         E := No_Value_Error (Norm_Reason'Access);
         return;
      end if;
      for I in Y'Range loop
         declare
            V     : constant Real := (if I = 0 then Y (I) else -Y (I));
            Q     : constant Real := V / N;
            Value : Real;
         begin
            if not RT.Is_Finite (Q) then
               E := Overflow;
               return;
            end if;
            Value := RT.Scale2 (Q, Power);
            if not RT.Is_Finite (Value) then
               E := Overflow;
               return;
            end if;
            O (O'First + I) := Value;
         end;
      end loop;
   end Inverse;
   procedure Quotient
     (Sig  : Signature;
      A, B : Element;
      Left : Boolean;
      O    : in out Element;
      E    : out Error)
   is
      Inv : Element (0 .. Dim (Sig) - 1);
   begin
      E := Check (Sig, Name_A'Access, A);
      if E.Kind = No_Error then
         E := Check (Sig, Name_B'Access, B);
      end if;
      if E.Kind = No_Error then
         E := Check_Out (Sig, O);
      end if;
      if E.Kind /= No_Error then
         return;
      end if;
      Inverse (Sig, B, Inv, E);
      if E.Kind = No_Error then
         if Left then
            C.Mul (Sig, Inv, A, O, E);
         else
            C.Mul (Sig, A, Inv, O, E);
         end if;
      end if;
   end Quotient;
   procedure Div_Right
     (Sig : Signature; A, B : Element; O : in out Element; E : out Error) is
   begin
      Quotient (Sig, A, B, False, O, E);
   end Div_Right;
   procedure Div_Left
     (Sig : Signature; A, B : Element; O : in out Element; E : out Error) is
   begin
      Quotient (Sig, A, B, True, O, E);
   end Div_Left;
   --  Product references 0,1,2 name inputs; 3..8 name earlier products.
   --  Each plan preserves the Rust order, including failure on either side.
   type Pair is array (1 .. 2) of Natural;
   type Plan is array (0 .. 5) of Pair;
   Plans       : constant array (Defect_Kind) of Plan :=
     [Comm  => [[0, 1], [1, 0], others => [0, 0]],
      Assoc => [[0, 1], [3, 2], [1, 2], [0, 5], others => [0, 0]],
      ML    => [[2, 1], [0, 3], [2, 4], [2, 0], [6, 2], [7, 1]],
      MR    => [[1, 2], [2, 3], [0, 4], [0, 2], [6, 1], [7, 2]],
      MM    => [[2, 0], [1, 2], [3, 4], [0, 1], [2, 6], [7, 2]]];
   procedure Defect
     (Op          : Defect_Kind;
      Sig         : Signature;
      A, B, Third : Element;
      O           : in out Element;
      E           : out Error)
   is
      type Storage is array (0 .. 8) of Element (0 .. Dim (Sig) - 1);
      V     : Storage;
      Steps : constant Positive :=
        (if Op = Comm then 2 elsif Op = Assoc then 4 else 6);
      Left  : constant Natural :=
        (if Op = Comm then 3 elsif Op = Assoc then 4 else 5);
   begin
      for I in 0 .. (if Op = Comm then 1 else 2) loop
         E :=
           Check
             (Sig,
              (case I is
                 when 0      =>
                   (if Op in ML .. MM then Name_X'Access else Name_A'Access),
                 when 1      =>
                   (if Op in ML .. MM then Name_Y'Access else Name_B'Access),
                 when others =>
                   (if Op in ML .. MM then Name_Z'Access else Name_C'Access)),
              (if I = 0 then A elsif I = 1 then B else Third));
         if E.Kind /= No_Error then
            return;
         end if;
      end loop;
      if E.Kind = No_Error then
         E := Check_Out (Sig, O);
      end if;
      if E.Kind /= No_Error then
         return;
      end if;
      V (0) := A;
      V (1) := B;
      if Op /= Comm then
         V (2) := Third;
      end if;
      for I in 0 .. Steps - 1 loop
         C.Mul
           (Sig, V (Plans (Op) (I) (1)), V (Plans (Op) (I) (2)), V (I + 3), E);
         if E.Kind /= No_Error then
            return;
         end if;
      end loop;
      for I in V (0)'Range loop
         declare
            Value : constant Real := V (Left) (I) - V (Steps + 2) (I);
         begin
            if not RT.Is_Finite (Value) then
               E := Overflow;
               return;
            end if;
            O (O'First + I) := Value;
         end;
      end loop;
   end Defect;
   procedure Commutator
     (Sig : Signature; A, B : Element; O : in out Element; E : out Error) is
   begin
      Defect (Comm, Sig, A, B, A, O, E);
   end Commutator;
   procedure Associator
     (Sig : Signature; A, B, C : Element; O : in out Element; E : out Error) is
   begin
      Defect (Assoc, Sig, A, B, C, O, E);
   end Associator;
   procedure Moufang_Left
     (Sig : Signature; X, Y, Z : Element; O : in out Element; E : out Error) is
   begin
      Defect (ML, Sig, X, Y, Z, O, E);
   end Moufang_Left;
   procedure Moufang_Right
     (Sig : Signature; X, Y, Z : Element; O : in out Element; E : out Error) is
   begin
      Defect (MR, Sig, X, Y, Z, O, E);
   end Moufang_Right;
   procedure Moufang_Middle
     (Sig : Signature; X, Y, Z : Element; O : in out Element; E : out Error) is
   begin
      Defect (MM, Sig, X, Y, Z, O, E);
   end Moufang_Middle;
end Ricemath_Algebras.Division;
