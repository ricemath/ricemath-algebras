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

   procedure Mul_Pair (D : in out Eval; A, B : Real; Lo, Hi : out Real);
   procedure Mul_Pair (D : in out Eval; A, B : Real; Lo, Hi : out Real) is
      P     : constant Real := A * B;
      Exact : Boolean := False;
   begin
      if A = 0.0 or else B = 0.0 then
         Exact := True;
      elsif F.Is_Finite (P)
        and then F.Abs_Value (P) >= Min_Positive / (Epsilon * Epsilon)
      then
         declare
            AH, AL, BH, BL, E : Real;
         begin
            Split (A, AH, AL);
            Split (B, BH, BL);
            E := (((AH * BH - P) + AH * BL) + AL * BH) + AL * BL;
            Exact := F.Is_Finite (E) and then E = 0.0;
         end;
      end if;
      Pair (D, P, Exact, Lo, Hi);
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
      Lo : Real := Real'Last;
      Hi : Real := -Real'Last;
      L, H : Real;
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
   function Check
     (Sig : Signature; Name : Text; A : Bounds_Array) return Error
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
end Ricemath_Algebras.Interval;
