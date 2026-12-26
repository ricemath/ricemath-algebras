with Interfaces;
with Ricemath_Algebras.Real_Types;

package body Ricemath_Algebras.Large is
   package RT is new Ricemath_Algebras.Real_Types (Real);

   use type Interfaces.Unsigned_32;

   Direct_Max : constant := 4;

   function Xor_Index (I, J : Natural) return Natural;
   function Xor_Index (I, J : Natural) return Natural
   is (Natural (Interfaces.Unsigned_32 (I) xor Interfaces.Unsigned_32 (J)));

   Name_Gammas : aliased constant String := "gammas";
   Name_A      : aliased constant String := "a";
   Name_B      : aliased constant String := "b";
   Name_Out    : aliased constant String := "out";
   Name_Work   : aliased constant String := "work";

   Gammas_Count_Reason : aliased constant String :=
     "must hold 1 to 12 values (N from 2 to 4096)";
   Gammas_Value_Reason : aliased constant String :=
     "each gamma must be -1 or +1";
   Length_Reason       : aliased constant String :=
     "the length must be 2^(number of gammas)";
   Finite_Reason       : aliased constant String :=
     "a coefficient is NaN or infinite";
   Out_Reason          : aliased constant String :=
     "must hold at least N values";
   Work_Reason         : aliased constant String :=
     "must hold at least large_work_len(N) values";

   type Pair is array (0 .. 1) of Real;

   --  The first error of a computation and the count of multiplications.
   type Context is record
      Err   : Error := (Kind => No_Error);
      Mults : Count := 0;
   end record;

   procedure Fail (C : in out Context);
   function Add (C : in out Context; A, B : Real) return Real;
   function Sub (C : in out Context; A, B : Real) return Real;
   function Neg (A : Real) return Real;
   function Mul_C (C : in out Context; A, B : Real) return Real;
   function Ld (V : Element; J, K : Natural) return Pair;
   procedure St (V : in out Element; J, K : Natural; E : Pair);
   function P_Add (C : in out Context; X, Y : Pair) return Pair;
   function P_Sub (C : in out Context; X, Y : Pair) return Pair;
   function P_Half (X : Pair; Comp : Boolean) return Pair;
   function P_Mul
     (C : in out Context; Comp : Boolean; X, Y : Pair) return Pair;
   function W_Sign (Gam : Gamma_List; J : Natural) return Integer;
   function B_Sign (Gam : Gamma_List; I, J : Natural) return Integer;
   procedure Lift
     (C     : in out Context;
      Src   : Element;
      K, H  : Natural;
      R_I   : Boolean;
      Minus : Boolean;
      Dst   : in out Element;
      Kc    : Natural);
   procedure Rec
     (C    : in out Context;
      Gam  : Gamma_List;
      Comp : Boolean;
      X, Y : Element;
      Item : in out Element;
      Work : in out Element);
   procedure Fast_Core
     (C    : in out Context;
      Gam  : Gamma_List;
      A, B : Element;
      Res  : in out Element;
      Work : in out Element);
   procedure Direct_Core
     (C    : in out Context;
      Gam  : Gamma_List;
      A, B : Element;
      Res  : in out Element);
   function Check_Gammas (Gammas : Gamma_List) return Error;
   function Check_Elem (Name : Text; V : Element; N : Natural) return Error;
   function Check_All
     (Gammas : Gamma_List; A, B, Item : Element; Two : Boolean) return Error;
   procedure Run
     (Fast   : Boolean;
      Gammas : Gamma_List;
      A, B   : Element;
      Item   : in out Element;
      Work   : in out Element;
      Err    : out Error);
   function Count_C (Gam : Gamma_List; Comp : Boolean) return Count;

   procedure Fail (C : in out Context) is
   begin
      if C.Err.Kind = No_Error then
         C.Err := Overflow;
      end if;
   end Fail;

   function Add (C : in out Context; A, B : Real) return Real is
      R : constant Real := A + B;
   begin
      if not RT.Is_Finite (R) then
         Fail (C);
      end if;
      return R;
   end Add;

   function Sub (C : in out Context; A, B : Real) return Real is
      R : constant Real := A - B;
   begin
      if not RT.Is_Finite (R) then
         Fail (C);
      end if;
      return R;
   end Sub;

   function Neg (A : Real) return Real
   is (-A);

   function Mul_C (C : in out Context; A, B : Real) return Real is
      R : constant Real := A * B;
   begin
      C.Mults := C.Mults + 1;
      if not RT.Is_Finite (R) then
         Fail (C);
      end if;
      return R;
   end Mul_C;

   function Ld (V : Element; J, K : Natural) return Pair
   is (if K = 2
       then [V (V'First + 2 * J), V (V'First + 2 * J + 1)]
       else [V (V'First + J), 0.0]);

   procedure St (V : in out Element; J, K : Natural; E : Pair) is
   begin
      if K = 2 then
         V (V'First + 2 * J) := E (0);
         V (V'First + 2 * J + 1) := E (1);
      else
         V (V'First + J) := E (0);
      end if;
   end St;

   function P_Add (C : in out Context; X, Y : Pair) return Pair
   is ([Add (C, X (0), Y (0)), Add (C, X (1), Y (1))]);

   function P_Sub (C : in out Context; X, Y : Pair) return Pair
   is ([Sub (C, X (0), Y (0)), Sub (C, X (1), Y (1))]);

   function P_Half (X : Pair; Comp : Boolean) return Pair
   is ([X (0) * 0.5, (if Comp then X (1) * 0.5 else 0.0)]);

   --  Product of two parts: real, or complex with 3 multiplications.
   function P_Mul (C : in out Context; Comp : Boolean; X, Y : Pair) return Pair
   is
   begin
      if not Comp then
         return [Mul_C (C, X (0), Y (0)), 0.0];
      end if;
      declare
         K1 : constant Real := Mul_C (C, Y (0), Add (C, X (0), X (1)));
         K2 : constant Real := Mul_C (C, X (0), Sub (C, Y (1), Y (0)));
         K3 : constant Real := Mul_C (C, X (1), Add (C, Y (0), Y (1)));
      begin
         return [Sub (C, K1, K3), Add (C, K1, K2)];
      end;
   end P_Mul;

   function W_Sign (Gam : Gamma_List; J : Natural) return Integer is
      S : Integer := 1;
   begin
      for K in 0 .. Gam'Length - 1 loop
         if (J / 2**K) mod 2 = 1 then
            S := S * (-Gam (Gam'First + K));
         end if;
      end loop;
      return S;
   end W_Sign;

   function B_Sign (Gam : Gamma_List; I, J : Natural) return Integer is
      X : Natural := I;
      Y : Natural := J;
      S : Integer := 1;
      T : Natural;
   begin
      for K in reverse 1 .. Gam'Length loop
         declare
            H  : constant Positive := 2**(K - 1);
            XH : constant Boolean := X >= H;
            YH : constant Boolean := Y >= H;
         begin
            X := X mod H;
            Y := Y mod H;
            if XH and then not YH then
               if Y /= 0 then
                  S := -S;
               end if;
            elsif XH and then YH then
               S := S * Gam (Gam'First + K - 1);
               if Y /= 0 then
                  S := -S;
               end if;
            end if;
            if YH then
               T := X;
               X := Y;
               Y := T;
            end if;
         end;
      end loop;
      return S;
   end B_Sign;

   function Work_Len (N : Natural) return Natural is
      Lv    : Natural := 0;
      Total : Natural;
   begin
      if N < 2 or else N > 4096 or else N mod 2 /= 0 then
         return 0;
      end if;
      while 2**Lv < N loop
         Lv := Lv + 1;
      end loop;
      if 2**Lv /= N then
         return 0;
      elsif Lv < 3 then
         return 2 * N;
      end if;
      Total := 2 * N + 6 * (N / 2);
      for K in 3 .. Lv - 1 loop
         Total := Total + 4 * 2**(K - 1);
      end loop;
      return Total;
   end Work_Len;

   procedure Lift
     (C     : in out Context;
      Src   : Element;
      K, H  : Natural;
      R_I   : Boolean;
      Minus : Boolean;
      Dst   : in out Element;
      Kc    : Natural)
   is
      U, S, Rs : Pair;
   begin
      for J in 0 .. H - 1 loop
         U := Ld (Src, J, K);
         S := (if J = 0 then [0.0, 0.0] else Ld (Src, H + J, K));
         Rs := (if R_I then [Neg (S (1)), S (0)] else S);
         St
           (Dst,
            J,
            Kc,
            (if Minus then P_Sub (C, U, Rs) else P_Add (C, U, Rs)));
      end loop;
   end Lift;

   procedure Rec
     (C    : in out Context;
      Gam  : Gamma_List;
      Comp : Boolean;
      X, Y : Element;
      Item : in out Element;
      Work : in out Element)
   is
      N     : constant Natural := Gam'Length;
      K     : constant Natural := (if Comp then 2 else 1);
      L     : constant Natural := 2**N;
      H     : constant Natural := L / 2;
      Hk    : constant Natural := H * K;
      M     : constant Integer := Gam (Gam'Last);
      Lower : Gamma_List renames Gam (Gam'First .. Gam'Last - 1);
      Fa    : Element renames Item (Item'First .. Item'First + Hk - 1);
      Fb    : Element renames
        Item (Item'First + Hk .. Item'First + 2 * Hk - 1);
      Lam   : Pair := [0.0, 0.0];
      G, D  : Pair;
   begin
      Item (Item'First .. Item'First + L * K - 1) := [others => 0.0];
      if N < 2 then
         return;
      end if;
      if N >= 3 then
         declare
            Kc   : constant Natural := (if Comp or else M = -1 then 2 else 1);
            W0   : constant Natural := Work'First;
            R_I  : constant Boolean := M = -1;
            P    : Element renames Work (W0 .. W0 + H * Kc - 1);
            Q    : Element renames Work (W0 + H * Kc .. W0 + 2 * H * Kc - 1);
            Rest : Element renames Work (W0 + 2 * H * Kc .. Work'Last);
         begin
            if Kc = K then
               Lift (C, X, K, H, R_I, False, P, Kc);
               Lift (C, Y, K, H, R_I, False, Q, Kc);
               Rec (C, Lower, Comp, P, Q, Fa, Rest);
               Lift (C, X, K, H, R_I, True, P, Kc);
               Lift (C, Y, K, H, R_I, True, Q, Kc);
               Rec (C, Lower, Comp, P, Q, Fb, Rest);
               for J in 0 .. H - 1 loop
                  declare
                     A    : constant Pair := Ld (Fa, J, K);
                     B    : constant Pair := Ld (Fb, J, K);
                     Dsum : constant Pair := P_Half (P_Add (C, A, B), Comp);
                     Diff : constant Pair := P_Half (P_Sub (C, A, B), Comp);
                  begin
                     St (Fa, J, K, Dsum);
                     St
                       (Fb,
                        J,
                        K,
                        (if R_I then [Diff (1), Neg (Diff (0))] else Diff));
                  end;
               end loop;
            else
               declare
                  T     : Element renames
                    Rest (Rest'First .. Rest'First + 2 * H - 1);
                  Rest2 : Element renames
                    Rest (Rest'First + 2 * H .. Rest'Last);
               begin
                  Lift (C, X, K, H, R_I, False, P, Kc);
                  Lift (C, Y, K, H, R_I, False, Q, Kc);
                  Rec (C, Lower, True, P, Q, T, Rest2);
                  for J in 0 .. H - 1 loop
                     Fa (Fa'First + J) := T (T'First + 2 * J);
                     Fb (Fb'First + J) := T (T'First + 2 * J + 1);
                  end loop;
               end;
            end if;
         end;
      end if;
      G := Ld (X, H, K);
      D := Ld (Y, H, K);
      for J in 1 .. H - 1 loop
         declare
            U    : constant Pair := Ld (X, J, K);
            V    : constant Pair := Ld (Y, J, K);
            S    : constant Pair := Ld (X, H + J, K);
            T    : constant Pair := Ld (Y, H + J, K);
            Term : constant Pair :=
              P_Sub (C, P_Mul (C, Comp, S, V), P_Mul (C, Comp, T, U));
            Ds   : constant Pair :=
              P_Sub (C, P_Mul (C, Comp, D, S), P_Mul (C, Comp, G, T));
            Du   : constant Pair :=
              P_Sub (C, P_Mul (C, Comp, D, U), P_Mul (C, Comp, G, V));
            A    : constant Pair := Ld (Fa, J, K);
            B    : constant Pair := Ld (Fb, J, K);
         begin
            Lam :=
              (if W_Sign (Lower, J) > 0
               then P_Add (C, Lam, Term)
               else P_Sub (C, Lam, Term));
            St
              (Fa,
               J,
               K,
               (if M > 0 then P_Add (C, A, Ds) else P_Sub (C, A, Ds)));
            St (Fb, J, K, P_Sub (C, Du, B));
         end;
      end loop;
      St (Fb, 0, K, P_Sub (C, Lam, Ld (Fb, 0, K)));
   end Rec;

   procedure Fast_Core
     (C    : in out Context;
      Gam  : Gamma_List;
      A, B : Element;
      Res  : in out Element;
      Work : in out Element)
   is
      L     : constant Natural := A'Length;
      W0    : constant Natural := Work'First;
      Xw    : Element renames Work (W0 .. W0 + L - 1);
      Yw    : Element renames Work (W0 + L .. W0 + 2 * L - 1);
      Rest  : Element renames Work (W0 + 2 * L .. Work'Last);
      P     : constant Real := A (A'First);
      Q     : constant Real := B (B'First);
      Inner : Real := 0.0;
   begin
      Xw := A;
      Yw := B;
      Xw (Xw'First) := 0.0;
      Yw (Yw'First) := 0.0;
      Rec (C, Gam, False, Xw, Yw, Res, Rest);
      for J in 1 .. L - 1 loop
         declare
            T  : constant Real :=
              Mul_C (C, Xw (Xw'First + J), Yw (Yw'First + J));
            Py : constant Real := Mul_C (C, P, Yw (Yw'First + J));
            Qx : constant Real := Mul_C (C, Q, Xw (Xw'First + J));
         begin
            Inner :=
              (if W_Sign (Gam, J) > 0
               then Add (C, Inner, T)
               else Sub (C, Inner, T));
            Res (Res'First + J) :=
              Add (C, Res (Res'First + J), Add (C, Py, Qx));
         end;
      end loop;
      Res (Res'First) := Sub (C, Mul_C (C, P, Q), Inner);
   end Fast_Core;

   procedure Direct_Core
     (C    : in out Context;
      Gam  : Gamma_List;
      A, B : Element;
      Res  : in out Element) is
   begin
      Res (Res'First .. Res'First + A'Length - 1) := [others => 0.0];
      for I in 0 .. A'Length - 1 loop
         for J in 0 .. B'Length - 1 loop
            declare
               T : constant Real :=
                 Mul_C (C, A (A'First + I), B (B'First + J));
               K : constant Natural := Xor_Index (I, J);
            begin
               Res (Res'First + K) :=
                 (if B_Sign (Gam, I, J) > 0
                  then Add (C, Res (Res'First + K), T)
                  else Sub (C, Res (Res'First + K), T));
            end;
         end loop;
      end loop;
   end Direct_Core;

   function Check_Gammas (Gammas : Gamma_List) return Error is
   begin
      if Gammas'Length = 0 or else Gammas'Length > 12 then
         return Invalid (Name_Gammas'Access, Gammas_Count_Reason'Access);
      elsif (for some G of Gammas => G /= 1 and then G /= -1) then
         return Invalid (Name_Gammas'Access, Gammas_Value_Reason'Access);
      end if;
      return (Kind => No_Error);
   end Check_Gammas;

   function Check_Elem (Name : Text; V : Element; N : Natural) return Error
   is (if V'Length /= N
       then Invalid (Name, Length_Reason'Access)
       elsif (for some X of V => not RT.Is_Finite (X))
       then Invalid (Name, Finite_Reason'Access)
       else (Kind => No_Error));

   --  The checks of every product: gammas, a, b (when Two), out.
   function Check_All
     (Gammas : Gamma_List; A, B, Item : Element; Two : Boolean) return Error
   is
      N   : constant Natural := 2**Gammas'Length;
      Err : Error := Check_Gammas (Gammas);
   begin
      if Err.Kind /= No_Error then
         return Err;
      end if;
      Err := Check_Elem (Name_A'Access, A, N);
      if Err.Kind = No_Error and then Two then
         Err := Check_Elem (Name_B'Access, B, N);
      end if;
      if Err.Kind = No_Error and then Item'Length < N then
         Err := Invalid (Name_Out'Access, Out_Reason'Access);
      end if;
      return Err;
   end Check_All;

   procedure Run
     (Fast   : Boolean;
      Gammas : Gamma_List;
      A, B   : Element;
      Item   : in out Element;
      Work   : in out Element;
      Err    : out Error)
   is
      N   : constant Natural :=
        2**(if Gammas'Length <= 12 then Gammas'Length else 0);
      C   : Context;
      Res : Element (0 .. N - 1) := [others => 0.0];
   begin
      Err := Check_All (Gammas, A, B, Item, True);
      if Err.Kind /= No_Error then
         return;
      elsif Work'Length < Work_Len (N) then
         Err := Invalid (Name_Work'Access, Work_Reason'Access);
         return;
      end if;
      if not Fast and then N <= Direct_Max then
         Direct_Core (C, Gammas, A, B, Res);
      else
         Fast_Core (C, Gammas, A, B, Res, Work);
      end if;
      Err := C.Err;
      if Err.Kind = No_Error then
         Item (Item'First .. Item'First + N - 1) := Res;
      end if;
   end Run;

   procedure Mul
     (Gammas : Gamma_List;
      A, B   : Element;
      Item   : in out Element;
      Work   : in out Element;
      Err    : out Error) is
   begin
      Run (False, Gammas, A, B, Item, Work, Err);
   end Mul;

   procedure Mul_Fast
     (Gammas : Gamma_List;
      A, B   : Element;
      Item   : in out Element;
      Work   : in out Element;
      Err    : out Error) is
   begin
      Run (True, Gammas, A, B, Item, Work, Err);
   end Mul_Fast;

   procedure Mul_Direct
     (Gammas : Gamma_List;
      A, B   : Element;
      Item   : in out Element;
      Err    : out Error)
   is
      N   : constant Natural :=
        2**(if Gammas'Length <= 12 then Gammas'Length else 0);
      C   : Context;
      Res : Element (0 .. N - 1) := [others => 0.0];
   begin
      Err := Check_All (Gammas, A, B, Item, True);
      if Err.Kind /= No_Error then
         return;
      end if;
      Direct_Core (C, Gammas, A, B, Res);
      Err := C.Err;
      if Err.Kind = No_Error then
         Item (Item'First .. Item'First + N - 1) := Res;
      end if;
   end Mul_Direct;

   procedure Conj
     (Gammas : Gamma_List; A : Element; Item : in out Element; Err : out Error)
   is
   begin
      Err := Check_All (Gammas, A, A, Item, False);
      if Err.Kind /= No_Error then
         return;
      end if;
      for I in 0 .. A'Length - 1 loop
         Item (Item'First + I) :=
           (if I = 0 then A (A'First) else -A (A'First + I));
      end loop;
   end Conj;

   procedure Norm
     (Gammas : Gamma_List; A : Element; Result : out Real; Err : out Error)
   is
      C     : Context;
      Total : Real := 0.0;
   begin
      Result := 0.0;
      Err := Check_Gammas (Gammas);
      if Err.Kind = No_Error then
         Err := Check_Elem (Name_A'Access, A, 2**Gammas'Length);
      end if;
      if Err.Kind /= No_Error then
         return;
      end if;
      for J in 0 .. A'Length - 1 loop
         declare
            T : constant Real := Mul_C (C, A (A'First + J), A (A'First + J));
         begin
            Total :=
              (if W_Sign (Gammas, J) > 0
               then Add (C, Total, T)
               else Sub (C, Total, T));
         end;
      end loop;
      Err := C.Err;
      if Err.Kind = No_Error then
         Result := Total;
      end if;
   end Norm;

   function Count_C (Gam : Gamma_List; Comp : Boolean) return Count is
      N   : constant Natural := Gam'Length;
      H   : constant Count := 2**(N - 1);
      Per : constant Count := (if Comp then 3 else 1);
      Sum : Count;
   begin
      if N < 2 then
         return 0;
      end if;
      Sum := 6 * (H - 1) * Per;
      if N >= 3 then
         declare
            Lower : Gamma_List renames Gam (Gam'First .. Gam'Last - 1);
         begin
            if Comp or else Gam (Gam'Last) > 0 then
               Sum := Sum + 2 * Count_C (Lower, Comp);
            else
               Sum := Sum + Count_C (Lower, True);
            end if;
         end;
      end if;
      return Sum;
   end Count_C;

   procedure Fast_Multiplication_Count
     (Gammas : Gamma_List; Result : out Count; Err : out Error) is
   begin
      Result := 0;
      Err := Check_Gammas (Gammas);
      if Err.Kind = No_Error then
         Result :=
           1 + 3 * (Count (2**Gammas'Length) - 1) + Count_C (Gammas, False);
      end if;
   end Fast_Multiplication_Count;

   procedure Multiplication_Count
     (Gammas : Gamma_List; Result : out Count; Err : out Error) is
   begin
      Result := 0;
      Err := Check_Gammas (Gammas);
      if Err.Kind /= No_Error then
         return;
      elsif 2**Gammas'Length <= Direct_Max then
         Result := Count (2**Gammas'Length) * Count (2**Gammas'Length);
      else
         Fast_Multiplication_Count (Gammas, Result, Err);
      end if;
   end Multiplication_Count;
end Ricemath_Algebras.Large;
