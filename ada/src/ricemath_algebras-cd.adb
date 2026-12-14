with Interfaces; use type Interfaces.Unsigned_32;
with Ricemath_Algebras.Real_Types;

package body Ricemath_Algebras.Cd is

   package RT is new Ricemath_Algebras.Real_Types (Real);

   Name_I   : aliased constant String := "i";
   Name_J   : aliased constant String := "j";
   Name_A   : aliased constant String := "a";
   Name_B   : aliased constant String := "b";
   Name_Out : aliased constant String := "out";

   Reason_Index  : aliased constant String :=
     "must be below the dimension of the signature";
   Reason_Length : aliased constant String :=
     "the length must be the dimension of the signature";
   Reason_Finite : aliased constant String :=
     "a coefficient is NaN or infinite";
   Reason_Out    : aliased constant String :=
     "must hold at least the dimension of the signature";

   procedure Check_Element
     (Sig : Signature; Name : Text; X : Element; Err : out Error);
   function Xor_Index (I, J : Natural) return Natural
   is (Natural (Interfaces.Unsigned_32 (I) xor Interfaces.Unsigned_32 (J)));
   function Checked (V : Real) return Boolean is (RT.Is_Finite (V));
   procedure Add_Signed
     (Acc : in out Real; S : Integer; V : Real; Err : out Error);

   procedure Check_Element
     (Sig : Signature; Name : Text; X : Element; Err : out Error) is
   begin
      Err := (Kind => No_Error);
      if X'Length /= Dim (Sig) then
         Err := Invalid (Name, Reason_Length'Access);
         return;
      end if;
      for V of X loop
         if not Checked (V) then
            Err := Invalid (Name, Reason_Finite'Access);
            return;
         end if;
      end loop;
   end Check_Element;

   function Sign (Sig : Signature; I, J : Natural) return Integer is
      X : Natural := I;
      Y : Natural := J;
      S : Integer := 1;
   begin
      for K in reverse 1 .. Sig.Levels loop
         declare
            H  : constant Natural := 2**(K - 1);
            XH : constant Boolean := (X / H) mod 2 = 1;
            YH : constant Boolean := (Y / H) mod 2 = 1;
         begin
            X := X mod H;
            Y := Y mod H;
            if XH and then YH then
               S := S * Sig.Gammas (K);
               if Y /= 0 then
                  S := -S;
               end if;
            elsif XH then
               if Y /= 0 then
                  S := -S;
               end if;
            end if;
            if YH then
               --  (false, true) and (true, true) swap the low parts.
               declare
                  T : constant Natural := X;
               begin
                  X := Y;
                  Y := T;
               end;
            end if;
            if S = 0 then
               return 0;
            end if;
         end;
      end loop;
      return S;
   end Sign;

   function Weight (Sig : Signature; I : Natural) return Integer is
      W : Integer := 1;
   begin
      for K in 1 .. Sig.Levels loop
         if (I / 2**(K - 1)) mod 2 = 1 then
            W := W * (-Sig.Gammas (K));
         end if;
      end loop;
      return W;
   end Weight;

   procedure Basis_Product
     (Sig : Signature;
      I   : Integer;
      J   : Integer;
      S   : out Integer;
      K   : out Natural;
      Err : out Error) is
   begin
      S := 0;
      K := 0;
      Err := (Kind => No_Error);
      if I < 0 or else I >= Dim (Sig) then
         Err := Invalid (Name_I'Access, Reason_Index'Access);
      elsif J < 0 or else J >= Dim (Sig) then
         Err := Invalid (Name_J'Access, Reason_Index'Access);
      else
         S := Sign (Sig, I, J);
         K := Xor_Index (I, J);
      end if;
   end Basis_Product;

   procedure Add_Signed
     (Acc : in out Real; S : Integer; V : Real; Err : out Error)
   is
      Sum : Real;
   begin
      Err := (Kind => No_Error);
      if S = 0 then
         return;
      end if;
      Sum := (if S > 0 then Acc + V else Acc - V);
      if Checked (Sum) then
         Acc := Sum;
      else
         Err := Overflow;
      end if;
   end Add_Signed;

   procedure Mul
     (Sig : Signature;
      A   : Element;
      B   : Element;
      Item : in out Element;
      Err : out Error)
   is
      N   : constant Positive := Dim (Sig);
      Acc : array (0 .. Max_Dim - 1) of Real := [others => 0.0];
   begin
      Check_Element (Sig, Name_A'Access, A, Err);
      if Err.Kind /= No_Error then
         return;
      end if;
      Check_Element (Sig, Name_B'Access, B, Err);
      if Err.Kind /= No_Error then
         return;
      end if;
      if Item'Length < N then
         Err := Invalid (Name_Out'Access, Reason_Out'Access);
         return;
      end if;
      for I in 0 .. N - 1 loop
         for J in 0 .. N - 1 loop
            declare
               S : constant Integer := Sign (Sig, I, J);
               P : Real;
            begin
               if S /= 0 then
                  P := A (A'First + I) * B (B'First + J);
                  if not Checked (P) then
                     Err := Overflow;
                     return;
                  end if;
                  Add_Signed (Acc (Xor_Index (I, J)), S, P, Err);
                  if Err.Kind /= No_Error then
                     return;
                  end if;
               end if;
            end;
         end loop;
      end loop;
      for I in 0 .. N - 1 loop
         Item (Item'First + I) := Acc (I);
      end loop;
   end Mul;

   procedure Conj
     (Sig : Signature;
      A   : Element;
      Item : in out Element;
      Err : out Error) is
   begin
      Check_Element (Sig, Name_A'Access, A, Err);
      if Err.Kind /= No_Error then
         return;
      end if;
      if Item'Length < Dim (Sig) then
         Err := Invalid (Name_Out'Access, Reason_Out'Access);
         return;
      end if;
      for I in 0 .. Dim (Sig) - 1 loop
         Item (Item'First + I) :=
           (if I = 0 then A (A'First) else -A (A'First + I));
      end loop;
   end Conj;

   procedure Norm
     (Sig    : Signature;
      A      : Element;
      Result : out Real;
      Err    : out Error)
   is
      Acc : Real := 0.0;
   begin
      Result := 0.0;
      Check_Element (Sig, Name_A'Access, A, Err);
      if Err.Kind /= No_Error then
         return;
      end if;
      for I in 0 .. Dim (Sig) - 1 loop
         declare
            W : constant Integer := Weight (Sig, I);
            V : constant Real := A (A'First + I);
            P : constant Real := V * V;
         begin
            if W /= 0 then
               if not Checked (P) then
                  Err := Overflow;
                  return;
               end if;
               Add_Signed (Acc, W, P, Err);
               if Err.Kind /= No_Error then
                  return;
               end if;
            end if;
         end;
      end loop;
      Result := Acc;
   end Norm;

end Ricemath_Algebras.Cd;
