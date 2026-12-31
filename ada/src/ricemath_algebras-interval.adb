with Ricemath_Algebras.Cd;
with Ricemath_Algebras.Real_Types;

package body Ricemath_Algebras.Interval is
   package F is new Ricemath_Algebras.Real_Types (Real);
   package C is new Ricemath_Algebras.Cd (Real);

   Name_A       : aliased constant String := "a";
   Name_B       : aliased constant String := "b";
   Name_Lo      : aliased constant String := "lo";
   Name_Out     : aliased constant String := "out";
   Length_Text  : aliased constant String :=
     "length is not the dimension of the signature";
   End_Text     : aliased constant String := "an end is not finite";
   Order_Text   : aliased constant String :=
     "the lower end is above the upper end";
   Small_Text   : aliased constant String := "the output is too short";
   Name_C       : aliased constant String := "c";
   Name_Inputs  : aliased constant String := "inputs";
   Name_Factors : aliased constant String := "factors";
   Zero_Text    : aliased constant String := "the norm interval holds 0";
   Count_Text   : aliased constant String := "at least one factor is needed";

   Epsilon      : constant Real := Real'Model_Epsilon;
   Min_Positive : constant Real := F.Min_Positive;

   --  Overflow is a flag, as the Go and Rust evaluators keep the first error.
   type Eval is record
      Failed : Boolean := False;
   end record;

   function Max (X, Y : Real) return Real
   is (if X > Y then X else Y);
   function Min (X, Y : Real) return Real
   is (if X < Y then X else Y);

   function Finite (D : in out Eval; V : Real) return Real;
   function Finite (D : in out Eval; V : Real) return Real is
   begin
      if not F.Is_Finite (V) then
         D.Failed := True;
      end if;
      return V;
   end Finite;

   procedure Pair
     (D : in out Eval; V : Real; Exact : Boolean; Lo, Hi : out Real);
   procedure Pair
     (D : in out Eval; V : Real; Exact : Boolean; Lo, Hi : out Real)
   is
      Step : Real;
      W    : constant Real := Finite (D, V);
   begin
      if Exact then
         Lo := W;
         Hi := W;
      else
         Step := Max (F.Abs_Value (W) * Epsilon, Min_Positive * Epsilon);
         Lo := Finite (D, W - Step);
         Hi := Finite (D, W + Step);
      end if;
   end Pair;

   procedure Add_Pair (D : in out Eval; A, B : Real; Lo, Hi : out Real);
   procedure Add_Pair (D : in out Eval; A, B : Real; Lo, Hi : out Real) is
      S  : constant Real := A + B;
      BB : constant Real := S - A;
      E  : constant Real := (A - (S - BB)) + (B - BB);
   begin
      Pair (D, S, F.Abs_Value (E) <= 0.0, Lo, Hi);
   end Add_Pair;

   procedure Split (A : Real; Hi, Lo : out Real);
   procedure Split (A : Real; Hi, Lo : out Real) is
      K : constant Real := Real (2.0**((F.Mantissa_Digits + 1) / 2) + 1.0);
      T : constant Real := K * A;
   begin
      Hi := T - (T - A);
      Lo := A - Hi;
   end Split;

   function Mul_Exact (A, B, P : Real) return Boolean;
   function Mul_Exact (A, B, P : Real) return Boolean is
   begin
      if A = 0.0 or else B = 0.0 then
         return True;
      elsif F.Is_Finite (P)
        and then F.Abs_Value (P) >= Min_Positive / (Epsilon * Epsilon)
      then
         declare
            AH, AL, BH, BL, E : Real;
         begin
            Split (A, AH, AL);
            Split (B, BH, BL);
            E := (((AH * BH - P) + AH * BL) + AL * BH) + AL * BL;
            return F.Is_Finite (E) and then E = 0.0;
         end;
      end if;
      return False;
   end Mul_Exact;

   procedure Mul_Pair (D : in out Eval; A, B : Real; Lo, Hi : out Real);
   procedure Mul_Pair (D : in out Eval; A, B : Real; Lo, Hi : out Real) is
      P : constant Real := A * B;
   begin
      Pair (D, P, Mul_Exact (A, B, P), Lo, Hi);
   end Mul_Pair;

   function Add (D : in out Eval; A, B : Bounds) return Bounds;
   function Add (D : in out Eval; A, B : Bounds) return Bounds is
      L, H, Unused_L, Unused_H : Real;
   begin
      Add_Pair (D, A.Lo, B.Lo, L, Unused_H);
      Add_Pair (D, A.Hi, B.Hi, Unused_L, H);
      return (Lo => L, Hi => H);
   end Add;

   function Neg (A : Bounds) return Bounds
   is (Lo => -A.Hi, Hi => -A.Lo);

   function Mul (D : in out Eval; A, B : Bounds) return Bounds;
   function Mul (D : in out Eval; A, B : Bounds) return Bounds is
      Lo    : Real := Real'Last;
      Hi    : Real := -Real'Last;
      L, H  : Real;
      type Ends is array (1 .. 4, 1 .. 2) of Real;
      Pairs : constant Ends :=
        [[A.Lo, B.Lo], [A.Lo, B.Hi], [A.Hi, B.Lo], [A.Hi, B.Hi]];
   begin
      for K in Pairs'Range (1) loop
         Mul_Pair (D, Pairs (K, 1), Pairs (K, 2), L, H);
         Lo := Min (Lo, L);
         Hi := Max (Hi, H);
      end loop;
      return (Lo => Lo, Hi => Hi);
   end Mul;

   function Sqr (D : in out Eval; A : Bounds) return Bounds;
   function Sqr (D : in out Eval; A : Bounds) return Bounds is
      AL, AH, BL, BH : Real;
   begin
      Mul_Pair (D, A.Lo, A.Lo, AL, AH);
      Mul_Pair (D, A.Hi, A.Hi, BL, BH);
      if A.Lo >= 0.0 then
         return (Lo => AL, Hi => BH);
      elsif A.Hi <= 0.0 then
         return (Lo => BL, Hi => AH);
      else
         return (Lo => 0.0, Hi => Max (AH, BH));
      end if;
   end Sqr;

   function Check
     (Sig : Signature; Name : Text; A : Bounds_Array) return Error;
   function Check (Sig : Signature; Name : Text; A : Bounds_Array) return Error
   is
   begin
      if A'Length /= Dim (Sig) then
         return Invalid (Name, Length_Text'Access);
      end if;
      for V of A loop
         if not F.Is_Finite (V.Lo) or else not F.Is_Finite (V.Hi) then
            return Invalid (Name_Lo'Access, End_Text'Access);
         elsif V.Lo > V.Hi then
            return Invalid (Name_Lo'Access, Order_Text'Access);
         end if;
      end loop;
      return (Kind => No_Error);
   end Check;

   procedure Interval_Mul
     (Sig  : Signature;
      A, B : Bounds_Array;
      Item : in out Bounds_Array;
      Err  : out Error)
   is
      D   : Eval;
      Acc : Bounds_Array (0 .. Dim (Sig) - 1) := [others => (0.0, 0.0)];
   begin
      Err := Check (Sig, Name_A'Access, A);
      if Err.Kind = No_Error then
         Err := Check (Sig, Name_B'Access, B);
      end if;
      if Err.Kind = No_Error and then Item'Length < Dim (Sig) then
         Err := Invalid (Name_Out'Access, Small_Text'Access);
      end if;
      if Err.Kind /= No_Error then
         return;
      end if;
      for I in 0 .. Dim (Sig) - 1 loop
         for J in 0 .. Dim (Sig) - 1 loop
            declare
               S : Integer;
               K : Natural;
               P : Bounds;
               E : Error;
            begin
               C.Basis_Product (Sig, I, J, S, K, E);
               if S /= 0 then
                  P := Mul (D, A (A'First + I), B (B'First + J));
                  if S < 0 then
                     P := Neg (P);
                  end if;
                  Acc (K) := Add (D, Acc (K), P);
               end if;
            end;
         end loop;
      end loop;
      if D.Failed then
         Err := Overflow;
         return;
      end if;
      for I in Acc'Range loop
         Item (Item'First + I) := Acc (I);
      end loop;
   end Interval_Mul;

   procedure Interval_Norm
     (Sig : Signature; A : Bounds_Array; Item : out Bounds; Err : out Error)
   is
      D   : Eval;
      Acc : Bounds := (0.0, 0.0);
   begin
      Item := (0.0, 0.0);
      Err := Check (Sig, Name_A'Access, A);
      if Err.Kind /= No_Error then
         return;
      end if;
      for I in 0 .. Dim (Sig) - 1 loop
         declare
            W  : constant Integer := C.Weight (Sig, I);
            Sq : Bounds;
         begin
            if W /= 0 then
               Sq := Sqr (D, A (A'First + I));
               if W < 0 then
                  Sq := Neg (Sq);
               end if;
               Acc := Add (D, Acc, Sq);
            end if;
         end;
      end loop;
      if D.Failed then
         Err := Overflow;
      else
         Item := Acc;
      end if;
   end Interval_Norm;

   function Hull (A, B : Bounds) return Bounds
   is (Lo => Min (A.Lo, B.Lo), Hi => Max (A.Hi, B.Hi));

   procedure Div_Pair (D : in out Eval; A, B : Real; Lo, Hi : out Real);
   procedure Div_Pair (D : in out Eval; A, B : Real; Lo, Hi : out Real) is
      Q : constant Real := Finite (D, A / B);
      P : Real;
   begin
      if A = 0.0 then
         Lo := Q;
         Hi := Q;
      else
         P := Q * B;
         Pair (D, Q, Mul_Exact (Q, B, P) and then P - A = 0.0, Lo, Hi);
      end if;
   end Div_Pair;

   function Div (D : in out Eval; A, B : Bounds) return Bounds;
   function Div (D : in out Eval; A, B : Bounds) return Bounds is
      Lo    : Real := Real'Last;
      Hi    : Real := -Real'Last;
      L, H  : Real;
      type Ends is array (1 .. 4, 1 .. 2) of Real;
      Pairs : constant Ends :=
        [[A.Lo, B.Lo], [A.Lo, B.Hi], [A.Hi, B.Lo], [A.Hi, B.Hi]];
   begin
      for K in Pairs'Range (1) loop
         Div_Pair (D, Pairs (K, 1), Pairs (K, 2), L, H);
         Lo := Min (Lo, L);
         Hi := Max (Hi, H);
      end loop;
      return (Lo => Lo, Hi => Hi);
   end Div;

   --  Products of two elements; the arrays are indexed from their own First.
   function Mul_Core
     (D : in out Eval; Sig : Signature; A, B : Bounds_Array)
      return Bounds_Array;
   function Mul_Core
     (D : in out Eval; Sig : Signature; A, B : Bounds_Array)
      return Bounds_Array
   is
      Acc : Bounds_Array (0 .. Dim (Sig) - 1) := [others => (0.0, 0.0)];
   begin
      for I in 0 .. Dim (Sig) - 1 loop
         for J in 0 .. Dim (Sig) - 1 loop
            declare
               S : Integer;
               K : Natural;
               P : Bounds;
               E : Error;
            begin
               C.Basis_Product (Sig, I, J, S, K, E);
               if S /= 0 then
                  P := Mul (D, A (A'First + I), B (B'First + J));
                  if S < 0 then
                     P := Neg (P);
                  end if;
                  Acc (K) := Add (D, Acc (K), P);
               end if;
            end;
         end loop;
      end loop;
      return Acc;
   end Mul_Core;

   function Conj_Core (A : Bounds_Array) return Bounds_Array;
   function Conj_Core (A : Bounds_Array) return Bounds_Array is
      R : Bounds_Array (0 .. A'Length - 1);
   begin
      for I in R'Range loop
         R (I) := (if I = 0 then A (A'First) else Neg (A (A'First + I)));
      end loop;
      return R;
   end Conj_Core;

   function Norm_Core
     (D : in out Eval; Sig : Signature; A : Bounds_Array) return Bounds;
   function Norm_Core
     (D : in out Eval; Sig : Signature; A : Bounds_Array) return Bounds
   is
      Acc : Bounds := (0.0, 0.0);
   begin
      for I in 0 .. Dim (Sig) - 1 loop
         declare
            W  : constant Integer := C.Weight (Sig, I);
            Sq : Bounds;
         begin
            if W /= 0 then
               Sq := Sqr (D, A (A'First + I));
               if W < 0 then
                  Sq := Neg (Sq);
               end if;
               Acc := Add (D, Acc, Sq);
            end if;
         end;
      end loop;
      return Acc;
   end Norm_Core;

   function Out_Check (Sig : Signature; Item : Bounds_Array) return Error;
   function Out_Check (Sig : Signature; Item : Bounds_Array) return Error is
   begin
      if Item'Length < Dim (Sig) then
         return Invalid (Name_Out'Access, Small_Text'Access);
      end if;
      return (Kind => No_Error);
   end Out_Check;

   procedure Interval_Conj
     (Sig  : Signature;
      A    : Bounds_Array;
      Item : in out Bounds_Array;
      Err  : out Error) is
   begin
      Err := Check (Sig, Name_A'Access, A);
      if Err.Kind = No_Error then
         Err := Out_Check (Sig, Item);
      end if;
      if Err.Kind /= No_Error then
         return;
      end if;
      declare
         R : constant Bounds_Array := Conj_Core (A);
      begin
         for I in R'Range loop
            Item (Item'First + I) := R (I);
         end loop;
      end;
   end Interval_Conj;

   procedure Interval_Associator
     (Sig     : Signature;
      A, B, C : Bounds_Array;
      Item    : in out Bounds_Array;
      Err     : out Error)
   is
      D : Eval;
   begin
      Err := Check (Sig, Name_A'Access, A);
      if Err.Kind = No_Error then
         Err := Check (Sig, Name_B'Access, B);
      end if;
      if Err.Kind = No_Error then
         Err := Check (Sig, Name_C'Access, C);
      end if;
      if Err.Kind = No_Error then
         Err := Out_Check (Sig, Item);
      end if;
      if Err.Kind /= No_Error then
         return;
      end if;
      declare
         L : constant Bounds_Array :=
           Mul_Core (D, Sig, Mul_Core (D, Sig, A, B), C);
         R : constant Bounds_Array :=
           Mul_Core (D, Sig, A, Mul_Core (D, Sig, B, C));
         O : Bounds_Array (0 .. Dim (Sig) - 1);
      begin
         for I in O'Range loop
            O (I) := Add (D, L (I), Neg (R (I)));
         end loop;
         if D.Failed then
            Err := Overflow;
            return;
         end if;
         for I in O'Range loop
            Item (Item'First + I) := O (I);
         end loop;
      end;
   end Interval_Associator;

   procedure Check_Evaluate_Inputs
     (Sig         : Signature;
      Steps       : Ricemath_Algebras.Expression.Step_Array;
      Input_Count : Natural;
      Inputs      : Bounds_Array;
      Item        : Bounds_Array;
      Stack       : out Natural;
      Err         : out Error);
   procedure Check_Evaluate_Inputs
     (Sig         : Signature;
      Steps       : Ricemath_Algebras.Expression.Step_Array;
      Input_Count : Natural;
      Inputs      : Bounds_Array;
      Item        : Bounds_Array;
      Stack       : out Natural;
      Err         : out Error)
   is
      use Ricemath_Algebras.Expression;
      N : constant Natural := Dim (Sig);
   begin
      Check_Expression (Steps, Input_Count, Stack, Err);
      if Err.Kind = No_Error and then Inputs'Length /= Input_Count * N then
         Err := Invalid (Name_Inputs'Access, Length_Text'Access);
      end if;
      if Err.Kind = No_Error then
         for V of Inputs loop
            if not F.Is_Finite (V.Lo) or else not F.Is_Finite (V.Hi) then
               Err := Invalid (Name_Lo'Access, End_Text'Access);
            elsif V.Lo > V.Hi and then Err.Kind = No_Error then
               Err := Invalid (Name_Lo'Access, Order_Text'Access);
            end if;
         end loop;
      end if;
      if Err.Kind = No_Error then
         Err := Out_Check (Sig, Item);
      end if;
   end Check_Evaluate_Inputs;

   procedure Add_Sub_Step
     (D      : in out Eval;
      St     : in out Bounds_Array;
      N      : Natural;
      A0, B0 : Natural;
      Is_Sub : Boolean);
   procedure Add_Sub_Step
     (D      : in out Eval;
      St     : in out Bounds_Array;
      N      : Natural;
      A0, B0 : Natural;
      Is_Sub : Boolean) is
   begin
      for I in 0 .. N - 1 loop
         St (A0 + I) :=
           Add
             (D,
              St (A0 + I),
              (if Is_Sub then Neg (St (B0 + I)) else St (B0 + I)));
      end loop;
   end Add_Sub_Step;

   procedure Interval_Inverse
     (Sig  : Signature;
      A    : Bounds_Array;
      Item : in out Bounds_Array;
      Err  : out Error)
   is
      use Ricemath_Algebras.Expression;
      Steps : constant Step_Array :=
        [(Kind => Input, Input_No => 0), (Kind => Inv, Input_No => 0)];
   begin
      Interval_Evaluate (Sig, Steps, 1, A, Item, Err);
   end Interval_Inverse;

   procedure Interval_Evaluate
     (Sig         : Signature;
      Steps       : Ricemath_Algebras.Expression.Step_Array;
      Input_Count : Natural;
      Inputs      : Bounds_Array;
      Item        : in out Bounds_Array;
      Err         : out Error)
   is
      use Ricemath_Algebras.Expression;
      N     : constant Natural := Dim (Sig);
      Stack : Natural;
   begin
      Check_Evaluate_Inputs
        (Sig, Steps, Input_Count, Inputs, Item, Stack, Err);
      if Err.Kind /= No_Error then
         return;
      end if;
      declare
         D   : Eval;
         St  : Bounds_Array (0 .. Stack * N - 1) := [others => (0.0, 0.0)];
         Top : Natural := 0;   --  number of elements on the stack
      begin
         for S of Steps loop
            declare
               B0 : constant Natural :=
                 (if Top >= 1 then (Top - 1) * N else 0);
               A0 : constant Natural :=
                 (if Top >= 2 then (Top - 2) * N else 0);
            begin
               case S.Kind is
                  when Input     =>
                     for I in 0 .. N - 1 loop
                        St (Top * N + I) :=
                          Inputs (Inputs'First + S.Input_No * N + I);
                     end loop;
                     Top := Top + 1;

                  when Mul       =>
                     declare
                        T : constant Bounds_Array :=
                          Mul_Core
                            (D,
                             Sig,
                             St (A0 .. A0 + N - 1),
                             St (B0 .. B0 + N - 1));
                     begin
                        St (A0 .. A0 + N - 1) := T;
                     end;
                     Top := Top - 1;

                  when Add | Sub =>
                     Add_Sub_Step (D, St, N, A0, B0, S.Kind = Sub);
                     Top := Top - 1;

                  when Neg       =>
                     for I in 0 .. N - 1 loop
                        St (B0 + I) := Neg (St (B0 + I));
                     end loop;

                  when Conj      =>
                     St (B0 .. B0 + N - 1) :=
                       Conj_Core (St (B0 .. B0 + N - 1));

                  when Inv       =>
                     declare
                        Nm : constant Bounds :=
                          Norm_Core (D, Sig, St (B0 .. B0 + N - 1));
                        T  : Bounds_Array := Conj_Core (St (B0 .. B0 + N - 1));
                     begin
                        if not D.Failed
                          and then Nm.Lo <= 0.0
                          and then Nm.Hi >= 0.0
                        then
                           Err := No_Value_Error (Zero_Text'Access);
                           return;
                        end if;
                        for I in T'Range loop
                           T (I) := Div (D, T (I), Nm);
                        end loop;
                        St (B0 .. B0 + N - 1) := T;
                     end;
               end case;
            end;
            if D.Failed then
               Err := Overflow;
               return;
            end if;
         end loop;
         for I in 0 .. N - 1 loop
            Item (Item'First + I) := St (I);
         end loop;
      end;
   end Interval_Evaluate;

   procedure Interval_Product_All_Orders
     (Sig     : Signature;
      Count   : Natural;
      Factors : Bounds_Array;
      Item    : in out Bounds_Array;
      Err     : out Error)
   is
      N : constant Natural := Dim (Sig);
   begin
      Err := (Kind => No_Error);
      if Count = 0 then
         Err := Invalid (Name_Factors'Access, Count_Text'Access);
      elsif Factors'Length /= Count * N then
         Err := Invalid (Name_Factors'Access, Length_Text'Access);
      else
         for V of Factors loop
            if not F.Is_Finite (V.Lo) or else not F.Is_Finite (V.Hi) then
               Err := Invalid (Name_Lo'Access, End_Text'Access);
            elsif V.Lo > V.Hi and then Err.Kind = No_Error then
               Err := Invalid (Name_Lo'Access, Order_Text'Access);
            end if;
         end loop;
      end if;
      if Err.Kind = No_Error then
         Err := Out_Check (Sig, Item);
      end if;
      if Err.Kind /= No_Error then
         return;
      end if;
      declare
         D   : Eval;
         --  Cell (I, J) starts at ((I * Count) + J) * N.
         Tab : Bounds_Array (0 .. Count * Count * N - 1) :=
           [others => (0.0, 0.0)];
         function Cell (I, J : Natural) return Natural
         is ((I * Count + J) * N);
      begin
         for I in 0 .. Count - 1 loop
            for K in 0 .. N - 1 loop
               Tab (Cell (I, I) + K) := Factors (Factors'First + I * N + K);
            end loop;
         end loop;
         for Len in 2 .. Count loop
            for I in 0 .. Count - Len loop
               declare
                  J    : constant Natural := I + Len - 1;
                  Best : Bounds_Array (0 .. N - 1);
               begin
                  for K in I .. J - 1 loop
                     declare
                        L : constant Natural := Cell (I, K);
                        R : constant Natural := Cell (K + 1, J);
                        P : constant Bounds_Array :=
                          Mul_Core
                            (D,
                             Sig,
                             Tab (L .. L + N - 1),
                             Tab (R .. R + N - 1));
                     begin
                        for M in 0 .. N - 1 loop
                           Best (M) :=
                             (if K = I then P (M) else Hull (Best (M), P (M)));
                        end loop;
                     end;
                  end loop;
                  for M in 0 .. N - 1 loop
                     Tab (Cell (I, J) + M) := Best (M);
                  end loop;
               end;
            end loop;
         end loop;
         if D.Failed then
            Err := Overflow;
            return;
         end if;
         for M in 0 .. N - 1 loop
            Item (Item'First + M) := Tab (Cell (0, Count - 1) + M);
         end loop;
      end;
   end Interval_Product_All_Orders;
end Ricemath_Algebras.Interval;
