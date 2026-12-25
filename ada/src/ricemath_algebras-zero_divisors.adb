with Ada.Numerics.Long_Elementary_Functions;
use Ada.Numerics.Long_Elementary_Functions;
with Interfaces;
with Ricemath_Algebras.Cd;

package body Ricemath_Algebras.Zero_Divisors
  with
    SPARK_Mode => Off
    --  The body has the same mode as its spec.
is
   use Signatures;
   use type Interfaces.Unsigned_8;
   use type Interfaces.Unsigned_32;

   package C is new Ricemath_Algebras.Cd (Long_Float);

   subtype Int is Long_Long_Integer;

   S_V      : aliased constant String := "v";
   S_Work   : aliased constant String := "work";
   S_Out    : aliased constant String := "out";
   S_A      : aliased constant String := "a";
   S_Levels : aliased constant String := "levels";
   S_Len    : aliased constant String :=
     "the length must be the dimension of the signature";
   S_Work_Y : aliased constant String := "must hold dim * dim entries";
   S_Fin    : aliased constant String := "a coefficient is NaN or infinite";
   S_Lev_Y  : aliased constant String := "must be from 0 to 6";
   S_4      : aliased constant String := "4 entries are needed";
   S_Not_ZD : aliased constant String := "the input is not a zero divisor";
   S_16     : aliased constant String := "16 entries are needed";
   S_Ortho  : aliased constant String := "a and b must be orthonormal";
   S_7      : aliased constant String :=
     "7 + 7 coefficients and 16 output entries are needed";
   S_Undec  : aliased constant String :=
     "the test cannot decide that the input is a zero divisor";
   S_Degen  : aliased constant String := "the annihilator basis is degenerate";
   S_Conv   : aliased constant String := "the Jacobi sweeps did not converge";

   function Bad (Name, Why : not null access constant String) return Error
   is (Invalid (Text (Name), Text (Why)));

   function Xr (A, B : Natural) return Natural
   is (Natural (Interfaces.Unsigned_32 (A) xor Interfaces.Unsigned_32 (B)));

   function Finite (X : Long_Float) return Boolean
   is (X = X and then abs X <= Long_Float'Last);

   function Entry_Sign
     (Sg : Signature; S : Side; K, J : Natural) return Integer
   is (if S = Left
       then C.Sign (Sg, Xr (K, J), J)
       else C.Sign (Sg, J, Xr (K, J)));

   type Pivot_Array is array (0 .. 63) of Natural;
   type Flag_Array is array (0 .. 63) of Boolean;

   --  Checks the lengths shared by the four entry points.
   function Check_Shape
     (Sg : Signature; V_Len, Work_Len : Natural) return Error;
   function Check_Shape
     (Sg : Signature; V_Len, Work_Len : Natural) return Error
   is
      N : constant Natural := Dim (Sg);
   begin
      if V_Len /= N then
         return Bad (S_V'Access, S_Len'Access);
      elsif Work_Len < N * N then
         return Bad (S_Work'Access, S_Work_Y'Access);
      end if;
      return (Kind => No_Error);
   end Check_Shape;

   --  Fraction-free Gauss-Jordan elimination (Bareiss). Raises
   --  Constraint_Error on overflow of the 64-bit integer.
   procedure Eliminate
     (Work   : in out Int_Array;
      N      : Natural;
      Pivots : out Pivot_Array;
      Rank   : out Natural;
      Last   : out Int);
   procedure Eliminate
     (Work   : in out Int_Array;
      N      : Natural;
      Pivots : out Pivot_Array;
      Rank   : out Natural;
      Last   : out Int)
   is
      B     : constant Natural := Work'First;
      Prev  : Int := 1;
      P     : Natural;
      Found : Boolean;
      Piv   : Int;
      A     : Int;
   begin
      Pivots := [others => 0];
      Rank := 0;
      for Col in 0 .. N - 1 loop
         Found := False;
         P := Rank;
         for R in Rank .. N - 1 loop
            if Work (B + R * N + Col) /= 0 then
               Found := True;
               P := R;
               exit;
            end if;
         end loop;
         if Found then
            if P /= Rank then
               for J in 0 .. N - 1 loop
                  declare
                     T : constant Int := Work (B + P * N + J);
                  begin
                     Work (B + P * N + J) := Work (B + Rank * N + J);
                     Work (B + Rank * N + J) := T;
                  end;
               end loop;
            end if;
            Piv := Work (B + Rank * N + Col);
            for I in 0 .. N - 1 loop
               if I /= Rank then
                  A := Work (B + I * N + Col);
                  for J in 0 .. N - 1 loop
                     Work (B + I * N + J) :=
                       (Piv
                        * Work (B + I * N + J)
                        - A * Work (B + Rank * N + J))
                       / Prev;
                  end loop;
               end if;
            end loop;
            Pivots (Rank) := Col;
            Prev := Piv;
            Rank := Rank + 1;
         end if;
      end loop;
      Last := Prev;
   end Eliminate;

   procedure Fill_Int
     (Sg : Signature; S : Side; V : Int_Array; Work : in out Int_Array);
   procedure Fill_Int
     (Sg : Signature; S : Side; V : Int_Array; Work : in out Int_Array)
   is
      N : constant Natural := Dim (Sg);
   begin
      for K in 0 .. N - 1 loop
         for J in 0 .. N - 1 loop
            declare
               X : constant Int := V (V'First + (Xr (K, J)));
            begin
               Work (Work'First + K * N + J) :=
                 (if Entry_Sign (Sg, S, K, J) >= 0 then X else -X);
            end;
         end loop;
      end loop;
   end Fill_Int;

   procedure Is_Zero_Divisor_In
     (Sg     : Signatures.Signature;
      S      : Side;
      V      : Int_Array;
      Work   : in out Int_Array;
      Result : out Boolean;
      Err    : out Error)
   is
      N      : constant Natural := Dim (Sg);
      Pivots : Pivot_Array;
      Rank   : Natural;
      Last   : Int;
   begin
      Result := False;
      Err := Check_Shape (Sg, V'Length, Work'Length);
      if Err.Kind /= No_Error then
         return;
      end if;
      Fill_Int (Sg, S, V, Work);
      if (for all X of V => X = 0) then
         return;
      end if;
      Eliminate (Work, N, Pivots, Rank, Last);
      Result := Rank < N;
   exception
      when Constraint_Error =>
         Result := False;
         Err := Overflow;
   end Is_Zero_Divisor_In;

   procedure Annihilator_In
     (Sg    : Signatures.Signature;
      S     : Side;
      V     : Int_Array;
      Work  : in out Int_Array;
      Out_V : in out Int_Array;
      Count : out Natural;
      Err   : out Error)
   is
      N      : constant Natural := Dim (Sg);
      Pivots : Pivot_Array;
      Is_Piv : Flag_Array := [others => False];
      Rank   : Natural;
      D      : Int;
      Base   : Natural;
   begin
      Count := 0;
      Err := Check_Shape (Sg, V'Length, Work'Length);
      if Err.Kind /= No_Error then
         return;
      end if;
      Fill_Int (Sg, S, V, Work);
      Eliminate (Work, N, Pivots, Rank, D);
      for R in 0 .. Rank - 1 loop
         Is_Piv (Pivots (R)) := True;
      end loop;
      for F in 0 .. N - 1 loop
         if not Is_Piv (F) then
            Base := Out_V'First + Count * N;
            if Base + N - 1 <= Out_V'Last then
               for I in 0 .. N - 1 loop
                  Out_V (Base + I) := 0;
               end loop;
               Out_V (Base + F) := D;
               for R in 0 .. Rank - 1 loop
                  Out_V (Base + Pivots (R)) := -Work (Work'First + R * N + F);
               end loop;
            end if;
            Count := Count + 1;
         end if;
      end loop;
   exception
      when Constraint_Error =>
         Count := 0;
         Err := Overflow;
   end Annihilator_In;

   function Float_Tol (Work : Float_Array; N : Natural) return Long_Float;
   function Float_Tol (Work : Float_Array; N : Natural) return Long_Float is
      Big : Long_Float := 0.0;
   begin
      for I in 0 .. N * N - 1 loop
         if abs Work (Work'First + I) > Big then
            Big := abs Work (Work'First + I);
         end if;
      end loop;
      return Big * Long_Float'Epsilon * (16.0 * Long_Float (N));
   end Float_Tol;

   procedure Eliminate_Float
     (Work     : in out Float_Array;
      N        : Natural;
      Pivots   : out Pivot_Array;
      Rank     : out Natural;
      Smallest : out Long_Float;
      Rejected : out Long_Float);
   procedure Eliminate_Float
     (Work     : in out Float_Array;
      N        : Natural;
      Pivots   : out Pivot_Array;
      Rank     : out Natural;
      Smallest : out Long_Float;
      Rejected : out Long_Float)
   is
      B    : constant Natural := Work'First;
      Tol  : constant Long_Float := Float_Tol (Work, N);
      Best : Natural;
      Mag  : Long_Float;
      P    : Long_Float;
      A    : Long_Float;
   begin
      Pivots := [others => 0];
      Rank := 0;
      Smallest := Long_Float'Last;
      Rejected := 0.0;
      for Col in 0 .. N - 1 loop
         Best := Rank;
         Mag := 0.0;
         for R in Rank .. N - 1 loop
            if abs Work (B + R * N + Col) > Mag then
               Mag := abs Work (B + R * N + Col);
               Best := R;
            end if;
         end loop;
         if Mag <= Tol then
            if Mag > Rejected then
               Rejected := Mag;
            end if;
         else
            for J in 0 .. N - 1 loop
               declare
                  T : constant Long_Float := Work (B + Best * N + J);
               begin
                  Work (B + Best * N + J) := Work (B + Rank * N + J);
                  Work (B + Rank * N + J) := T;
               end;
            end loop;
            P := Work (B + Rank * N + Col);
            for J in 0 .. N - 1 loop
               Work (B + Rank * N + J) := Work (B + Rank * N + J) / P;
            end loop;
            for I in 0 .. N - 1 loop
               if I /= Rank then
                  A := Work (B + I * N + Col);
                  for J in 0 .. N - 1 loop
                     Work (B + I * N + J) :=
                       Work (B + I * N + J) - A * Work (B + Rank * N + J);
                  end loop;
               end if;
            end loop;
            if Mag < Smallest then
               Smallest := Mag;
            end if;
            Pivots (Rank) := Col;
            Rank := Rank + 1;
         end if;
      end loop;
   end Eliminate_Float;

   procedure Fill_Float
     (Sg   : Signature;
      S    : Side;
      V    : Float_Array;
      Work : in out Float_Array;
      Err  : out Error);
   procedure Fill_Float
     (Sg   : Signature;
      S    : Side;
      V    : Float_Array;
      Work : in out Float_Array;
      Err  : out Error)
   is
      N : constant Natural := Dim (Sg);
   begin
      Err := Check_Shape (Sg, V'Length, Work'Length);
      if Err.Kind /= No_Error then
         return;
      end if;
      if not (for all X of V => Finite (X)) then
         Err := Bad (S_V'Access, S_Fin'Access);
         return;
      end if;
      for K in 0 .. N - 1 loop
         for J in 0 .. N - 1 loop
            Work (Work'First + K * N + J) :=
              V (V'First + (Xr (K, J)))
              * Long_Float (Entry_Sign (Sg, S, K, J));
         end loop;
      end loop;
   end Fill_Float;

   procedure Is_Zero_Divisor_Float_In
     (Sg     : Signatures.Signature;
      S      : Side;
      V      : Float_Array;
      Work   : in out Float_Array;
      Result : out Test_Result;
      Err    : out Error)
   is
      N        : constant Natural := Dim (Sg);
      Pivots   : Pivot_Array;
      Rank     : Natural;
      Smallest : Long_Float;
      Rejected : Long_Float;
      Tol      : Long_Float;
      Clear    : constant Long_Float := 1024.0;
   begin
      Result := No;
      Fill_Float (Sg, S, V, Work, Err);
      if Err.Kind /= No_Error or else (for all X of V => X = 0.0) then
         return;
      end if;
      Tol := Float_Tol (Work, N);
      Eliminate_Float (Work, N, Pivots, Rank, Smallest, Rejected);
      if Rank = N then
         Result := (if Smallest > Tol * Clear then No else Unknown);
      else
         Result := (if Rejected * Clear < Smallest then Yes else Unknown);
      end if;
   end Is_Zero_Divisor_Float_In;

   procedure Annihilator_Float_In
     (Sg    : Signatures.Signature;
      S     : Side;
      V     : Float_Array;
      Work  : in out Float_Array;
      Out_V : in out Float_Array;
      Count : out Natural;
      Err   : out Error)
   is
      N        : constant Natural := Dim (Sg);
      Pivots   : Pivot_Array;
      Is_Piv   : Flag_Array := [others => False];
      Rank     : Natural;
      Smallest : Long_Float;
      Rejected : Long_Float;
      Base     : Natural;
      Fit      : Natural;
      Dot      : Long_Float;
      Sum      : Long_Float;
      Norm     : Long_Float;
      O        : constant Natural := Out_V'First;
   begin
      Count := 0;
      Fill_Float (Sg, S, V, Work, Err);
      if Err.Kind /= No_Error then
         return;
      end if;
      Eliminate_Float (Work, N, Pivots, Rank, Smallest, Rejected);
      for R in 0 .. Rank - 1 loop
         Is_Piv (Pivots (R)) := True;
      end loop;
      for F in 0 .. N - 1 loop
         if not Is_Piv (F) then
            Base := O + Count * N;
            if Base + N - 1 <= Out_V'Last then
               for I in 0 .. N - 1 loop
                  Out_V (Base + I) := 0.0;
               end loop;
               Out_V (Base + F) := 1.0;
               for R in 0 .. Rank - 1 loop
                  Out_V (Base + Pivots (R)) := -Work (Work'First + R * N + F);
               end loop;
            end if;
            Count := Count + 1;
         end if;
      end loop;
      Fit := Natural'Min (Count, Out_V'Length / N);
      for A in 0 .. Fit - 1 loop
         for Pass in 1 .. 2 loop
            for B in 0 .. A - 1 loop
               Dot := 0.0;
               for I in 0 .. N - 1 loop
                  Dot := Dot + Out_V (O + A * N + I) * Out_V (O + B * N + I);
               end loop;
               for I in 0 .. N - 1 loop
                  Out_V (O + A * N + I) :=
                    Out_V (O + A * N + I) - Dot * Out_V (O + B * N + I);
               end loop;
            end loop;
         end loop;
         Sum := 0.0;
         for I in 0 .. N - 1 loop
            Sum := Sum + Out_V (O + A * N + I)**2;
         end loop;
         Norm := Sqrt (Sum);
         if Norm = 0.0 then
            Count := 0;
            Err := No_Value_Error (S_Degen'Access);
            return;
         end if;
         for I in 0 .. N - 1 loop
            Out_V (O + A * N + I) := Out_V (O + A * N + I) / Norm;
         end loop;
      end loop;
   end Annihilator_Float_In;

   --  The standard signature of the given levels.
   function Standard (Levels : Natural) return Signature;
   function Standard (Levels : Natural) return Signature is
      G : Gamma_Array := [others => 0];
   begin
      for K in 1 .. Levels loop
         G (K) := -1;
      end loop;
      return (Gammas => G, Levels => Levels);
   end Standard;

   type Flags is array (0 .. 4095) of Interfaces.Unsigned_8;

   function Vanishes
     (Sg : Signature; I, J : Natural; S : Integer; K, L : Natural; T : Integer)
      return Boolean;
   function Vanishes
     (Sg : Signature; I, J : Natural; S : Integer; K, L : Natural; T : Integer)
      return Boolean
   is
      Idx  : constant array (1 .. 4) of Natural :=
        [Xr (I, K), Xr (I, L), Xr (J, K), Xr (J, L)];
      Coef : constant array (1 .. 4) of Integer :=
        [C.Sign (Sg, I, K),
         T * C.Sign (Sg, I, L),
         S * C.Sign (Sg, J, K),
         S * T * C.Sign (Sg, J, L)];
      Sum  : Integer;
   begin
      for X in 1 .. 4 loop
         Sum := 0;
         for Y in 1 .. 4 loop
            if Idx (Y) = Idx (X) then
               Sum := Sum + Coef (Y);
            end if;
         end loop;
         if Sum /= 0 then
            return False;
         end if;
      end loop;
      return True;
   end Vanishes;

   procedure Mark (Sg : Signature; F : out Flags);
   procedure Mark (Sg : Signature; F : out Flags) is
      N    : constant Natural := Dim (Sg);
      S    : Integer;
      T    : Integer;
      Done : Boolean;
   begin
      F := [others => 0];
      for I in 0 .. N - 1 loop
         for J in I + 1 .. N - 1 loop
            for Bit in 0 .. 1 loop
               S := (if Bit = 0 then 1 else -1);
               Done := False;
               for K in 0 .. N - 1 loop
                  for L in K + 1 .. N - 1 loop
                     for Tn in 0 .. 1 loop
                        T := (if Tn = 0 then 1 else -1);
                        if not Done
                          and then (K /= I or else L /= J or else T /= S)
                          and then Vanishes (Sg, I, J, S, K, L, T)
                        then
                           F (I * 64 + J) :=
                             F (I * 64 + J)
                             or Interfaces.Shift_Left
                                  (Interfaces.Unsigned_8'(1), Bit);
                           Done := True;
                        end if;
                     end loop;
                  end loop;
               end loop;
            end loop;
         end loop;
      end loop;
   end Mark;

   procedure Two_Term_Zero_Divisor_Count
     (Levels   : Integer;
      Elements : out Natural;
      Planes   : out Natural;
      Err      : out Error)
   is
      F : Flags;
   begin
      Elements := 0;
      Planes := 0;
      Err := (Kind => No_Error);
      if Levels not in 0 .. Max_Levels then
         Err := Bad (S_Levels'Access, S_Lev_Y'Access);
         return;
      end if;
      Mark (Standard (Levels), F);
      for X of F loop
         if X /= 0 then
            Planes := Planes + 1;
            Elements :=
              Elements
              + (if (X and 1) /= 0 then 1 else 0)
              + (if (X and 2) /= 0 then 1 else 0);
         end if;
      end loop;
   end Two_Term_Zero_Divisor_Count;

   procedure Two_Term_Zero_Divisor_Planes
     (Levels : Integer;
      Out_P  : in out Plane_List;
      Count  : out Natural;
      Err    : out Error)
   is
      F : Flags;
   begin
      Count := 0;
      Err := (Kind => No_Error);
      if Levels not in 0 .. Max_Levels then
         Err := Bad (S_Levels'Access, S_Lev_Y'Access);
         return;
      end if;
      Mark (Standard (Levels), F);
      for Idx in F'Range loop
         if F (Idx) /= 0 then
            if Out_P'First + Count <= Out_P'Last then
               Out_P (Out_P'First + Count) := [Idx / 64, Idx mod 64];
            end if;
            Count := Count + 1;
         end if;
      end loop;
   end Two_Term_Zero_Divisor_Planes;

   Angles : constant := 4;
   Stack  : constant := 20;
   type Column is array (0 .. Stack - 1) of Long_Float;
   type Columns is array (0 .. Angles - 1) of Column;

   procedure Jacobi (Cols : in out Columns; Ok : out Boolean);
   procedure Jacobi (Cols : in out Columns; Ok : out Boolean) is
      Tiny                                            : constant Long_Float :=
        Long_Float'Epsilon;
      Floor                                           : constant Long_Float :=
        Tiny * Tiny;
      Rotated                                         : Boolean;
      Alpha, Beta, Gamma_V, Zeta, Sg, T, Cs, Sn, X, Y : Long_Float;
   begin
      Ok := False;
      for Sweep in 1 .. 60 loop
         Rotated := False;
         for P in 0 .. Angles - 1 loop
            for Q in P + 1 .. Angles - 1 loop
               Alpha := 0.0;
               Beta := 0.0;
               Gamma_V := 0.0;
               for K in 0 .. 3 loop
                  X := Cols (P) (K);
                  Y := Cols (Q) (K);
                  Alpha := Alpha + X * X;
                  Beta := Beta + Y * Y;
                  Gamma_V := Gamma_V + X * Y;
               end loop;
               if not (Gamma_V = 0.0
                       or else abs Gamma_V <= Tiny * Sqrt (Alpha * Beta)
                       or else (Alpha <= Floor and then Beta <= Floor))
               then
                  Rotated := True;
                  Zeta := (Beta - Alpha) / (2.0 * Gamma_V);
                  Sg := (if Zeta < 0.0 then -1.0 else 1.0);
                  T := Sg / (abs Zeta + Sqrt (1.0 + Zeta * Zeta));
                  Cs := 1.0 / Sqrt (1.0 + T * T);
                  Sn := Cs * T;
                  for K in 0 .. Stack - 1 loop
                     X := Cols (P) (K);
                     Y := Cols (Q) (K);
                     Cols (P) (K) := Cs * X - Sn * Y;
                     Cols (Q) (K) := Sn * X + Cs * Y;
                  end loop;
               end if;
            end loop;
         end loop;
         if not Rotated then
            Ok := True;
            return;
         end if;
      end loop;
   end Jacobi;

   procedure Annihilator_Angles
     (V, U : Float_Array; Out_A : in out Float_Array; Err : out Error)
   is
      Sed   : constant Signature := Signatures.Sedenion;
      type Basis is array (0 .. 3, 0 .. 15) of Long_Float;
      A, B  : Basis;
      Cols  : Columns := [others => [others => 0.0]];
      Found : array (0 .. Angles - 1) of Long_Float;
      Ok    : Boolean;

      procedure Get (X : Float_Array; Dest : out Basis; E : out Error);
      procedure Get (X : Float_Array; Dest : out Basis; E : out Error) is
         Work  : Float_Array (0 .. 255);
         Slots : Float_Array (0 .. 255);
         Test  : Test_Result;
         N     : Natural;
      begin
         Dest := [others => [others => 0.0]];
         Is_Zero_Divisor_Float_In (Sed, Left, X, Work, Test, E);
         if E.Kind /= No_Error then
            return;
         elsif Test = No then
            E := Bad (S_V'Access, S_Not_ZD'Access);
            return;
         end if;
         Annihilator_Float_In (Sed, Left, X, Work, Slots, N, E);
         if E.Kind /= No_Error then
            return;
         elsif N /= Angles then
            E := No_Value_Error (S_Undec'Access);
            return;
         end if;
         for R in 0 .. 3 loop
            for K in 0 .. 15 loop
               Dest (R, K) := Slots (R * 16 + K);
            end loop;
         end loop;
      end Get;

      function Norm (Col : Column; From, To : Natural) return Long_Float;
      function Norm (Col : Column; From, To : Natural) return Long_Float is
         Sum : Long_Float := 0.0;
      begin
         for K in From .. To loop
            Sum := Sum + Col (K) * Col (K);
         end loop;
         return Sqrt (Sum);
      end Norm;
   begin
      Err := (Kind => No_Error);
      if Out_A'Length < Angles then
         Err := Bad (S_Out'Access, S_4'Access);
         return;
      elsif V'Length /= 16 or else U'Length /= 16 then
         Err := Bad (S_V'Access, S_16'Access);
         return;
      end if;
      Get (V, A, Err);
      if Err.Kind /= No_Error then
         return;
      end if;
      Get (U, B, Err);
      if Err.Kind /= No_Error then
         return;
      end if;
      for J in 0 .. 3 loop
         for I in 0 .. 3 loop
            declare
               M : Long_Float := 0.0;
            begin
               for K in 0 .. 15 loop
                  M := M + A (I, K) * B (J, K);
               end loop;
               Cols (J) (I) := M;
            end;
         end loop;
         for K in 0 .. 15 loop
            declare
               R : Long_Float := B (J, K);
            begin
               for I in 0 .. 3 loop
                  R := R - Cols (J) (I) * A (I, K);
               end loop;
               Cols (J) (4 + K) := R;
            end;
         end loop;
      end loop;
      Jacobi (Cols, Ok);
      if not Ok then
         Err := No_Value_Error (S_Conv'Access);
         return;
      end if;
      for I in 0 .. Angles - 1 loop
         Found (I) :=
           Arctan (Norm (Cols (I), 4, Stack - 1), Norm (Cols (I), 0, 3));
      end loop;
      for I in 1 .. Angles - 1 loop
         declare
            J : Integer := I;
            T : Long_Float;
         begin
            while J > 0 and then Found (J - 1) > Found (J) loop
               T := Found (J - 1);
               Found (J - 1) := Found (J);
               Found (J) := T;
               J := J - 1;
            end loop;
         end;
      end loop;
      for I in 0 .. Angles - 1 loop
         Out_A (Out_A'First + I) := Found (I);
      end loop;
   end Annihilator_Angles;

   procedure Zero_Divisor_From_Octonions
     (A, B : Float_Array; Out_V : in out Float_Array; Err : out Error)
   is
      Tol : constant Long_Float := Long_Float'Epsilon * 1024.0;
      function Dot (X, Y : Float_Array) return Long_Float;
      function Dot (X, Y : Float_Array) return Long_Float is
         S : Long_Float := 0.0;
      begin
         for I in 0 .. 6 loop
            S := S + X (X'First + I) * Y (Y'First + I);
         end loop;
         return S;
      end Dot;
   begin
      Err := (Kind => No_Error);
      if A'Length /= 7 or else B'Length /= 7 or else Out_V'Length < 16 then
         Err := Bad (S_A'Access, S_7'Access);
         return;
      elsif not ((for all X of A => Finite (X))
                 and then (for all X of B => Finite (X)))
      then
         Err := Bad (S_A'Access, S_Fin'Access);
         return;
      elsif abs (Dot (A, A) - 1.0) > Tol
        or else abs (Dot (B, B) - 1.0) > Tol
        or else abs (Dot (A, B)) > Tol
      then
         Err := Bad (S_A'Access, S_Ortho'Access);
         return;
      end if;
      for I in 0 .. 15 loop
         Out_V (Out_V'First + I) := 0.0;
      end loop;
      for I in 0 .. 6 loop
         Out_V (Out_V'First + 1 + I) := A (A'First + I);
         Out_V (Out_V'First + 9 + I) := B (B'First + I);
      end loop;
   end Zero_Divisor_From_Octonions;

end Ricemath_Algebras.Zero_Divisors;
