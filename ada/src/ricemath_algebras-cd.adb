with Interfaces;
with Ricemath_Algebras.Real_Types;

package body Ricemath_Algebras.Cd is
   use type Interfaces.Unsigned_32;
   package RT is new Ricemath_Algebras.Real_Types (Real);
   Name_I        : aliased constant String := "i";
   Name_J        : aliased constant String := "j";
   Name_A        : aliased constant String := "a";
   Name_B        : aliased constant String := "b";
   Name_Out      : aliased constant String := "out";
   Index_Reason  : aliased constant String :=
     "must be below the dimension of the signature";
   Length_Reason : aliased constant String :=
     "the length must be the dimension of the signature";
   Finite_Reason : aliased constant String :=
     "a coefficient is NaN or infinite";
   Out_Reason    : aliased constant String :=
     "must hold at least the dimension of the signature";
   function Xor_Index (I, J : Natural) return Natural
   is (Natural (Interfaces.Unsigned_32 (I) xor Interfaces.Unsigned_32 (J)));
   function Check (Sig : Signature; Name : Text; A : Element) return Error;
   procedure Accumulate
     (Acc : in out Real; S : Integer; A, B : Real; Err : out Error);
   function Check (Sig : Signature; Name : Text; A : Element) return Error is
   begin
      if A'Length /= Dim (Sig) then
         return Invalid (Name, Length_Reason'Access);
      end if;
      for V of A loop
         if not RT.Is_Finite (V) then
            return Invalid (Name, Finite_Reason'Access);
         end if;
      end loop;
      return (Kind => No_Error);
   end Check;
   function Sign (Sig : Signature; I, J : Natural) return Integer is
      X : Natural := I;
      Y : Natural := J;
      S : Integer := 1;
   begin
      for K in reverse 1 .. Sig.Levels loop
         declare
            H  : constant Positive := 2**(K - 1);
            XH : constant Boolean := X >= H;
            YH : constant Boolean := Y >= H;
            T  : Natural;
         begin
            X := X mod H;
            Y := Y mod H;
            if XH then
               if YH then
                  S := S * Sig.Gammas (K);
               end if;
               if Y /= 0 then
                  S := -S;
               end if;
            end if;
            if YH then
               T := X;
               X := Y;
               Y := T;
            end if;
            exit when S = 0;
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
         Err := Invalid (Name_I'Access, Index_Reason'Access);
      elsif J < 0 or else J >= Dim (Sig) then
         Err := Invalid (Name_J'Access, Index_Reason'Access);
      else
         S := Sign (Sig, I, J);
         K := Xor_Index (I, J);
      end if;
   end Basis_Product;
   procedure Accumulate
     (Acc : in out Real; S : Integer; A, B : Real; Err : out Error)
   is
      P : constant Real := A * B;
   begin
      Err := Overflow;
      if RT.Is_Finite (P) then
         Acc := (if S > 0 then Acc + P else Acc - P);
         if RT.Is_Finite (Acc) then
            Err := (Kind => No_Error);
         end if;
      end if;
   end Accumulate;
   procedure Mul
     (Sig  : Signature;
      A    : Element;
      B    : Element;
      Item : in out Element;
      Err  : out Error)
   is
      Acc : Element (0 .. Max_Dim - 1) := [others => 0.0];
   begin
      Err := Check (Sig, Name_A'Access, A);
      if Err.Kind = No_Error then
         Err := Check (Sig, Name_B'Access, B);
      end if;
      if Err.Kind /= No_Error then
         return;
      elsif Item'Length < Dim (Sig) then
         Err := Invalid (Name_Out'Access, Out_Reason'Access);
         return;
      end if;
      for I in 0 .. Dim (Sig) - 1 loop
         for J in 0 .. Dim (Sig) - 1 loop
            if Sign (Sig, I, J) /= 0 then
               Accumulate
                 (Acc (Xor_Index (I, J)),
                  Sign (Sig, I, J),
                  A (A'First + I),
                  B (B'First + J),
                  Err);
               if Err.Kind /= No_Error then
                  return;
               end if;
            end if;
         end loop;
      end loop;
      Item (Item'First .. Item'First + Dim (Sig) - 1) :=
        Acc (0 .. Dim (Sig) - 1);
   end Mul;
   procedure Conj
     (Sig : Signature; A : Element; Item : in out Element; Err : out Error) is
   begin
      Err := Check (Sig, Name_A'Access, A);
      if Err.Kind /= No_Error then
         return;
      elsif Item'Length < Dim (Sig) then
         Err := Invalid (Name_Out'Access, Out_Reason'Access);
         return;
      end if;
      for I in 0 .. Dim (Sig) - 1 loop
         Item (Item'First + I) :=
           (if I = 0 then A (A'First) else -A (A'First + I));
      end loop;
   end Conj;
   procedure Norm
     (Sig : Signature; A : Element; Result : out Real; Err : out Error)
   is
      Acc : Real := 0.0;
   begin
      Result := 0.0;
      Err := Check (Sig, Name_A'Access, A);
      if Err.Kind /= No_Error then
         return;
      end if;
      for I in 0 .. Dim (Sig) - 1 loop
         if Weight (Sig, I) /= 0 then
            Accumulate
              (Acc, Weight (Sig, I), A (A'First + I), A (A'First + I), Err);
            if Err.Kind /= No_Error then
               return;
            end if;
         end if;
      end loop;
      Result := Acc;
   end Norm;
end Ricemath_Algebras.Cd;
