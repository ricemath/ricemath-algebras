with Interfaces;
with Ricemath_Algebras.Real_Types;

package body Ricemath_Algebras.Matrix is
   use type C.Element;
   package F is new Ricemath_Algebras.Real_Types (Real);
   Name_A   : aliased constant String := "a";
   Name_B   : aliased constant String := "b";
   Name_U   : aliased constant String := "u";
   Name_V   : aliased constant String := "v";
   Name_Out : aliased constant String := "out";
   Bad_Out  : aliased constant String :=
     "must hold at least the dimension of the signature";
   function Xor_Index (I, J : Natural) return Natural;
   function Xor_Index (I, J : Natural) return Natural is
      use Interfaces;
   begin
      return Natural (Unsigned_32 (I) xor Unsigned_32 (J));
   end Xor_Index;
   procedure Fill
     (Sig  : Signature;
      A    : Element;
      O    : in out Element;
      Left : Boolean;
      E    : out Error);
   procedure Fill
     (Sig  : Signature;
      A    : Element;
      O    : in out Element;
      Left : Boolean;
      E    : out Error)
   is
      N    : constant Positive := Dim (Sig);
      I, S : Integer;
      V    : Real;
   begin
      E := C.Check (Sig, Name_A'Access, A);
      if E.Kind /= No_Error then
         return;
      end if;
      if O'Length < N * N then
         E := Invalid (Name_Out'Access, Bad_Out'Access);
         return;
      end if;
      for K in 0 .. N - 1 loop
         for J in 0 .. N - 1 loop
            I := Xor_Index (K, J);
            S :=
              (if Left
               then C.Sign (Sig, I, J)
               else C.Sign (Sig => Sig, I => J, J => I));
            V := A (A'First + I) * Real (S);
            if not F.Is_Finite (V) then
               E := Overflow;
               return;
            end if;
            O (O'First + K * N + J) := V;
         end loop;
      end loop;
   end Fill;
   procedure Left_Mul_Matrix
     (Sig : Signature; A : Element; O : in out Element; E : out Error) is
   begin
      Fill (Sig, A, O, True, E);
   end Left_Mul_Matrix;
   procedure Right_Mul_Matrix
     (Sig : Signature; A : Element; O : in out Element; E : out Error) is
   begin
      Fill (Sig, A, O, False, E);
   end Right_Mul_Matrix;
   procedure Cross7 (U, V : Element; O : in out Element; E : out Error) is
      A, B, Product : Element (0 .. 7) := [others => 0.0];
   begin
      E :=
        C.Check
          (Signature'([others => 0], 3),
           Name_U'Access,
           Element'(0 => 0.0) & U);
      if E.Kind = No_Error then
         E :=
           C.Check
             (Signature'([others => 0], 3),
              Name_V'Access,
              Element'(0 => 0.0) & V);
      end if;
      if E.Kind /= No_Error then
         return;
      end if;
      if O'Length < 7 then
         E := Invalid (Name_Out'Access, Bad_Out'Access);
         return;
      end if;
      A (1 .. 7) := U;
      B (1 .. 7) := V;
      C.Mul (Octonion, A, B, Product, E);
      if E.Kind = No_Error then
         O (O'First .. O'First + 6) := Product (1 .. 7);
      end if;
   end Cross7;
   procedure Is_Zero_Divisor_Pair
     (Sig : Signature; A, B : Element; Result : out Boolean; E : out Error)
   is
      Product : Element (0 .. Dim (Sig) - 1);
   begin
      Result := False;
      E := C.Check (Sig, Name_A'Access, A);
      if E.Kind = No_Error then
         E := C.Check (Sig, Name_B'Access, B);
      end if;
      if E.Kind /= No_Error
        or else (for all X of A => X = 0.0)
        or else (for all X of B => X = 0.0)
      then
         return;
      end if;
      C.Mul (Sig, A, B, Product, E);
      Result := E.Kind = No_Error and then (for all X of Product => X = 0.0);
   end Is_Zero_Divisor_Pair;
   type Sign_Table is array (0 .. 63, 0 .. 63) of Integer;
   function Is_Zero
     (Signs : Sign_Table; I, J, K, L : Natural; S, T : Integer) return Boolean;
   function Is_Zero
     (Signs : Sign_Table; I, J, K, L : Natural; S, T : Integer) return Boolean
   is
      Indices : constant array (1 .. 4) of Natural :=
        [Xor_Index (I, K),
         Xor_Index (I, L),
         Xor_Index (J, K),
         Xor_Index (J, L)];
      Terms   : constant array (1 .. 4) of Integer :=
        [Signs (I, K),
         T * Signs (I, L),
         S * Signs (J, K),
         S * T * Signs (J, L)];
      Sum     : Integer;
   begin
      for Index of Indices loop
         Sum := 0;
         for N in Terms'Range loop
            if Indices (N) = Index then
               Sum := Sum + Terms (N);
            end if;
         end loop;
         if Sum /= 0 then
            return False;
         end if;
      end loop;
      return True;
   end Is_Zero;
   procedure Two_Term_Zero_Divisors
     (Sig : Signature; O : in out Pair_List; Count : out Natural)
   is
      Signs : constant array (1 .. 2) of Integer := [1, -1];
      Table : Sign_Table := [others => [others => 0]];
   begin
      Count := 0;
      for I in 0 .. Dim (Sig) - 1 loop
         for J in 0 .. Dim (Sig) - 1 loop
            Table (I, J) := C.Sign (Sig, I, J);
         end loop;
      end loop;
      for I in 0 .. Dim (Sig) - 1 loop
         for J in I + 1 .. Dim (Sig) - 1 loop
            for S of Signs loop
               for K in 0 .. Dim (Sig) - 1 loop
                  for L in K + 1 .. Dim (Sig) - 1 loop
                     for T of Signs loop
                        if Is_Zero (Table, I, J, K, L, S, T) then
                           if Count < O'Length then
                              O (O'First + Count) := [I, J, S, K, L, T];
                           end if;
                           Count := Count + 1;
                        end if;
                     end loop;
                  end loop;
               end loop;
            end loop;
         end loop;
      end loop;
   end Two_Term_Zero_Divisors;
end Ricemath_Algebras.Matrix;
