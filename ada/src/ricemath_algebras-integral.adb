with Ada.Numerics.Big_Numbers.Big_Integers;
use Ada.Numerics.Big_Numbers.Big_Integers;
with Ricemath_Algebras.Cd;
with Ricemath_Algebras.Signatures;

package body Ricemath_Algebras.Integral
  with
    SPARK_Mode => Off
    --  The body has the same mode as its spec.
is
   use type Interfaces.Unsigned_64;
   use type Interfaces.Unsigned_8;

   package Conv is new Signed_Conversions (Int);
   package C is new Ricemath_Algebras.Cd (Long_Float);

   subtype Wide is Long_Long_Long_Integer;
   subtype U8 is Interfaces.Unsigned_8;
   subtype U64 is Interfaces.Unsigned_64;

   Overflow_Seen : exception;
   --  An internal overflow of the 64-bit integer; the public units map it.

   S_Order     : aliased constant String := "order";
   S_Order_Why : aliased constant String := "must be from 1 to 7";
   S_A         : aliased constant String := "a";
   S_B         : aliased constant String := "b";
   S_N         : aliased constant String := "n";
   S_P         : aliased constant String := "p";
   S_Index     : aliased constant String := "index";
   S_Hur       : aliased constant String := "not a Hurwitz quaternion";
   S_Oct       : aliased constant String :=
     "not an integral octonion of this order";
   S_Prod      : aliased constant String := "product is not integral";
   S_Positive  : aliased constant String := "must be positive";
   S_Below_24  : aliased constant String := "must be below 24";
   S_Below_240 : aliased constant String := "must be below 240";
   S_Finite    : aliased constant String := "must be finite";
   S_Nonzero   : aliased constant String := "must not be zero";
   S_Too_Large : aliased constant String := "coordinate too large";
   S_No_Norm   : aliased constant String := "norm does not fit";

   Line_Masks : constant array (0 .. 6) of U8 :=
     [2#0000_1110#,
      2#0011_0010#,
      2#1100_0010#,
      2#0101_0100#,
      2#1010_0100#,
      2#1001_1000#,
      2#0110_1000#];
   --  The seven lines {a, b, a xor b} of the table, as masks of the places.

   function Coset (Index : Natural) return U8;
   function Coset (Index : Natural) return U8 is
   begin
      if Index = 0 then
         return 0;
      elsif Index = 1 then
         return 16#FF#;
      elsif Index <= 8 then
         return Line_Masks (Index - 2) or 1;
      else
         return not (Line_Masks (Index - 9) or 1);
      end if;
   end Coset;

   function Odd (X : Int_Array) return U8;
   function Odd (X : Int_Array) return U8 is
      M : U8 := 0;
   begin
      for I in X'Range loop
         if X (I) mod 2 /= 0 then
            M := M or Interfaces.Shift_Left (1, I - X'First);
         end if;
      end loop;
      return M;
   end Odd;

   generic
      type Item is private;
      type Arr is array (Natural range <>) of Item;
   function Swap (X : Arr; Order : Natural) return Arr;
   function Swap (X : Arr; Order : Natural) return Arr is
      R : Arr := X;
   begin
      R (R'First) := X (X'First + Order);
      R (R'First + Order) := X (X'First);
      return R;
   end Swap;

   function Swap_Int is new Swap (Int, Int_Array);
   function Swap_Float is new Swap (Long_Float, Float_Array);

   type Frac is record
      Num : Big_Integer := To_Big_Integer (0);
      Den : Big_Integer := To_Big_Integer (1);
   end record;
   --  A fraction with a positive denominator.

   type Frac_Array is array (Natural range <>) of Frac;
   function Swap_Frac is new Swap (Frac, Frac_Array);

   type Mask_Array is array (Natural range <>) of U8;

   Hurwitz_Masks : constant Mask_Array := [0, 2#1111#];

   function Octonion_Masks return Mask_Array;
   function Octonion_Masks return Mask_Array is
      M : Mask_Array (0 .. 15);
   begin
      for I in M'Range loop
         M (I) := Coset (I);
      end loop;
      return M;
   end Octonion_Masks;

   function Order_Error (Order : Integer) return Error;
   function Order_Error (Order : Integer) return Error is
   begin
      if Order < 1 or else Order > 7 then
         return Invalid (S_Order'Access, S_Order_Why'Access);
      end if;
      return (Kind => No_Error);
   end Order_Error;

   function In_S (X : Octonion) return Boolean;
   function In_S (X : Octonion) return Boolean is
      M : constant U8 := Odd (X);
   begin
      for I in 0 .. 15 loop
         if Coset (I) = M then
            return True;
         end if;
      end loop;
      return False;
   end In_S;

   function Member (Order : Natural; X : Int_Array) return Boolean;
   --  Order 0 stands for the Hurwitz order.
   function Member (Order : Natural; X : Int_Array) return Boolean is
   begin
      if Order = 0 then
         return Is_Hurwitz (X);
      end if;
      return In_S (Swap_Int (X, Order));
   end Member;

   function Checked_Add (A, B : Int) return Int;
   function Checked_Add (A, B : Int) return Int is
      W : constant Wide := Wide (A) + Wide (B);
   begin
      if W > Wide (Int'Last) or else W < Wide (Int'First) then
         raise Overflow_Seen;
      end if;
      return Int (W);
   end Checked_Add;

   function Checked_Sub (A, B : Int) return Int;
   function Checked_Sub (A, B : Int) return Int is
      W : constant Wide := Wide (A) - Wide (B);
   begin
      if W > Wide (Int'Last) or else W < Wide (Int'First) then
         raise Overflow_Seen;
      end if;
      return Int (W);
   end Checked_Sub;

   function Checked_Mul (A, B : Int) return Int;
   function Checked_Mul (A, B : Int) return Int is
      W : constant Wide := Wide (A) * Wide (B);
   begin
      if W > Wide (Int'Last) or else W < Wide (Int'First) then
         raise Overflow_Seen;
      end if;
      return Int (W);
   end Checked_Mul;

   function Sum_Squares (A : Int_Array) return Int;
   function Sum_Squares (A : Int_Array) return Int is
      S : Int := 0;
   begin
      for V of A loop
         S := Checked_Add (S, Checked_Mul (V, V));
      end loop;
      return S;
   end Sum_Squares;

   procedure Mul_Std (Levels : Positive; A, B : Int_Array; P : out Int_Array);
   --  The Cayley-Dickson product of the standard signature; checked.
   procedure Mul_Std (Levels : Positive; A, B : Int_Array; P : out Int_Array)
   is
      Sig : constant Signatures.Signature :=
        (if Levels = 2 then Signatures.Quaternion else Signatures.Octonion);
      N   : constant Natural := A'Length;
      S   : Integer;
      T   : Int;
   begin
      P := [others => 0];
      for I in 0 .. N - 1 loop
         for J in 0 .. N - 1 loop
            S := C.Sign (Sig, I, J);
            if S /= 0 then
               T := Checked_Mul (A (A'First + I), B (B'First + J));
               if S < 0 then
                  T := Checked_Sub (0, T);
               end if;
               P (P'First + Natural (U8 (I) xor U8 (J))) :=
                 Checked_Add (P (P'First + Natural (U8 (I) xor U8 (J))), T);
            end if;
         end loop;
      end loop;
   end Mul_Std;

   procedure Halve (P : in out Int_Array; Err : out Error);
   procedure Halve (P : in out Int_Array; Err : out Error) is
   begin
      Err := (Kind => No_Error);
      for V of P loop
         if V mod 2 /= 0 then
            Err := Invalid (S_A'Access, S_Prod'Access);
            return;
         end if;
         V := V / 2;
      end loop;
   end Halve;

   procedure Norm_Gen
     (Order : Natural; A : Int_Array; Result : out Int; Err : out Error);
   procedure Norm_Gen
     (Order : Natural; A : Int_Array; Result : out Int; Err : out Error) is
   begin
      Result := 0;
      Err := (Kind => No_Error);
      if not Member (Order, A) then
         Err :=
           Invalid
             (S_A'Access, (if Order = 0 then S_Hur'Access else S_Oct'Access));
         return;
      end if;
      Result := Sum_Squares (A) / 4;
   exception
      when Overflow_Seen =>
         Result := 0;
         Err := Overflow;
   end Norm_Gen;

   procedure Mul_Gen
     (Order  : Natural;
      A, B   : Int_Array;
      Result : out Int_Array;
      Err    : out Error);
   procedure Mul_Gen
     (Order  : Natural;
      A, B   : Int_Array;
      Result : out Int_Array;
      Err    : out Error) is
   begin
      Result := [others => 0];
      Err := (Kind => No_Error);
      if not Member (Order, A) or else not Member (Order, B) then
         Err :=
           Invalid
             (S_A'Access, (if Order = 0 then S_Hur'Access else S_Oct'Access));
         return;
      end if;
      declare
         P : Int_Array (Result'Range);
      begin
         Mul_Std ((if Order = 0 then 2 else 3), A, B, P);
         Halve (P, Err);
         if Err.Kind = No_Error then
            Result := P;
         end if;
      end;
   exception
      when Overflow_Seen =>
         Result := [others => 0];
         Err := Overflow;
   end Mul_Gen;

   function Is_Hurwitz (X : Hurwitz) return Boolean is
      M : constant U8 := Odd (X);
   begin
      return M = 0 or else M = 2#1111#;
   end Is_Hurwitz;

   procedure Is_Integral_Octonion
     (Order : Integer; X : Octonion; Result : out Boolean; Err : out Error) is
   begin
      Result := False;
      Err := Order_Error (Order);
      if Err.Kind = No_Error then
         Result := In_S (Swap_Int (X, Order));
      end if;
   end Is_Integral_Octonion;

   procedure Hurwitz_Mul
     (A, B : Hurwitz; Result : out Hurwitz; Err : out Error) is
   begin
      Mul_Gen (0, A, B, Result, Err);
   end Hurwitz_Mul;

   procedure Hurwitz_Norm (A : Hurwitz; Result : out Int; Err : out Error) is
   begin
      Norm_Gen (0, A, Result, Err);
   end Hurwitz_Norm;

   procedure Integral_Octonion_Mul
     (Order : Integer; A, B : Octonion; Result : out Octonion; Err : out Error)
   is
   begin
      Result := [others => 0];
      Err := Order_Error (Order);
      if Err.Kind = No_Error then
         Mul_Gen (Order, A, B, Result, Err);
      end if;
   end Integral_Octonion_Mul;

   procedure Octonion_Norm
     (Order : Integer; A : Octonion; Result : out Int; Err : out Error) is
   begin
      Result := 0;
      Err := Order_Error (Order);
      if Err.Kind = No_Error then
         Norm_Gen (Order, A, Result, Err);
      end if;
   end Octonion_Norm;

   procedure Hurwitz_Count
     (N      : Interfaces.Unsigned_64;
      Result : out Interfaces.Unsigned_64;
      Err    : out Error)
   is
      S : U64 := 0;
   begin
      Result := 0;
      Err := (Kind => No_Error);
      if N = 0 then
         Err := Invalid (S_N'Access, S_Positive'Access);
         return;
      end if;
      for D in 1 .. N loop
         if N mod D = 0 and then D mod 2 = 1 then
            S := S + D;
            if S < D then
               Err := Overflow;
               return;
            end if;
         end if;
      end loop;
      if S > U64'Last / 24 then
         Err := Overflow;
         return;
      end if;
      Result := S * 24;
   end Hurwitz_Count;

   procedure Octonion_Count
     (N      : Interfaces.Unsigned_64;
      Result : out Interfaces.Unsigned_64;
      Err    : out Error)
   is
      S, Cube : U64 := 0;
   begin
      Result := 0;
      Err := (Kind => No_Error);
      if N = 0 then
         Err := Invalid (S_N'Access, S_Positive'Access);
         return;
      end if;
      for D in 1 .. N loop
         if N mod D = 0 then
            if D > 2_642_245 then
               Err := Overflow;
               return;
            end if;
            Cube := D * D * D;
            S := S + Cube;
            if S < Cube then
               Err := Overflow;
               return;
            end if;
         end if;
      end loop;
      if S > U64'Last / 240 then
         Err := Overflow;
         return;
      end if;
      Result := S * 240;
   end Octonion_Count;

   procedure Target (N : U64; T : out Int; Err : out Error);
   procedure Target (N : U64; T : out Int; Err : out Error) is
   begin
      T := 0;
      Err := (Kind => No_Error);
      if N = 0 then
         Err := Invalid (S_N'Access, S_Positive'Access);
      elsif N > U64 (Int'Last / 4) then
         Err := No_Value_Error (S_No_Norm'Access);
      else
         T := Int (N) * 4;
      end if;
   end Target;

   generic
      with procedure Visit (X : Int_Array);
   procedure Walk (X : in out Int_Array; I : Natural; Rest : Int);
   --  Every vector with the given sum of squares, in a fixed order, to Visit.
   pragma
     Annotate
       (gnatcheck,
        Exempt_On,
        "Recursive_Subprograms",
        "depth is the vector length, a fixed small limit");
   procedure Walk (X : in out Int_Array; I : Natural; Rest : Int) is
      V : Wide := 0;
   begin
      if I = X'Length then
         if Rest = 0 then
            Visit (X);
         end if;
         return;
      end if;
      while V * V <= Wide (Rest) loop
         X (X'First + I) := Int (V);
         Walk (X, I + 1, Rest - Int (V * V));
         if V /= 0 then
            X (X'First + I) := -Int (V);
            Walk (X, I + 1, Rest - Int (V * V));
         end if;
         V := V + 1;
      end loop;
      X (X'First + I) := 0;
   end Walk;
   pragma Annotate (gnatcheck, Exempt_Off, "Recursive_Subprograms");

   generic
      with procedure Visit (X : Hurwitz);
   procedure Hurwitz_Each (N : U64; Err : out Error);
   procedure Hurwitz_Each (N : U64; Err : out Error) is
      T : Int;
      X : Int_Array (0 .. 3) := [others => 0];

      procedure Leaf (V : Int_Array);
      procedure Leaf (V : Int_Array) is
      begin
         if Is_Hurwitz (V) then
            Visit (V);
         end if;
      end Leaf;

      procedure Go is new Walk (Leaf);
   begin
      Target (N, T, Err);
      if Err.Kind = No_Error then
         Go (X, 0, T);
      end if;
   end Hurwitz_Each;

   generic
      Order : Natural;
      with procedure Visit (X : Octonion);
   procedure Octonion_Each (N : U64; Err : out Error);
   procedure Octonion_Each (N : U64; Err : out Error) is
      T : Int;
      X : Int_Array (0 .. 7) := [others => 0];

      procedure Leaf (V : Int_Array);
      procedure Leaf (V : Int_Array) is
      begin
         if In_S (Swap_Int (V, Order)) then
            Visit (V);
         end if;
      end Leaf;

      procedure Go is new Walk (Leaf);
   begin
      Target (N, T, Err);
      if Err.Kind = No_Error then
         Go (X, 0, T);
      end if;
   end Octonion_Each;

   procedure Hurwitz_For_Each
     (N : Interfaces.Unsigned_64; Visit : Visit_4; Err : out Error)
   is
      procedure Call (X : Hurwitz);
      procedure Call (X : Hurwitz) is
      begin
         Visit (X);
      end Call;

      procedure Each is new Hurwitz_Each (Call);
   begin
      Each (N, Err);
   end Hurwitz_For_Each;

   procedure Octonion_For_Each
     (Order : Integer;
      N     : Interfaces.Unsigned_64;
      Visit : Visit_8;
      Err   : out Error) is
   begin
      Err := Order_Error (Order);
      if Err.Kind /= No_Error then
         return;
      end if;
      declare
         procedure Call (X : Octonion);
         procedure Call (X : Octonion) is
         begin
            Visit (X);
         end Call;

         procedure Each is new Octonion_Each (Order, Call);
      begin
         Each (N, Err);
      end;
   end Octonion_For_Each;

   procedure Hurwitz_Unit
     (Index : Integer; Result : out Hurwitz; Err : out Error)
   is
      K     : Integer := 0;
      Found : Boolean := False;

      procedure Pick (X : Hurwitz);
      procedure Pick (X : Hurwitz) is
      begin
         if K = Index then
            Result := X;
            Found := True;
         end if;
         K := K + 1;
      end Pick;

      procedure Each is new Hurwitz_Each (Pick);
   begin
      Result := [others => 0];
      Each (1, Err);
      if Err.Kind = No_Error and then not Found then
         Err := Invalid (S_Index'Access, S_Below_24'Access);
      end if;
   end Hurwitz_Unit;

   procedure Octonion_Unit
     (Order : Integer; Index : Integer; Result : out Octonion; Err : out Error)
   is
      K     : Integer := 0;
      Found : Boolean := False;
   begin
      Result := [others => 0];
      Err := Order_Error (Order);
      if Err.Kind /= No_Error then
         return;
      end if;
      declare
         procedure Pick (X : Octonion);
         procedure Pick (X : Octonion) is
         begin
            if K = Index then
               Result := X;
               Found := True;
            end if;
            K := K + 1;
         end Pick;

         procedure Each is new Octonion_Each (Order, Pick);
      begin
         Each (1, Err);
      end;
      if Err.Kind = No_Error and then not Found then
         Err := Invalid (S_Index'Access, S_Below_240'Access);
      end if;
   end Octonion_Unit;

   function Too_Large return Error
   is (No_Value_Error (S_Too_Large'Access));

   function Fits_Doubled (M : Int) return Boolean
   is (M <= (Int'Last - 1) / 2 and then M >= Int'First / 2);
   --  True when 2 m + 1 fits.

   procedure Float_Nearest
     (P : Float_Array; Masks : Mask_Array; Q : out Int_Array; Err : out Error);
   procedure Float_Nearest
     (P : Float_Array; Masks : Mask_Array; Q : out Int_Array; Err : out Error)
   is
      Best, Dist : Long_Float := 0.0;
      Have       : Boolean := False;
      Cand       : Int_Array (0 .. P'Length - 1);
      T, R, D    : Long_Float;
      Is_Odd     : Boolean;
      M          : Int;
   begin
      Q := [others => 0];
      Err := (Kind => No_Error);
      for Mask of Masks loop
         Dist := 0.0;
         for I in 0 .. P'Length - 1 loop
            Is_Odd := (Interfaces.Shift_Right (Mask, I) and 1) = 1;
            T := P (P'First + I);
            if Is_Odd then
               T := T - 0.5;
            end if;
            R := Long_Float'Floor (T + 0.5);
            if not (R >= -4.0e18 and then R < 4.0e18) then
               Err := Too_Large;
               return;
            end if;
            D := T - R;
            Dist := Dist + D * D;
            M := Int (R);
            if not Fits_Doubled (M) then
               Err := Too_Large;
               return;
            end if;
            Cand (I) := 2 * M + (if Is_Odd then 1 else 0);
         end loop;
         if not Have or else Dist < Best then
            Have := True;
            Best := Dist;
            Q := Cand;
         end if;
      end loop;
   end Float_Nearest;

   procedure Exact_Nearest
     (P : Frac_Array; Masks : Mask_Array; Q : out Int_Array; Err : out Error);
   procedure Exact_Nearest
     (P : Frac_Array; Masks : Mask_Array; Q : out Int_Array; Err : out Error)
   is
      Zero    : constant Big_Integer := To_Big_Integer (0);
      One     : constant Big_Integer := To_Big_Integer (1);
      Two     : constant Big_Integer := To_Big_Integer (2);
      Low     : constant Big_Integer := Conv.To_Big_Integer (Int'First);
      High    : constant Big_Integer := Conv.To_Big_Integer (Int'Last);
      Best    : Frac := (Zero, One);
      Dist    : Frac;
      Have    : Boolean := False;
      Cand    : Int_Array (0 .. P'Length - 1);
      TN, TD  : Big_Integer;
      A, B, R : Big_Integer;
      Delta_N : Big_Integer;
      Is_Odd  : Boolean;
      M       : Int;
   begin
      Q := [others => 0];
      Err := (Kind => No_Error);
      for Mask of Masks loop
         Dist := (Zero, One);
         for I in 0 .. P'Length - 1 loop
            Is_Odd := (Interfaces.Shift_Right (Mask, I) and 1) = 1;
            TN := Two * P (P'First + I).Num;
            TD := Two * P (P'First + I).Den;
            if Is_Odd then
               TN := TN - P (P'First + I).Den;
            end if;
            --  t = TN / TD; r = floor (t + 1/2).
            A := Two * TN + TD;
            B := Two * TD;
            R := (A - (A mod B)) / B;
            if not In_Range (R, Low, High) then
               Err := Too_Large;
               return;
            end if;
            Delta_N := TN - R * TD;
            Dist :=
              (Num => Dist.Num * TD * TD + Delta_N * Delta_N * Dist.Den,
               Den => Dist.Den * TD * TD);
            M := Conv.From_Big_Integer (R);
            if not Fits_Doubled (M) then
               Err := Too_Large;
               return;
            end if;
            Cand (I) := 2 * M + (if Is_Odd then 1 else 0);
         end loop;
         if not Have or else Dist.Num * Best.Den < Best.Num * Dist.Den then
            Have := True;
            Best := Dist;
            Q := Cand;
         end if;
      end loop;
   end Exact_Nearest;

   function To_Frac (R : Exact.Ratio) return Frac
   is (Num => Exact.Numerator (R), Den => Exact.Denominator (R));

   function Finite (P : Float_Array) return Boolean;
   function Finite (P : Float_Array) return Boolean is
   begin
      for V of P loop
         if V /= V or else V > Long_Float'Last or else V < -Long_Float'Last
         then
            return False;
         end if;
      end loop;
      return True;
   end Finite;

   procedure Hurwitz_Nearest
     (P : Float_Point_4; Result : out Hurwitz; Err : out Error) is
   begin
      Result := [others => 0];
      Err := (Kind => No_Error);
      if not Finite (P) then
         Err := Invalid (S_P'Access, S_Finite'Access);
         return;
      end if;
      Float_Nearest (P, Hurwitz_Masks, Result, Err);
   end Hurwitz_Nearest;

   procedure Hurwitz_Nearest_Exact
     (P : Ratio_Point_4; Result : out Hurwitz; Err : out Error)
   is
      F : Frac_Array (0 .. 3);
   begin
      for I in F'Range loop
         F (I) := To_Frac (P (I));
      end loop;
      Exact_Nearest (F, Hurwitz_Masks, Result, Err);
   end Hurwitz_Nearest_Exact;

   procedure Octonion_Nearest
     (Order  : Integer;
      P      : Float_Point_8;
      Result : out Octonion;
      Err    : out Error) is
   begin
      Result := [others => 0];
      Err := Order_Error (Order);
      if Err.Kind /= No_Error then
         return;
      end if;
      if not Finite (P) then
         Err := Invalid (S_P'Access, S_Finite'Access);
         return;
      end if;
      Float_Nearest (Swap_Float (P, Order), Octonion_Masks, Result, Err);
      if Err.Kind = No_Error then
         Result := Swap_Int (Result, Order);
      end if;
   end Octonion_Nearest;

   procedure Octonion_Nearest_Exact
     (Order  : Integer;
      P      : Ratio_Point_8;
      Result : out Octonion;
      Err    : out Error)
   is
      F : Frac_Array (0 .. 7);
   begin
      Result := [others => 0];
      Err := Order_Error (Order);
      if Err.Kind /= No_Error then
         return;
      end if;
      for I in F'Range loop
         F (I) := To_Frac (P (I));
      end loop;
      Exact_Nearest (Swap_Frac (F, Order), Octonion_Masks, Result, Err);
      if Err.Kind = No_Error then
         Result := Swap_Int (Result, Order);
      end if;
   end Octonion_Nearest_Exact;

   procedure Div_Rem
     (Order : Natural;
      A, B  : Int_Array;
      Left  : Boolean;
      Q, R  : out Int_Array;
      Err   : out Error);
   --  Order 0 is the Hurwitz order.
   procedure Div_Rem
     (Order : Natural;
      A, B  : Int_Array;
      Left  : Boolean;
      Q, R  : out Int_Array;
      Err   : out Error)
   is
      Levels      : constant Positive := (if Order = 0 then 2 else 3);
      NB, NA, Den : Int;
      CB          : Int_Array (0 .. B'Length - 1) := B;
      T           : Int_Array (0 .. B'Length - 1);
      Prod        : Int_Array (0 .. B'Length - 1);
      Pts         : Frac_Array (0 .. B'Length - 1);
      Near        : Int_Array (0 .. B'Length - 1);
   begin
      Q := [others => 0];
      R := [others => 0];
      Norm_Gen (Order, B, NB, Err);
      if Err.Kind /= No_Error then
         return;
      end if;
      if NB = 0 then
         Err := Invalid (S_B'Access, S_Nonzero'Access);
         return;
      end if;
      Den := Checked_Mul (NB, 4);
      Norm_Gen (Order, A, NA, Err);
      if Err.Kind /= No_Error then
         return;
      end if;
      for I in 1 .. CB'Last loop
         CB (I) := Checked_Sub (0, CB (I));
      end loop;
      if Left then
         Mul_Std (Levels, CB, A, T);
      else
         Mul_Std (Levels, A, CB, T);
      end if;
      for I in Pts'Range loop
         Pts (I) :=
           (Num => Conv.To_Big_Integer (T (I)),
            Den => Conv.To_Big_Integer (Den));
      end loop;
      if Order = 0 then
         Exact_Nearest (Pts, Hurwitz_Masks, Near, Err);
      else
         Exact_Nearest (Swap_Frac (Pts, Order), Octonion_Masks, Near, Err);
         if Err.Kind = No_Error then
            Near := Swap_Int (Near, Order);
         end if;
      end if;
      if Err.Kind /= No_Error then
         return;
      end if;
      Q := Near;
      if Left then
         Mul_Gen (Order, B, Q, Prod, Err);
      else
         Mul_Gen (Order, Q, B, Prod, Err);
      end if;
      if Err.Kind /= No_Error then
         return;
      end if;
      for I in R'Range loop
         R (I) := Checked_Sub (A (A'First + I), Prod (I));
      end loop;
   exception
      when Overflow_Seen =>
         Err := Overflow;
   end Div_Rem;

   procedure Hurwitz_Div_Rem_Right
     (A, B : Hurwitz; Q, R : out Hurwitz; Err : out Error) is
   begin
      Div_Rem (0, A, B, False, Q, R, Err);
   end Hurwitz_Div_Rem_Right;

   procedure Hurwitz_Div_Rem_Left
     (A, B : Hurwitz; Q, R : out Hurwitz; Err : out Error) is
   begin
      Div_Rem (0, A, B, True, Q, R, Err);
   end Hurwitz_Div_Rem_Left;

   procedure Octonion_Div_Rem_Right
     (Order : Integer; A, B : Octonion; Q, R : out Octonion; Err : out Error)
   is
   begin
      Q := [others => 0];
      R := [others => 0];
      Err := Order_Error (Order);
      if Err.Kind = No_Error then
         Div_Rem (Order, A, B, False, Q, R, Err);
      end if;
   end Octonion_Div_Rem_Right;

   procedure Octonion_Div_Rem_Left
     (Order : Integer; A, B : Octonion; Q, R : out Octonion; Err : out Error)
   is
   begin
      Q := [others => 0];
      R := [others => 0];
      Err := Order_Error (Order);
      if Err.Kind = No_Error then
         Div_Rem (Order, A, B, True, Q, R, Err);
      end if;
   end Octonion_Div_Rem_Left;

end Ricemath_Algebras.Integral;
