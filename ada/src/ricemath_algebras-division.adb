with Ricemath_Algebras.Real_Types;

package body Ricemath_Algebras.Division is
   package RT is new Ricemath_Algebras.Real_Types (Real);
   Name_A        : aliased constant String := "a";
   Name_B        : aliased constant String := "b";
   Name_C        : aliased constant String := "c";
   Name_X        : aliased constant String := "x";
   Name_Y        : aliased constant String := "y";
   Name_Z        : aliased constant String := "z";
   Name_Out      : aliased constant String := "out";
   Length_Reason : aliased constant String :=
     "the length must be the dimension of the signature";
   Finite_Reason : aliased constant String :=
     "a coefficient is NaN or infinite";
   Out_Reason    : aliased constant String :=
     "must hold at least the dimension of the signature";
   Zero_Reason   : aliased constant String := "the element is 0";
   Norm_Reason   : aliased constant String := "the norm is 0";
   function Check (Sig : Signature; Name : Text; A : Element) return Error
   is (if A'Length /= Dim (Sig)
       then Invalid (Name, Length_Reason'Access)
       elsif (for some V of A => not RT.Is_Finite (V))
       then Invalid (Name, Finite_Reason'Access)
       else (Kind => No_Error));
   function Check_Out (Sig : Signature; Item : Element) return Error
   is (if Item'Length < Dim (Sig)
       then Invalid (Name_Out'Access, Out_Reason'Access)
       else (Kind => No_Error));
   procedure Quotient
     (Sig  : Signature;
      A, B : Element;
      Left : Boolean;
      Item : in out Element;
      Err  : out Error);
   type Defect_Kind is (Comm, Assoc, ML, MR, MM);
   procedure Defect
     (Op          : Defect_Kind;
      Sig         : Signature;
      A, B, Third : Element;
      Item        : in out Element;
      Err         : out Error);
   procedure Inverse
     (Sig : Signature; A : Element; Item : in out Element; Err : out Error)
   is
      M     : Real := 0.0;
      N     : Real;
      Power : Integer;
      Y     : Element (0 .. Dim (Sig) - 1);
   begin
      Err := Check (Sig, Name_A'Access, A);
      if Err.Kind = No_Error then
         Err := Check_Out (Sig, Item);
      end if;
      if Err.Kind /= No_Error then
         return;
      end if;
      for V of A loop
         M := Real'Max (M, RT.Abs_Value (V));
      end loop;
      if M = 0.0 then
         Err := No_Value_Error (Zero_Reason'Access);
         return;
      end if;
      Power := -RT.Exponent (M);
      for I in Y'Range loop
         Y (I) := RT.Scale2 (A (A'First + I), Power);
      end loop;
      C.Norm (Sig, Y, N, Err);
      if Err.Kind /= No_Error then
         return;
      elsif N = 0.0 then
         Err := No_Value_Error (Norm_Reason'Access);
         return;
      end if;
      for I in Y'Range loop
         declare
            V     : constant Real := (if I = 0 then Y (I) else -Y (I));
            Q     : constant Real := V / N;
            Value : Real;
         begin
            if not RT.Is_Finite (Q) then
               Err := Overflow;
               return;
            end if;
            Value := RT.Scale2 (Q, Power);
            if not RT.Is_Finite (Value) then
               Err := Overflow;
               return;
            end if;
            Item (Item'First + I) := Value;
         end;
      end loop;
   end Inverse;
   procedure Quotient
     (Sig  : Signature;
      A, B : Element;
      Left : Boolean;
      Item : in out Element;
      Err  : out Error)
   is
      Inv : Element (0 .. Dim (Sig) - 1);
   begin
      Err := Check (Sig, Name_A'Access, A);
      if Err.Kind = No_Error then
         Err := Check (Sig, Name_B'Access, B);
      end if;
      if Err.Kind = No_Error then
         Err := Check_Out (Sig, Item);
      end if;
      if Err.Kind /= No_Error then
         return;
      end if;
      Inverse (Sig, B, Inv, Err);
      if Err.Kind = No_Error then
         if Left then
            C.Mul (Sig, Inv, A, Item, Err);
         else
            C.Mul (Sig, A, Inv, Item, Err);
         end if;
      end if;
   end Quotient;
   procedure Div_Right
     (Sig : Signature; A, B : Element; Item : in out Element; Err : out Error)
   is
   begin
      Quotient (Sig, A, B, False, Item, Err);
   end Div_Right;
   procedure Div_Left
     (Sig : Signature; A, B : Element; Item : in out Element; Err : out Error)
   is
   begin
      Quotient (Sig, A, B, True, Item, Err);
   end Div_Left;
   --  Product references 0,1,2 name inputs; 3..8 name earlier products.
   --  Each plan preserves the Rust order, including failure on either side.
   type Pair is array (1 .. 2) of Natural;
   type Plan is array (0 .. 5) of Pair;
   Plans         : constant array (Defect_Kind) of Plan :=
     [Comm  => [[0, 1], [1, 0], others => [0, 0]],
      Assoc => [[0, 1], [3, 2], [1, 2], [0, 5], others => [0, 0]],
      ML    => [[2, 1], [0, 3], [2, 4], [2, 0], [6, 2], [7, 1]],
      MR    => [[1, 2], [2, 3], [0, 4], [0, 2], [6, 1], [7, 2]],
      MM    => [[2, 0], [1, 2], [3, 4], [0, 1], [2, 6], [7, 2]]];
   procedure Defect
     (Op          : Defect_Kind;
      Sig         : Signature;
      A, B, Third : Element;
      Item        : in out Element;
      Err         : out Error)
   is
      type Storage is array (0 .. 8) of Element (0 .. Dim (Sig) - 1);
      V     : Storage;
      Steps : constant Positive :=
        (if Op = Comm then 2 elsif Op = Assoc then 4 else 6);
      Left  : constant Natural :=
        (if Op = Comm then 3 elsif Op = Assoc then 4 else 5);
   begin
      Err :=
        Check
          (Sig, (if Op in ML .. MM then Name_X'Access else Name_A'Access), A);
      if Err.Kind = No_Error then
         Err :=
           Check
             (Sig,
              (if Op in ML .. MM then Name_Y'Access else Name_B'Access),
              B);
      end if;
      if Err.Kind = No_Error and then Op /= Comm then
         Err :=
           Check
             (Sig,
              (if Op in ML .. MM then Name_Z'Access else Name_C'Access),
              Third);
      end if;
      if Err.Kind = No_Error then
         Err := Check_Out (Sig, Item);
      end if;
      if Err.Kind /= No_Error then
         return;
      end if;
      V (0) := A;
      V (1) := B;
      if Op /= Comm then
         V (2) := Third;
      end if;
      for I in 0 .. Steps - 1 loop
         C.Mul
           (Sig,
            V (Plans (Op) (I) (1)),
            V (Plans (Op) (I) (2)),
            V (I + 3),
            Err);
         if Err.Kind /= No_Error then
            return;
         end if;
      end loop;
      for I in V (0)'Range loop
         declare
            Value : constant Real := V (Left) (I) - V (Steps + 2) (I);
         begin
            if not RT.Is_Finite (Value) then
               Err := Overflow;
               return;
            end if;
            Item (Item'First + I) := Value;
         end;
      end loop;
   end Defect;
   procedure Commutator
     (Sig : Signature; A, B : Element; Item : in out Element; Err : out Error)
   is
   begin
      Defect (Comm, Sig, A, B, A, Item, Err);
   end Commutator;
   procedure Associator
     (Sig     : Signature;
      A, B, C : Element;
      Item    : in out Element;
      Err     : out Error) is
   begin
      Defect (Assoc, Sig, A, B, C, Item, Err);
   end Associator;
   procedure Moufang_Left
     (Sig     : Signature;
      X, Y, Z : Element;
      Item    : in out Element;
      Err     : out Error) is
   begin
      Defect (ML, Sig, X, Y, Z, Item, Err);
   end Moufang_Left;
   procedure Moufang_Right
     (Sig     : Signature;
      X, Y, Z : Element;
      Item    : in out Element;
      Err     : out Error) is
   begin
      Defect (MR, Sig, X, Y, Z, Item, Err);
   end Moufang_Right;
   procedure Moufang_Middle
     (Sig     : Signature;
      X, Y, Z : Element;
      Item    : in out Element;
      Err     : out Error) is
   begin
      Defect (MM, Sig, X, Y, Z, Item, Err);
   end Moufang_Middle;
end Ricemath_Algebras.Division;
