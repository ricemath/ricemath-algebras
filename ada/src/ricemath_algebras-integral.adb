with Ada.Numerics.Big_Numbers.Big_Integers;
with Interfaces;
with Ricemath_Algebras.Cd;
with Ricemath_Algebras.Signatures; use Ricemath_Algebras.Signatures;

package body Ricemath_Algebras.Integral is
   use Ada.Numerics.Big_Numbers.Big_Integers;
   use type Interfaces.Unsigned_8;
   package Conv is new Signed_Conversions (Long_Long_Integer);
   package C is new Ricemath_Algebras.Cd (Long_Float);

   Name_A       : aliased constant String := "a";
   Name_B       : aliased constant String := "b";
   Name_P       : aliased constant String := "p";
   Name_N       : aliased constant String := "n";
   Name_Out     : aliased constant String := "out";
   Name_Order   : aliased constant String := "order";
   Order_Text   : aliased constant String := "must be from 1 to 7";
   Length_Text  : aliased constant String := "wrong length";
   Small_Text   : aliased constant String := "the output is too short";
   Lattice_Text : aliased constant String :=
     "not an element of the lattice";
   Zero_Text    : aliased constant String := "must not be zero";
   Whole_Text   : aliased constant String := "product is not integral";
   Positive_Text : aliased constant String := "must be positive";

   type Big_Array is array (Natural range <>) of Big_Integer;
   subtype Mask is Interfaces.Unsigned_8;

   Lines : constant array (0 .. 6) of Mask :=
     [2#0000_1110#,
      2#0011_0010#,
      2#1100_0010#,
      2#0101_0100#,
      2#1010_0100#,
      2#1001_1000#,
      2#0110_1000#];

   function Big (X : Long_Long_Integer) return Big_Integer
   is (Conv.To_Big_Integer (X));

   function Fits (V : Big_Integer) return Boolean
   is (In_Range
         (V, Big (Long_Long_Integer'First), Big (Long_Long_Integer'Last)));

   function Floor_Div (N, D : Big_Integer) return Big_Integer
   is ((N - (N mod D)) / D);
   --  D is positive.

   function Coset (K : Natural) return Mask
   is (if K = 0
       then 0
       elsif K = 1
       then 255
       elsif K <= 8
       then Lines (K - 2) or 1
       else not (Lines (K - 9) or 1));

   function Odd_Mask (X : Int_Array) return Mask;
   function Odd_Mask (X : Int_Array) return Mask is
      M : Mask := 0;
   begin
      for I in X'Range loop
         if X (I) mod 2 /= 0 then
            M := M or Interfaces.Shift_Left (1, I - X'First);
         end if;
      end loop;
      return M;
   end Odd_Mask;

   function Swapped (X : Int_Array; Order : Integer) return Int_Array;
   function Swapped (X : Int_Array; Order : Integer) return Int_Array is
      R : Int_Array (0 .. 7) := X;
   begin
      R (0) := X (X'First + Order);
      R (Order) := X (X'First);
      return R;
   end Swapped;

   function Order_Error (Order : Integer) return Error
   is (if Order < 1 or else Order > 7
       then Invalid (Name_Order'Access, Order_Text'Access)
       else (Kind => No_Error));

   function Is_Octonion (Order : Integer; X : Int_Array) return Boolean;
   function Is_Octonion (Order : Integer; X : Int_Array) return Boolean is
      M : constant Mask := Odd_Mask (Swapped (X, Order));
   begin
      for K in 0 .. 15 loop
         if Coset (K) = M then
            return True;
         end if;
      end loop;
      return False;
   end Is_Octonion;

   function Is_Hurwitz (X : Int_Array) return Boolean
   is (Odd_Mask (X) = 0 or else Odd_Mask (X) = 15);

   --  Lattice kind: Order = 0 stands for the Hurwitz quaternions.
   function Member (Order : Integer; X : Int_Array) return Boolean
   is (if Order = 0 then Is_Hurwitz (X) else Is_Octonion (Order, X));

   function Size (Order : Integer) return Natural
   is (if Order = 0 then 4 else 8);

   function Nearest
     (Order : Integer; N, D : Big_Array; Item : out Int_Array) return Error;
   function Nearest
     (Order : Integer; N, D : Big_Array; Item : out Int_Array) return Error
   is
      Len    : constant Natural := Size (Order);
      Count  : constant Natural := (if Order = 0 then 2 else 16);
      Found  : Boolean := False;
      BestN  : Big_Integer := To_Big_Integer (0);
      BestD  : Big_Integer := To_Big_Integer (1);
      Cand   : Int_Array (0 .. Len - 1);
      Best   : Int_Array (0 .. Len - 1) := [others => 0];
      Failed : Boolean := False;
      Two    : constant Big_Integer := To_Big_Integer (2);
   begin
      for K in 0 .. Count - 1 loop
         declare
            M  : constant Mask :=
              (if Order = 0 then (if K = 0 then 0 else 15) else Coset (K));
            DN : Big_Integer := To_Big_Integer (0);
            DD : Big_Integer := To_Big_Integer (1);
         begin
            for I in 0 .. Len - 1 loop
               declare
                  Src : constant Natural :=
                    (if Order = 0
                     then I
                     elsif I = 0
                     then Order
                     elsif I = Order
                     then 0
                     else I);
                  Odd : constant Boolean :=
                    (Interfaces.Shift_Right (M, I) and 1) = 1;
                  TN  : constant Big_Integer :=
                    Two * N (Src)
                    - (if Odd then D (Src) else To_Big_Integer (0));
                  TD  : constant Big_Integer := Two * D (Src);
                  Mm  : constant Big_Integer := Floor_Div (TN + D (Src), TD);
                  Dev : constant Big_Integer := TN - Mm * TD;
                  V   : constant Big_Integer :=
                    Two * Mm + (if Odd then To_Big_Integer (1)
                                else To_Big_Integer (0));
               begin
                  DN := DN * TD * TD + Dev * Dev * DD;
                  DD := DD * TD * TD;
                  if Fits (V) then
                     Cand (I) := Conv.From_Big_Integer (V);
                  else
                     Failed := True;
                     Cand (I) := 0;
                  end if;
               end;
            end loop;
            if Failed then
               return Overflow;
            end if;
            if not Found or else DN * BestD < BestN * DD then
               Found := True;
               BestN := DN;
               BestD := DD;
               Best := Cand;
            end if;
         end;
      end loop;
      --  Octonion coordinates were read in the swapped order; swap back.
      if Order = 0 then
         Item := Best;
      else
         Item := Swapped (Best, Order);
      end if;
      return (Kind => No_Error);
   end Nearest;

   procedure Nearest_Of
     (Order : Integer;
      P     : Ratio_Array;
      Item  : out Int_Array;
      Err   : out Error);
   procedure Nearest_Of
     (Order : Integer;
      P     : Ratio_Array;
      Item  : out Int_Array;
      Err   : out Error)
   is
      Len : constant Natural := Size (Order);
      N   : Big_Array (0 .. Len - 1);
      D   : Big_Array (0 .. Len - 1);
   begin
      if P'Length /= Len then
         Err := Invalid (Name_P'Access, Length_Text'Access);
      elsif Item'Length < Len then
         Err := Invalid (Name_Out'Access, Small_Text'Access);
      else
         for I in 0 .. Len - 1 loop
            N (I) := Exact.Numerator (P (P'First + I));
            D (I) := Exact.Denominator (P (P'First + I));
         end loop;
         declare
            R : Int_Array (0 .. Len - 1);
         begin
            Err := Nearest (Order, N, D, R);
            if Err.Kind = No_Error then
               Item (Item'First .. Item'First + Len - 1) := R;
            end if;
         end;
      end if;
   end Nearest_Of;

   procedure Hurwitz_Nearest_Exact
     (P : Ratio_Array; Item : out Int_Array; Err : out Error) is
   begin
      Nearest_Of (0, P, Item, Err);
   end Hurwitz_Nearest_Exact;

   procedure Octonion_Nearest_Exact
     (Order : Integer;
      P     : Ratio_Array;
      Item  : out Int_Array;
      Err   : out Error) is
   begin
      Err := Order_Error (Order);
      if Err.Kind = No_Error then
         Nearest_Of (Order, P, Item, Err);
      end if;
   end Octonion_Nearest_Exact;

   --  Product of doubled coordinates, as Big_Integer sums (4 times the
   --  doubled product). Basis signs come from the signature of the algebra.
   function Product
     (Sig : Signature; A, B : Big_Array) return Big_Array;
   function Product (Sig : Signature; A, B : Big_Array) return Big_Array is
      R : Big_Array (A'Range) := [others => To_Big_Integer (0)];
      S : Integer;
      K : Natural;
      E : Error;
   begin
      for I in A'Range loop
         for J in B'Range loop
            C.Basis_Product (Sig, I, J, S, K, E);
            if S > 0 then
               R (K) := R (K) + A (I) * B (J);
            elsif S < 0 then
               R (K) := R (K) - A (I) * B (J);
            end if;
         end loop;
      end loop;
      return R;
   end Product;

   function To_Big (X : Int_Array) return Big_Array;
   function To_Big (X : Int_Array) return Big_Array is
      R : Big_Array (0 .. X'Length - 1);
   begin
      for I in R'Range loop
         R (I) := Big (X (X'First + I));
      end loop;
      return R;
   end To_Big;

   function Norm (X : Int_Array; Value : out Long_Long_Integer) return Error;
   function Norm (X : Int_Array; Value : out Long_Long_Integer) return Error
   is
      S : Big_Integer := To_Big_Integer (0);
   begin
      Value := 0;
      for V of X loop
         S := S + Big (V) * Big (V);
      end loop;
      S := Floor_Div (S, To_Big_Integer (4));
      if not Fits (S) then
         return Overflow;
      end if;
      Value := Conv.From_Big_Integer (S);
      return (Kind => No_Error);
   end Norm;

   procedure Div_Rem
     (Order : Integer;
      Right : Boolean;
      A, B  : Int_Array;
      Q, R  : out Int_Array;
      Err   : out Error);
   procedure Div_Rem
     (Order : Integer;
      Right : Boolean;
      A, B  : Int_Array;
      Q, R  : out Int_Array;
      Err   : out Error)
   is
      Len : constant Natural := Size (Order);
      Sig : constant Signature :=
        (if Order = 0 then Quaternion else Octonion);
      NB  : Long_Long_Integer;
      NA  : Long_Long_Integer;
      Un  : Long_Long_Integer;
   begin
      Q := [others => 0];
      R := [others => 0];
      if A'Length /= Len then
         Err := Invalid (Name_A'Access, Length_Text'Access);
         return;
      elsif B'Length /= Len then
         Err := Invalid (Name_B'Access, Length_Text'Access);
         return;
      elsif Q'Length < Len or else R'Length < Len then
         Err := Invalid (Name_Out'Access, Small_Text'Access);
         return;
      elsif not Member (Order, B) then
         Err := Invalid (Name_B'Access, Lattice_Text'Access);
         return;
      elsif not Member (Order, A) then
         Err := Invalid (Name_A'Access, Lattice_Text'Access);
         return;
      end if;
      Err := Norm (B, NB);
      if Err.Kind = No_Error then
         Err := Norm (A, NA);
      end if;
      if Err.Kind /= No_Error then
         return;
      elsif NB = 0 then
         Err := Invalid (Name_B'Access, Zero_Text'Access);
         return;
      end if;
      Un := NB;
      if Big (Un) * To_Big_Integer (4) > Big (Long_Long_Integer'Last) then
         Err := Overflow;
         return;
      end if;
      declare
         Den : constant Big_Integer := Big (Un) * To_Big_Integer (4);
         BB  : Big_Array := To_Big (B);
         AA  : constant Big_Array := To_Big (A);
         T   : Big_Array (0 .. Len - 1);
         D   : constant Big_Array (0 .. Len - 1) := [others => Den];
         Qi  : Int_Array (0 .. Len - 1);
         QB  : Big_Array (0 .. Len - 1);
         Qbg : Big_Array (0 .. Len - 1);
      begin
         for I in 1 .. Len - 1 loop
            BB (I) := -BB (I);
         end loop;
         if Right then
            T := Product (Sig, AA, BB);
         else
            T := Product (Sig, BB, AA);
         end if;
         for I in 0 .. Len - 1 loop
            if not Fits (T (I)) then
               Err := Overflow;
               return;
            end if;
         end loop;
         Err := Nearest (Order, T, D, Qi);
         if Err.Kind /= No_Error then
            return;
         end if;
         if Order /= 0 and then not Is_Octonion (Order, Qi) then
            Err := Invalid (Name_A'Access, Lattice_Text'Access);
            return;
         end if;
         Qbg := To_Big (Qi);
         BB := To_Big (B);
         if Right then
            QB := Product (Sig, Qbg, BB);
         else
            QB := Product (Sig, BB, Qbg);
         end if;
         for I in 0 .. Len - 1 loop
            if not Fits (QB (I)) then
               Err := Overflow;
               return;
            elsif QB (I) mod To_Big_Integer (2) /= To_Big_Integer (0) then
               Err := Invalid (Name_A'Access, Whole_Text'Access);
               return;
            end if;
            QB (I) := QB (I) / To_Big_Integer (2);
         end loop;
         for I in 0 .. Len - 1 loop
            declare
               Diff : constant Big_Integer := AA (I) - QB (I);
            begin
               if not Fits (Diff) then
                  Err := Overflow;
                  return;
               end if;
               Q (Q'First + I) := Qi (I);
               R (R'First + I) := Conv.From_Big_Integer (Diff);
            end;
         end loop;
      end;
      Err := (Kind => No_Error);
   end Div_Rem;

   procedure Hurwitz_Div_Rem_Right
     (A, B : Int_Array; Q, R : out Int_Array; Err : out Error) is
   begin
      Div_Rem (0, True, A, B, Q, R, Err);
   end Hurwitz_Div_Rem_Right;

   procedure Hurwitz_Div_Rem_Left
     (A, B : Int_Array; Q, R : out Int_Array; Err : out Error) is
   begin
      Div_Rem (0, False, A, B, Q, R, Err);
   end Hurwitz_Div_Rem_Left;

   procedure Octonion_Div_Rem_Right
     (Order : Integer;
      A, B  : Int_Array;
      Q, R  : out Int_Array;
      Err   : out Error)
   is
   begin
      Err := Order_Error (Order);
      if Err.Kind = No_Error then
         Div_Rem (Order, True, A, B, Q, R, Err);
      end if;
   end Octonion_Div_Rem_Right;

   procedure Octonion_Div_Rem_Left
     (Order : Integer;
      A, B  : Int_Array;
      Q, R  : out Int_Array;
      Err   : out Error)
   is
   begin
      Err := Order_Error (Order);
      if Err.Kind = No_Error then
         Div_Rem (Order, False, A, B, Q, R, Err);
      end if;
   end Octonion_Div_Rem_Left;

   generic
      with procedure Visit (X : Int_Array);
      Order : Integer;
   procedure Walk (Target : Long_Long_Integer);
   procedure Walk (Target : Long_Long_Integer) is
      Len : constant Natural := Size (Order);
      X   : Int_Array (0 .. Len - 1) := [others => 0];

      procedure Step (I : Natural; Rest : Long_Long_Integer);
      procedure Step (I : Natural; Rest : Long_Long_Integer) is
         V : Long_Long_Integer := 0;
      begin
         if I = Len then
            if Rest = 0 and then Member (Order, X) then
               Visit (X);
            end if;
            return;
         end if;
         while V = 0 or else V <= Rest / V loop
            X (I) := V;
            Step (I + 1, Rest - V * V);
            if V /= 0 then
               X (I) := -V;
               Step (I + 1, Rest - V * V);
            end if;
            V := V + 1;
         end loop;
         X (I) := 0;
      end Step;
   begin
      Step (0, Target);
   end Walk;

   function Target_Of
     (N : Long_Long_Integer; Target : out Long_Long_Integer) return Error;
   function Target_Of
     (N : Long_Long_Integer; Target : out Long_Long_Integer) return Error is
   begin
      Target := 0;
      if N <= 0 then
         return Invalid (Name_N'Access, Positive_Text'Access);
      elsif N > Long_Long_Integer'Last / 4 then
         return Overflow;
      end if;
      Target := N * 4;
      return (Kind => No_Error);
   end Target_Of;

   procedure Hurwitz_For_Each (N : Long_Long_Integer; Err : out Error) is
      Target : Long_Long_Integer;
      procedure Run is new Walk (Visit, 0);
   begin
      Err := Target_Of (N, Target);
      if Err.Kind = No_Error then
         Run (Target);
      end if;
   end Hurwitz_For_Each;

   procedure Octonion_For_Each
     (Order : Integer; N : Long_Long_Integer; Err : out Error)
   is
      Target : Long_Long_Integer;
      procedure Run is new Walk (Visit, Order);
   begin
      Err := Order_Error (Order);
      if Err.Kind = No_Error then
         Err := Target_Of (N, Target);
      end if;
      if Err.Kind = No_Error then
         Run (Target);
      end if;
   end Octonion_For_Each;
end Ricemath_Algebras.Integral;
